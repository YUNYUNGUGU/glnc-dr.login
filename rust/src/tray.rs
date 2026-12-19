use std::sync::{LazyLock, Mutex};
use std::time::SystemTime;

use windows::core::PCWSTR;
use windows::Win32::Foundation::HINSTANCE;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    ExtractIconExW, Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO,
    NIIF_WARNING, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyMenu,
    DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW, KillTimer, LoadIconW, ModifyMenuW,
    PostMessageW, PostQuitMessage, RegisterClassExW, RegisterWindowMessageW, SetForegroundWindow,
    SetTimer, TrackPopupMenuEx, TranslateMessage, HICON, HMENU, IDI_APPLICATION, MF_BYCOMMAND,
    MF_ENABLED, MF_GRAYED, MF_SEPARATOR, MF_STRING, MSG, TPM_RIGHTBUTTON, WM_APP, WM_COMMAND,
    WM_CONTEXTMENU, WM_DESTROY, WM_LBUTTONDBLCLK, WM_NULL, WM_RBUTTONUP, WM_TIMER, WNDCLASSEXW,
};

use crate::config::Config;
use crate::daemon;
use crate::dialog;
use crate::paths;
use crate::shell;
use crate::state::RuntimeState;
use crate::text;

const STATUS_REFRESH_MS: u32 = 3000;
const TIP_MAX_LENGTH: usize = 63;
const WM_TRAY_CALLBACK: u32 = WM_APP + 1;
const WM_TRAY_NOTIFY: u32 = WM_APP + 2;

const MENU_ID_STATUS: u32 = 1;
const MENU_ID_DETAIL: u32 = 2;
const MENU_ID_AUTH_NOW: u32 = 3;
const MENU_ID_TOGGLE: u32 = 4;
const MENU_ID_OPEN_MENU: u32 = 5;
const MENU_ID_OPEN_LOG: u32 = 6;
const MENU_ID_EXIT: u32 = 7;

/// 托盘菜单回调，由后台服务在启动托盘前注入。
pub struct TrayActions {
    pub toggle: Box<dyn Fn() + Send + Sync>,
    pub authenticate_now: Box<dyn Fn() + Send + Sync>,
    pub exit: Box<dyn Fn() + Send + Sync>,
}

struct TrayState {
    hwnd: isize,
    menu: isize,
    icon: isize,
    config_stamp: Option<SystemTime>,
    state_stamp: Option<SystemTime>,
    cached_enabled: bool,
    cached_probe_ok: bool,
    cached_probe_time: String,
    cached_auth_time: String,
    cached_auth_result: String,
    pending: Vec<(String, String, InfoIcon)>,
}

#[derive(Clone, Copy)]
pub enum InfoIcon {
    Info,
    Warning,
}

static ACTIONS: LazyLock<Mutex<Option<TrayActions>>> = LazyLock::new(|| Mutex::new(None));
static STATE: LazyLock<Mutex<Option<TrayState>>> = LazyLock::new(|| Mutex::new(None));
static TASKBAR_CREATED: LazyLock<u32> = LazyLock::new(|| unsafe {
    let name = crate::winutil::to_wide("TaskbarCreated");
    RegisterWindowMessageW(crate::winutil::pcwstr(&name))
});

fn hwnd_from(v: isize) -> HWND {
    HWND(v as *mut core::ffi::c_void)
}

fn hmenu_from(v: isize) -> HMENU {
    HMENU(v as *mut core::ffi::c_void)
}

fn hicon_from(v: isize) -> HICON {
    HICON(v as *mut core::ffi::c_void)
}

/// 将字符串复制进定长 UTF-16 字段，超长截断并保证 NUL 结尾。
fn copy_wide(dest: &mut [u16], text: &str) {
    let encoded: Vec<u16> = text.encode_utf16().collect();
    let count = encoded.len().min(dest.len().saturating_sub(1));
    dest[..count].copy_from_slice(&encoded[..count]);
    dest[count] = 0;
}

/// 从程序文件提取图标；失败时回退到系统默认图标。返回 (图标句柄, 是否独占句柄)。
unsafe fn load_icon() -> (HICON, bool) {
    let exe = crate::winutil::to_wide(&paths::self_exe().to_string_lossy());
    let mut large = HICON::default();
    let count = ExtractIconExW(crate::winutil::pcwstr(&exe), 0, Some(&mut large), None, 1);
    if count > 0 && !large.is_invalid() {
        return (large, true);
    }
    match LoadIconW(None, IDI_APPLICATION) {
        Ok(icon) => (icon, false),
        Err(_) => (HICON::default(), false),
    }
}

fn build_menu() -> HMENU {
    unsafe {
        let menu = match CreatePopupMenu() {
            Ok(m) => m,
            Err(_) => return HMENU::default(),
        };
        let append = |id: u32, label: &str, grayed: bool| {
            let w = crate::winutil::to_wide(label);
            let flags = if grayed {
                MF_STRING | MF_GRAYED
            } else {
                MF_STRING
            };
            let _ = AppendMenuW(menu, flags, id as usize, crate::winutil::pcwstr(&w));
        };
        append(MENU_ID_STATUS, text::TRAY_STATUS_DISABLED, true);
        append(MENU_ID_DETAIL, text::TRAY_NO_AUTH_YET, true);
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        append(MENU_ID_AUTH_NOW, text::TRAY_AUTH_NOW, false);
        append(MENU_ID_TOGGLE, text::TRAY_TOGGLE_ON, false);
        append(MENU_ID_OPEN_MENU, text::TRAY_OPEN_MENU, false);
        append(MENU_ID_OPEN_LOG, text::TRAY_OPEN_LOG, false);
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        append(MENU_ID_EXIT, text::TRAY_EXIT, false);
        menu
    }
}

unsafe fn modify_menu(menu: HMENU, id: u32, label: &str, grayed: bool) {
    let w = crate::winutil::to_wide(label);
    let mut flags = MF_BYCOMMAND | MF_STRING;
    if grayed {
        flags |= MF_GRAYED;
    } else {
        flags |= MF_ENABLED;
    }
    let _ = ModifyMenuW(menu, id, flags, id as usize, crate::winutil::pcwstr(&w));
}

fn make_nid(hwnd: HWND) -> NOTIFYICONDATAW {
    let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    nid
}

fn add_tray_icon(hwnd: HWND, icon: HICON) {
    unsafe {
        let mut nid = make_nid(hwnd);
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = WM_TRAY_CALLBACK;
        nid.hIcon = icon;
        copy_wide(&mut nid.szTip, paths::DISPLAY_NAME);
        let _ = Shell_NotifyIconW(NIM_ADD, &nid);
    }
}

fn remove_tray_icon(hwnd: HWND) {
    unsafe {
        let nid = make_nid(hwnd);
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

fn update_tip(hwnd: HWND, tip: &str) {
    unsafe {
        let mut nid = make_nid(hwnd);
        nid.uFlags = NIF_TIP;
        copy_wide(&mut nid.szTip, tip);
        let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
    }
}

fn show_balloon(hwnd: HWND, title: &str, text: &str, icon: InfoIcon) {
    unsafe {
        let mut body = text.to_string();
        if body.chars().count() > paths::NOTIFY_TEXT_LIMIT {
            body = format!(
                "{}...",
                body.chars().take(paths::NOTIFY_TEXT_LIMIT).collect::<String>()
            );
        }
        let mut nid = make_nid(hwnd);
        nid.uFlags = NIF_INFO;
        copy_wide(&mut nid.szInfoTitle, title);
        copy_wide(&mut nid.szInfo, &body);
        nid.dwInfoFlags = match icon {
            InfoIcon::Info => NIIF_INFO,
            InfoIcon::Warning => NIIF_WARNING,
        };
        nid.Anonymous.uTimeout = paths::NOTIFY_VISIBLE_MS;
        let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
    }
}

/// 弹出 Windows 通知；可从任意线程调用，托盘未初始化时丢弃。
pub fn notify(title: &str, text: &str, icon: InfoIcon) {
    let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(st) = guard.as_mut() {
        st.pending.push((title.to_string(), text.to_string(), icon));
        let hwnd = hwnd_from(st.hwnd);
        drop(guard);
        unsafe {
            let _ = PostMessageW(Some(hwnd), WM_TRAY_NOTIFY, WPARAM(0), LPARAM(0));
        }
    }
}

fn process_pending_notifications() {
    let (hwnd, items) = {
        let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
        match guard.as_mut() {
            Some(st) => (hwnd_from(st.hwnd), st.pending.drain(..).collect::<Vec<_>>()),
            None => return,
        }
    };
    for (title, body, icon) in &items {
        show_balloon(hwnd, title, body, *icon);
    }
}

/// 刷新托盘菜单文本与悬停提示；仅在配置/状态文件修改时间变化时重新解析文件。
pub fn refresh_status() {
    let config_path = paths::config_path();
    let state_path = paths::state_path();
    let config_stamp = std::fs::metadata(&config_path)
        .ok()
        .and_then(|m| m.modified().ok());
    let state_stamp = std::fs::metadata(&state_path)
        .ok()
        .and_then(|m| m.modified().ok());

    let snapshot = {
        let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
        let st = match guard.as_mut() {
            Some(s) => s,
            None => return,
        };
        if st.config_stamp != config_stamp {
            let config = Config::load(&config_path);
            st.cached_enabled = config.map(|c| c.enabled).unwrap_or(false);
            st.config_stamp = config_stamp;
        }
        if st.state_stamp != state_stamp {
            let state = RuntimeState::load(&state_path);
            st.cached_probe_ok = state.last_probe_ok;
            st.cached_probe_time = state.last_probe_time;
            st.cached_auth_time = state.last_auth_time;
            st.cached_auth_result = state.last_auth_result;
            st.state_stamp = state_stamp;
        }
        (
            st.cached_enabled,
            st.cached_probe_ok,
            st.cached_probe_time.clone(),
            st.cached_auth_time.clone(),
            st.cached_auth_result.clone(),
            st.hwnd,
            st.menu,
        )
    };

    let (enabled, probe_ok, probe_time, auth_time, auth_result, hwnd_isize, menu_isize) = snapshot;

    let network_text = if probe_time.is_empty() {
        text::TRAY_NETWORK_UNKNOWN
    } else if probe_ok {
        text::TRAY_NETWORK_OK
    } else {
        text::TRAY_NETWORK_DOWN
    };

    let status_text = format!(
        "{}    {}",
        if enabled {
            text::TRAY_STATUS_ENABLED
        } else {
            text::TRAY_STATUS_DISABLED
        },
        network_text
    );

    let detail_text = if daemon::worker_alive() {
        if auth_time.is_empty() {
            text::TRAY_NO_AUTH_YET.to_string()
        } else {
            format!("上次认证：{}（{}）", auth_time, auth_result)
        }
    } else {
        text::TRAY_STATUS_STOPPED.to_string()
    };

    let toggle_text = if enabled {
        text::TRAY_TOGGLE_OFF
    } else {
        text::TRAY_TOGGLE_ON
    };

    let menu = hmenu_from(menu_isize);
    let hwnd = hwnd_from(hwnd_isize);
    unsafe {
        modify_menu(menu, MENU_ID_STATUS, &status_text, true);
        modify_menu(menu, MENU_ID_DETAIL, &detail_text, true);
        modify_menu(menu, MENU_ID_TOGGLE, toggle_text, false);
    }

    let tip = format!(
        "{} {} / {}",
        paths::DISPLAY_NAME,
        if enabled { "运行中" } else { "已关闭" },
        network_text
    );
    let tip = if tip.chars().count() > TIP_MAX_LENGTH {
        tip.chars().take(TIP_MAX_LENGTH).collect::<String>()
    } else {
        tip
    };
    update_tip(hwnd, &tip);
}

fn with_actions(f: impl FnOnce(&TrayActions)) {
    let guard = ACTIONS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(actions) = guard.as_ref() {
        f(actions);
    }
}

/// 打开主界面；已有界面运行时仅提示，不启动第二个实例。
fn open_main_menu() {
    if shell::mutex_exists(paths::MUTEX_UI) {
        dialog::info(text::TRAY_UI_RUNNING);
        return;
    }
    shell::start_detached(&paths::installed_exe().to_string_lossy(), "", false);
}

/// 用系统默认程序打开日志文件；日志不存在时提示。
fn open_log() {
    let log_path = paths::log_path();
    if !log_path.exists() {
        dialog::info(text::TRAY_LOG_MISSING);
        return;
    }
    shell::start_detached(&log_path.to_string_lossy(), "", false);
}

fn show_context_menu(hwnd: HWND) {
    refresh_status();
    unsafe {
        let mut pt = POINT::default();
        if GetCursorPos(&mut pt).is_err() {
            return;
        }
        let menu = {
            let guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
            match guard.as_ref() {
                Some(st) => hmenu_from(st.menu),
                None => return,
            }
        };
        // 先激活托盘窗口，否则点击菜单外部时菜单不会自动关闭
        let _ = SetForegroundWindow(hwnd);
        let _ = TrackPopupMenuEx(menu, TPM_RIGHTBUTTON.0, pt.x, pt.y, hwnd, None);
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
    }
}

fn handle_menu(id: u32) {
    match id {
        MENU_ID_AUTH_NOW => with_actions(|a| (a.authenticate_now)()),
        MENU_ID_TOGGLE => {
            with_actions(|a| (a.toggle)());
            refresh_status();
        }
        MENU_ID_OPEN_MENU => open_main_menu(),
        MENU_ID_OPEN_LOG => open_log(),
        MENU_ID_EXIT => {
            with_actions(|a| (a.exit)());
            unsafe {
                PostQuitMessage(0);
            }
        }
        _ => {}
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // Explorer 重启后需要重新注册托盘图标
    if msg == *TASKBAR_CREATED && msg != 0 {
        let guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(st) = guard.as_ref() {
            add_tray_icon(hwnd_from(st.hwnd), hicon_from(st.icon));
        }
        return LRESULT(0);
    }
    match msg {
        WM_TRAY_CALLBACK => {
            let event = (lparam.0 & 0xFFFF) as u32;
            match event {
                WM_RBUTTONUP | WM_CONTEXTMENU => show_context_menu(hwnd),
                WM_LBUTTONDBLCLK => open_main_menu(),
                _ => {}
            }
            LRESULT(0)
        }
        WM_TRAY_NOTIFY => {
            process_pending_notifications();
            LRESULT(0)
        }
        WM_TIMER => {
            refresh_status();
            LRESULT(0)
        }
        WM_COMMAND => {
            let id = (wparam.0 & 0xFFFF) as u32;
            handle_menu(id);
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// 显示托盘图标并进入消息循环，直至用户选择退出；返回后由调用方结束探测线程。
pub fn run(actions: TrayActions) {
    {
        let mut guard = ACTIONS.lock().unwrap_or_else(|e| e.into_inner());
        *guard = Some(actions);
    }

    unsafe {
        let hinstance = match GetModuleHandleW(None) {
            Ok(m) => HINSTANCE(m.0),
            Err(_) => return,
        };

        let class_name = crate::winutil::to_wide("GuishiNetTrayWnd");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: windows::Win32::UI::WindowsAndMessaging::WNDCLASS_STYLES(0),
            lpfnWndProc: Some(wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: HICON::default(),
            hCursor: windows::Win32::UI::WindowsAndMessaging::HCURSOR::default(),
            hbrBackground: windows::Win32::Graphics::Gdi::HBRUSH::default(),
            lpszMenuName: PCWSTR::null(),
            lpszClassName: crate::winutil::pcwstr(&class_name),
            hIconSm: HICON::default(),
        };
        let _ = RegisterClassExW(&wc);

        let window_title = crate::winutil::to_wide(paths::DISPLAY_NAME);
        let hwnd = match CreateWindowExW(
            windows::Win32::UI::WindowsAndMessaging::WINDOW_EX_STYLE(0),
            crate::winutil::pcwstr(&class_name),
            crate::winutil::pcwstr(&window_title),
            windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            None,
            None,
            Some(hinstance),
            None,
        ) {
            Ok(h) => h,
            Err(_) => return,
        };

        let (icon, icon_owned) = load_icon();
        let menu = build_menu();

        {
            let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
            *guard = Some(TrayState {
                hwnd: hwnd.0 as isize,
                menu: menu.0 as isize,
                icon: icon.0 as isize,
                config_stamp: None,
                state_stamp: None,
                cached_enabled: false,
                cached_probe_ok: false,
                cached_probe_time: String::new(),
                cached_auth_time: String::new(),
                cached_auth_result: String::new(),
                pending: Vec::new(),
            });
        }

        add_tray_icon(hwnd, icon);
        let _ = SetTimer(Some(hwnd), 1, STATUS_REFRESH_MS, None);
        refresh_status();

        let mut msg = MSG::default();
        loop {
            let ret = GetMessageW(&mut msg, None, 0, 0);
            if ret.0 <= 0 {
                break;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let _ = KillTimer(Some(hwnd), 1);
        remove_tray_icon(hwnd);
        let _ = DestroyWindow(hwnd);
        if !menu.is_invalid() {
            let _ = DestroyMenu(menu);
        }
        if icon_owned && !icon.is_invalid() {
            let _ = DestroyIcon(icon);
        }
        {
            let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
            *guard = None;
        }
        let mut guard = ACTIONS.lock().unwrap_or_else(|e| e.into_inner());
        *guard = None;
    }
}
