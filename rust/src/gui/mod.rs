mod theme;
mod worker;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex as StdMutex};

use native_windows_gui as nwg;
use windows::Win32::Foundation::{
    GetLastError, ERROR_ALREADY_EXISTS, HINSTANCE, HWND, LPARAM, RECT, WPARAM,
};
use windows::Win32::Graphics::Gdi::{FillRect, InvalidateRect, UpdateWindow, HBRUSH, HDC};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Controls::EM_SETPASSWORDCHAR;
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetClientRect, IsIconic, LoadIconW, SendMessageW, SetForegroundWindow, ShowWindow,
    ICON_BIG, ICON_SMALL, SW_RESTORE, SW_SHOW, WM_SETICON,
};

use crate::config::Config;
use crate::dialog;
use crate::isp;
use crate::logger;
use crate::net;
use crate::paths;
use crate::shell;
use crate::text;

use theme::{
    bind_button_style, bind_page_theme, enable_dark_app_mode, set_dark_title_bar, set_label_color,
    theme_dark_controls, ButtonKind, ColorMap, Rgb, ThemeResources, RGB_BG, RGB_CARD, RGB_GRAY,
    RGB_GREEN, RGB_ORANGE, RGB_RED, RGB_SUB, RGB_TEXT,
};
use worker::{Command, Event, StatusSnapshot};

const FONT_FAMILY: &str = "Microsoft YaHei UI";
const WINDOW_W: i32 = 520;
const WINDOW_H: i32 = 450;
const WM_ERASEBKGND: u32 = 0x0014;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Main,
    Account,
    Config,
    Diag,
}

#[derive(Default)]
struct Ui {
    window: nwg::Window,
    notice: nwg::Notice,

    colors: ColorMap,
    resources: ThemeResources,

    page_main: nwg::Frame,
    lbl_cap_enabled: nwg::Label,
    lbl_cap_daemon: nwg::Label,
    lbl_cap_network: nwg::Label,
    lbl_enabled: nwg::Label,
    lbl_daemon: nwg::Label,
    lbl_network: nwg::Label,
    lbl_account: nwg::Label,
    lbl_last_auth: nwg::Label,
    lbl_mac: nwg::Label,
    btn_toggle: nwg::Button,
    btn_account: nwg::Button,
    btn_settings: nwg::Button,
    btn_diag: nwg::Button,
    btn_logout: nwg::Button,
    btn_log: nwg::Button,

    page_account: nwg::Frame,
    acc_title: nwg::Label,
    acc_hint: nwg::Label,
    acc_lbl_account: nwg::Label,
    acc_lbl_password: nwg::Label,
    acc_lbl_isp: nwg::Label,
    input_account: nwg::TextInput,
    input_password: nwg::TextInput,
    combo_isp: nwg::ComboBox<&'static str>,
    btn_acc_save: nwg::Button,
    btn_acc_back: nwg::Button,

    page_config: nwg::Frame,
    cfg_title: nwg::Label,
    cfg_lbl_interval: nwg::Label,
    cfg_lbl_retry_count: nwg::Label,
    cfg_lbl_timeout: nwg::Label,
    cfg_lbl_host: nwg::Label,
    cfg_lbl_retry_interval: nwg::Label,
    cfg_lbl_log: nwg::Label,
    cfg_lbl_log_max: nwg::Label,
    cfg_interval: nwg::TextInput,
    cfg_retry_count: nwg::TextInput,
    cfg_timeout: nwg::TextInput,
    cfg_host: nwg::TextInput,
    cfg_retry_interval: nwg::TextInput,
    combo_log: nwg::ComboBox<&'static str>,
    cfg_log_max: nwg::TextInput,
    btn_cfg_save: nwg::Button,
    btn_cfg_back: nwg::Button,
    btn_autostart: nwg::Button,
    btn_uninstall: nwg::Button,

    page_diag: nwg::Frame,
    diag_title: nwg::Label,
    diag_output: nwg::TextBox,
    btn_diag_run: nwg::Button,
    btn_diag_auth: nwg::Button,
    btn_diag_back: nwg::Button,

    worker_tx: RefCell<Option<Sender<Command>>>,
    events: Arc<StdMutex<Vec<Event>>>,
    snapshot: RefCell<StatusSnapshot>,
    startup_checked: Cell<bool>,

    // 字体字段必须位于全部控件之后，保证控件先于字体销毁
    font_title: nwg::Font,
    font_value: nwg::Font,
    font_small: nwg::Font,
    font_primary: nwg::Font,
}

/// 设置 NWG 全局默认字体（逻辑尺寸 15，由 high-dpi 特性按系统 DPI 缩放）。
fn setup_font() {
    let mut font = nwg::Font::default();
    if nwg::Font::builder()
        .family(FONT_FAMILY)
        .size(15)
        .build(&mut font)
        .is_ok()
    {
        nwg::Font::set_global_default(Some(font));
    }
}

/// 设置窗口图标（资源 ID 1），同时作用于标题栏与任务栏。
fn set_window_icon(ui: &Ui) {
    unsafe {
        let hinstance = match GetModuleHandleW(None) {
            Ok(m) => HINSTANCE(m.0),
            Err(_) => return,
        };
        let icon = match LoadIconW(Some(hinstance), windows::core::PCWSTR(1 as *const u16)) {
            Ok(i) if !i.is_invalid() => i,
            _ => return,
        };
        if let Some(hwnd) = ui.window.handle.hwnd() {
            let hwnd = HWND(hwnd as *mut core::ffi::c_void);
            let _ = SendMessageW(
                hwnd,
                WM_SETICON,
                Some(WPARAM(ICON_BIG as usize)),
                Some(LPARAM(icon.0 as isize)),
            );
            let _ = SendMessageW(
                hwnd,
                WM_SETICON,
                Some(WPARAM(ICON_SMALL as usize)),
                Some(LPARAM(icon.0 as isize)),
            );
        }
    }
}

/// 创建标签控件。
fn make_label<'a>(
    parent: &'a nwg::Frame,
    pos: (i32, i32),
    size: (i32, i32),
    t: &'a str,
    font: Option<&'a nwg::Font>,
    out: &mut nwg::Label,
) -> Result<(), String> {
    let mut b = nwg::Label::builder()
        .parent(parent)
        .position(pos)
        .size(size)
        .text(t);
    if let Some(f) = font {
        b = b.font(Some(f));
    }
    b.build(out).map_err(|e| e.to_string())
}

/// 创建按钮并子类化为自绘样式；`bg_rgb` 为按钮所在区域的底色。
fn make_styled_button<'a>(
    parent: &'a nwg::Frame,
    pos: (i32, i32),
    size: (i32, i32),
    t: &'a str,
    font: Option<&'a nwg::Font>,
    out: &mut nwg::Button,
    kind: ButtonKind,
    bg_rgb: Rgb,
    scale: f64,
) -> Result<(), String> {
    let mut b = nwg::Button::builder()
        .parent(parent)
        .position(pos)
        .size(size)
        .text(t);
    if let Some(f) = font {
        b = b.font(Some(f));
    }
    b.build(out).map_err(|e| e.to_string())?;
    bind_button_style(out, kind, bg_rgb, scale);
    Ok(())
}

/// 创建全窗口尺寸的页面容器。
fn make_page(window: &nwg::Window, out: &mut nwg::Frame) -> Result<(), String> {
    nwg::Frame::builder()
        .parent(window)
        .position((0, 0))
        .size((WINDOW_W, WINDOW_H))
        .flags(nwg::FrameFlags::VISIBLE)
        .build(out)
        .map_err(|e| e.to_string())
}

fn build_ui() -> Result<Rc<Ui>, String> {
    let mut ui = Ui::default();
    let scale = nwg::scale_factor();
    enable_dark_app_mode();

    ui.resources = ThemeResources::new();
    ui.colors = Rc::new(RefCell::new(std::collections::HashMap::new()));

    let build_font = |size: u32, weight: u32, out: &mut nwg::Font| -> Result<(), String> {
        nwg::Font::builder()
            .family(FONT_FAMILY)
            .size(size)
            .weight(weight)
            .build(out)
            .map_err(|e| e.to_string())
    };
    build_font(24, 700, &mut ui.font_title)?;
    build_font(19, 600, &mut ui.font_value)?;
    build_font(12, 400, &mut ui.font_small)?;
    build_font(16, 600, &mut ui.font_primary)?;

    nwg::Window::builder()
        .title(paths::DISPLAY_NAME)
        .size((WINDOW_W, WINDOW_H))
        .center(true)
        .flags(nwg::WindowFlags::WINDOW | nwg::WindowFlags::VISIBLE)
        .build(&mut ui.window)
        .map_err(|e| e.to_string())?;

    ui.notice = nwg::Notice::create(&ui.window).map_err(|e| e.to_string())?;

    // 主窗口自身的擦除背景与深色标题栏
    let bg_brush = ui.resources.bg_brush;
    let _ = nwg::bind_raw_event_handler(&ui.window.handle, 0x20001, move |hwnd, msg, w, _l| unsafe {
        if msg == WM_ERASEBKGND {
            let hdc = HDC(w as *mut core::ffi::c_void);
            let mut rc = RECT::default();
            if GetClientRect(HWND(hwnd as *mut core::ffi::c_void), &mut rc).is_ok() {
                let _ = FillRect(hdc, &rc, HBRUSH(bg_brush as *mut core::ffi::c_void));
            }
            return Some(1);
        }
        None
    });
    if let Some(hwnd) = ui.window.handle.hwnd() {
        set_dark_title_bar(HWND(hwnd as *mut core::ffi::c_void));
    }

    build_main_page(&mut ui, scale)?;
    build_account_page(&mut ui, scale)?;
    build_settings_page(&mut ui, scale)?;
    build_diag_page(&mut ui, scale)?;

    ui.page_account.set_visible(false);
    ui.page_config.set_visible(false);
    ui.page_diag.set_visible(false);

    Ok(Rc::new(ui))
}

/// 构建主页面：状态卡片与功能入口。
///
/// 状态值标签的颜色随快照在 `apply_status` 中动态修改，初始颜色仅作占位。
fn build_main_page(ui: &mut Ui, scale: f64) -> Result<(), String> {
    make_page(&ui.window, &mut ui.page_main)?;

    make_label(&ui.page_main, (40, 38), (140, 18), "自动登录", Some(&ui.font_small), &mut ui.lbl_cap_enabled)?;
    make_label(&ui.page_main, (196, 38), (140, 18), "后台服务", Some(&ui.font_small), &mut ui.lbl_cap_daemon)?;
    make_label(&ui.page_main, (352, 38), (130, 18), "网络", Some(&ui.font_small), &mut ui.lbl_cap_network)?;

    make_label(&ui.page_main, (40, 57), (150, 30), "已关闭", Some(&ui.font_value), &mut ui.lbl_enabled)?;
    make_label(&ui.page_main, (196, 57), (150, 30), "未运行", Some(&ui.font_value), &mut ui.lbl_daemon)?;
    make_label(&ui.page_main, (352, 57), (130, 30), "未探测", Some(&ui.font_value), &mut ui.lbl_network)?;

    make_label(&ui.page_main, (40, 100), (440, 24), "账号：未配置", None, &mut ui.lbl_account)?;
    make_label(&ui.page_main, (40, 128), (440, 24), "上次认证：尚未执行认证", None, &mut ui.lbl_last_auth)?;
    make_label(
        &ui.page_main,
        (40, 156),
        (446, 24),
        "提示：系统已开启随机硬件地址，可能导致认证掉线。",
        Some(&ui.font_small),
        &mut ui.lbl_mac,
    )?;
    ui.lbl_mac.set_visible(false);

    theme::record_label(&ui.colors, &ui.lbl_cap_enabled, RGB_SUB, RGB_CARD);
    theme::record_label(&ui.colors, &ui.lbl_cap_daemon, RGB_SUB, RGB_CARD);
    theme::record_label(&ui.colors, &ui.lbl_cap_network, RGB_SUB, RGB_CARD);
    theme::record_label(&ui.colors, &ui.lbl_enabled, RGB_ORANGE, RGB_CARD);
    theme::record_label(&ui.colors, &ui.lbl_daemon, RGB_GRAY, RGB_CARD);
    theme::record_label(&ui.colors, &ui.lbl_network, RGB_GRAY, RGB_CARD);
    theme::record_label(&ui.colors, &ui.lbl_account, RGB_TEXT, RGB_CARD);
    theme::record_label(&ui.colors, &ui.lbl_last_auth, RGB_TEXT, RGB_CARD);
    theme::record_label(&ui.colors, &ui.lbl_mac, RGB_ORANGE, RGB_CARD);

    make_styled_button(&ui.page_main, (20, 212), (480, 42), "开启自动登录", Some(&ui.font_primary), &mut ui.btn_toggle, ButtonKind::Primary, RGB_BG, scale)?;
    make_styled_button(&ui.page_main, (20, 270), (232, 38), "更改账号信息", None, &mut ui.btn_account, ButtonKind::Secondary, RGB_BG, scale)?;
    make_styled_button(&ui.page_main, (268, 270), (232, 38), "设置", None, &mut ui.btn_settings, ButtonKind::Secondary, RGB_BG, scale)?;
    make_styled_button(&ui.page_main, (20, 316), (232, 38), "诊断测试", None, &mut ui.btn_diag, ButtonKind::Secondary, RGB_BG, scale)?;
    make_styled_button(&ui.page_main, (268, 316), (232, 38), "注销校园网登录", None, &mut ui.btn_logout, ButtonKind::Secondary, RGB_BG, scale)?;
    make_styled_button(&ui.page_main, (20, 362), (480, 38), "查看运行日志", None, &mut ui.btn_log, ButtonKind::Secondary, RGB_BG, scale)?;

    bind_page_theme(
        &ui.page_main,
        &ui.colors,
        vec![[20, 24, 500, 196]],
        &ui.resources,
        scale,
        RGB_TEXT,
        RGB_BG,
    );
    Ok(())
}

/// 构建账号页面：账号、密码与运营商。
fn build_account_page(ui: &mut Ui, scale: f64) -> Result<(), String> {
    make_page(&ui.window, &mut ui.page_account)?;

    make_label(&ui.page_account, (24, 18), (472, 34), "配置登录账号", Some(&ui.font_title), &mut ui.acc_title)?;
    make_label(&ui.page_account, (24, 56), (472, 20), "请填写校园网账号、密码并选择运营商，保存后立即生效。", Some(&ui.font_small), &mut ui.acc_hint)?;

    make_label(&ui.page_account, (40, 112), (80, 24), "账号：", None, &mut ui.acc_lbl_account)?;
    make_label(&ui.page_account, (40, 152), (80, 24), "密码：", None, &mut ui.acc_lbl_password)?;
    make_label(&ui.page_account, (40, 192), (80, 24), "运营商：", None, &mut ui.acc_lbl_isp)?;

    let input_flags = nwg::TextInputFlags::VISIBLE | nwg::TextInputFlags::AUTO_SCROLL | nwg::TextInputFlags::TAB_STOP;

    nwg::TextInput::builder()
        .parent(&ui.page_account)
        .position((124, 108))
        .size((350, 28))
        .flags(input_flags)
        .build(&mut ui.input_account)
        .map_err(|e| e.to_string())?;

    nwg::TextInput::builder()
        .parent(&ui.page_account)
        .position((124, 148))
        .size((350, 28))
        .flags(input_flags)
        .build(&mut ui.input_password)
        .map_err(|e| e.to_string())?;

    nwg::ComboBox::builder()
        .parent(&ui.page_account)
        .position((124, 188))
        .size((230, 28))
        .collection(vec!["校园网", "移动", "电信", "联通", "广电"])
        .selected_index(Some(0))
        .build(&mut ui.combo_isp)
        .map_err(|e| e.to_string())?;

    make_styled_button(&ui.page_account, (124, 234), (140, 36), "保存", Some(&ui.font_primary), &mut ui.btn_acc_save, ButtonKind::Primary, RGB_CARD, scale)?;
    make_styled_button(&ui.page_account, (276, 234), (140, 36), "返回主菜单", None, &mut ui.btn_acc_back, ButtonKind::Secondary, RGB_CARD, scale)?;

    theme::record_label(&ui.colors, &ui.acc_title, RGB_TEXT, RGB_BG);
    theme::record_label(&ui.colors, &ui.acc_hint, RGB_SUB, RGB_BG);
    theme::record_label(&ui.colors, &ui.acc_lbl_account, RGB_TEXT, RGB_CARD);
    theme::record_label(&ui.colors, &ui.acc_lbl_password, RGB_TEXT, RGB_CARD);
    theme::record_label(&ui.colors, &ui.acc_lbl_isp, RGB_TEXT, RGB_CARD);

    bind_page_theme(
        &ui.page_account,
        &ui.colors,
        vec![[20, 88, 500, 286]],
        &ui.resources,
        scale,
        RGB_TEXT,
        RGB_BG,
    );

    if let Some(hwnd) = ui.input_password.handle.hwnd() {
        unsafe {
            SendMessageW(
                HWND(hwnd as *mut core::ffi::c_void),
                EM_SETPASSWORDCHAR,
                Some(WPARAM('*' as usize)),
                Some(LPARAM(0)),
            );
        }
    }
    Ok(())
}

/// 构建设置页面：参数配置卡片与自启/卸载卡片。
fn build_settings_page(ui: &mut Ui, scale: f64) -> Result<(), String> {
    make_page(&ui.window, &mut ui.page_config)?;

    make_label(&ui.page_config, (24, 16), (472, 34), "设置", Some(&ui.font_title), &mut ui.cfg_title)?;

    let input_flags = nwg::TextInputFlags::VISIBLE | nwg::TextInputFlags::AUTO_SCROLL | nwg::TextInputFlags::TAB_STOP;
    let number_flags = input_flags | nwg::TextInputFlags::NUMBER;

    make_label(&ui.page_config, (34, 66), (206, 24), "探测间隔（秒） 3~3600", None, &mut ui.cfg_lbl_interval)?;
    nwg::TextInput::builder().parent(&ui.page_config).position((242, 62)).size((240, 26)).flags(number_flags).build(&mut ui.cfg_interval).map_err(|e| e.to_string())?;
    make_label(&ui.page_config, (34, 98), (206, 24), "尝试次数 1~10", None, &mut ui.cfg_lbl_retry_count)?;
    nwg::TextInput::builder().parent(&ui.page_config).position((242, 94)).size((240, 26)).flags(number_flags).build(&mut ui.cfg_retry_count).map_err(|e| e.to_string())?;
    make_label(&ui.page_config, (34, 130), (206, 24), "探测超时（毫秒） 500~10000", None, &mut ui.cfg_lbl_timeout)?;
    nwg::TextInput::builder().parent(&ui.page_config).position((242, 126)).size((240, 26)).flags(number_flags).build(&mut ui.cfg_timeout).map_err(|e| e.to_string())?;
    make_label(&ui.page_config, (34, 162), (206, 24), "探测地址（域名/IPv4）", None, &mut ui.cfg_lbl_host)?;
    nwg::TextInput::builder().parent(&ui.page_config).position((242, 158)).size((240, 26)).flags(input_flags).build(&mut ui.cfg_host).map_err(|e| e.to_string())?;
    make_label(&ui.page_config, (34, 194), (206, 24), "重试间隔（秒） 10~3600", None, &mut ui.cfg_lbl_retry_interval)?;
    nwg::TextInput::builder().parent(&ui.page_config).position((242, 190)).size((240, 26)).flags(number_flags).build(&mut ui.cfg_retry_interval).map_err(|e| e.to_string())?;
    make_label(&ui.page_config, (34, 226), (206, 24), "日志记录", None, &mut ui.cfg_lbl_log)?;
    nwg::ComboBox::builder()
        .parent(&ui.page_config)
        .position((242, 222))
        .size((240, 26))
        .collection(vec!["关闭", "错误", "调试"])
        .selected_index(Some(0))
        .build(&mut ui.combo_log)
        .map_err(|e| e.to_string())?;
    make_label(&ui.page_config, (34, 258), (206, 24), "日志数量上限 50~2000", None, &mut ui.cfg_lbl_log_max)?;
    nwg::TextInput::builder().parent(&ui.page_config).position((242, 254)).size((240, 26)).flags(number_flags).build(&mut ui.cfg_log_max).map_err(|e| e.to_string())?;

    make_styled_button(&ui.page_config, (242, 304), (120, 36), "保存", Some(&ui.font_primary), &mut ui.btn_cfg_save, ButtonKind::Primary, RGB_BG, scale)?;
    make_styled_button(&ui.page_config, (366, 304), (116, 36), "返回主菜单", None, &mut ui.btn_cfg_back, ButtonKind::Secondary, RGB_BG, scale)?;

    make_styled_button(&ui.page_config, (34, 366), (214, 36), "开启开机自启动", None, &mut ui.btn_autostart, ButtonKind::Secondary, RGB_CARD, scale)?;
    make_styled_button(&ui.page_config, (270, 366), (212, 36), "卸载此程序", None, &mut ui.btn_uninstall, ButtonKind::Danger, RGB_CARD, scale)?;

    theme::record_label(&ui.colors, &ui.cfg_title, RGB_TEXT, RGB_BG);
    theme::record_label(&ui.colors, &ui.cfg_lbl_interval, RGB_TEXT, RGB_CARD);
    theme::record_label(&ui.colors, &ui.cfg_lbl_retry_count, RGB_TEXT, RGB_CARD);
    theme::record_label(&ui.colors, &ui.cfg_lbl_timeout, RGB_TEXT, RGB_CARD);
    theme::record_label(&ui.colors, &ui.cfg_lbl_host, RGB_TEXT, RGB_CARD);
    theme::record_label(&ui.colors, &ui.cfg_lbl_retry_interval, RGB_TEXT, RGB_CARD);
    theme::record_label(&ui.colors, &ui.cfg_lbl_log, RGB_TEXT, RGB_CARD);
    theme::record_label(&ui.colors, &ui.cfg_lbl_log_max, RGB_TEXT, RGB_CARD);

    bind_page_theme(
        &ui.page_config,
        &ui.colors,
        vec![[20, 56, 500, 292], [20, 352, 500, 418]],
        &ui.resources,
        scale,
        RGB_TEXT,
        RGB_BG,
    );
    Ok(())
}

/// 构建诊断页面：等宽文本输出框与三项操作按钮。
fn build_diag_page(ui: &mut Ui, scale: f64) -> Result<(), String> {
    make_page(&ui.window, &mut ui.page_diag)?;

    make_label(&ui.page_diag, (24, 16), (472, 34), "诊断测试", Some(&ui.font_title), &mut ui.diag_title)?;

    nwg::TextBox::builder()
        .parent(&ui.page_diag)
        .position((20, 54))
        .size((480, 306))
        .flags(nwg::TextBoxFlags::VISIBLE | nwg::TextBoxFlags::VSCROLL | nwg::TextBoxFlags::AUTOVSCROLL)
        .build(&mut ui.diag_output)
        .map_err(|e| e.to_string())?;

    make_styled_button(&ui.page_diag, (20, 372), (140, 36), "开始诊断", Some(&ui.font_primary), &mut ui.btn_diag_run, ButtonKind::Primary, RGB_BG, scale)?;
    make_styled_button(&ui.page_diag, (172, 372), (150, 36), "发送认证请求", None, &mut ui.btn_diag_auth, ButtonKind::Secondary, RGB_BG, scale)?;
    make_styled_button(&ui.page_diag, (356, 372), (144, 36), "返回主菜单", None, &mut ui.btn_diag_back, ButtonKind::Secondary, RGB_BG, scale)?;

    theme::record_label(&ui.colors, &ui.diag_title, RGB_TEXT, RGB_BG);

    bind_page_theme(
        &ui.page_diag,
        &ui.colors,
        Vec::new(),
        &ui.resources,
        scale,
        RGB_TEXT,
        RGB_BG,
    );
    Ok(())
}

fn show_page(ui: &Ui, page: Page) {
    ui.page_main.set_visible(page == Page::Main);
    ui.page_account.set_visible(page == Page::Account);
    ui.page_config.set_visible(page == Page::Config);
    ui.page_diag.set_visible(page == Page::Diag);
}

/// 更新状态标签文本与前景色。
fn set_status(ui: &Ui, ctrl: &nwg::Label, text_value: &str, rgb: Rgb) {
    set_label_color(&ui.colors, ctrl, rgb);
    ctrl.set_text(text_value);
}

/// 仅在文字变化时设置按钮文字。
///
/// `SetWindowTextW` 会触发系统按原生主题重绘按钮并覆盖自绘结果，
/// 因此每次实际变更后立即失效并同步重绘，使自绘子类重新接管；
/// 文字未变时直接返回，避免周期性重复触发原生重绘。
fn set_button_text(btn: &nwg::Button, text_value: &str) {
    if btn.text() == text_value {
        return;
    }
    btn.set_text(text_value);
    if let Some(hwnd) = btn.handle.hwnd() {
        unsafe {
            let hwnd = HWND(hwnd as *mut core::ffi::c_void);
            let _ = InvalidateRect(Some(hwnd), None, false);
            let _ = UpdateWindow(hwnd);
        }
    }
}

fn send_command(ui: &Ui, cmd: Command) {
    if let Some(tx) = ui.worker_tx.borrow().as_ref() {
        let _ = tx.send(cmd);
    }
}

/// 启动自启检查的判定：仅第一次快照参与判断，返回本轮需要提示修复的问题描述。
///
/// 之后快捷方式被用户主动关闭（删除）属于正常状态变化，不得再次触发修复提示。
fn startup_issue_to_prompt(checked: &mut bool, issue: Option<&str>) -> Option<String> {
    if *checked {
        return None;
    }
    *checked = true;
    issue.map(|s| s.to_string())
}

/// 依据状态快照刷新界面；不执行任何阻塞或系统调用。
fn apply_status(ui: &Ui, snap: &StatusSnapshot) {
    *ui.snapshot.borrow_mut() = snap.clone();

    if snap.enabled {
        set_status(ui, &ui.lbl_enabled, "已开启", RGB_GREEN);
    } else {
        set_status(ui, &ui.lbl_enabled, "已关闭", RGB_ORANGE);
    }

    if snap.daemon_running {
        set_status(ui, &ui.lbl_daemon, "运行中", RGB_GREEN);
    } else if snap.enabled {
        set_status(ui, &ui.lbl_daemon, "未运行", RGB_ORANGE);
    } else {
        set_status(ui, &ui.lbl_daemon, "未运行", RGB_GRAY);
    }

    if snap.last_probe_time.is_empty() {
        set_status(ui, &ui.lbl_network, "未探测", RGB_GRAY);
    } else if snap.last_probe_ok {
        set_status(ui, &ui.lbl_network, "正常", RGB_GREEN);
    } else {
        set_status(ui, &ui.lbl_network, "已断开", RGB_RED);
    }

    let account_text = if snap.config_exists && !snap.account.is_empty() {
        format!("账号：{}", snap.account)
    } else {
        "账号：未配置".to_string()
    };
    ui.lbl_account.set_text(&account_text);

    let last_auth_text = if snap.last_auth_time.is_empty() {
        "上次认证：尚未执行认证".to_string()
    } else {
        format!(
            "上次认证：{}（{}）",
            snap.last_auth_time, snap.last_auth_result
        )
    };
    ui.lbl_last_auth.set_text(&last_auth_text);

    ui.lbl_mac.set_visible(snap.mac_randomized);

    set_button_text(
        &ui.btn_toggle,
        if snap.enabled {
            text::TRAY_TOGGLE_OFF
        } else {
            text::TRAY_TOGGLE_ON
        },
    );
    set_button_text(
        &ui.btn_autostart,
        if snap.autostart_on {
            "关闭开机自启动"
        } else {
            "开启开机自启动"
        },
    );

    let mut checked = ui.startup_checked.get();
    if let Some(detail) = startup_issue_to_prompt(&mut checked, snap.startup_issue.as_deref()) {
        let content = format!("[提示] {}。\n是否立即修复开机自启？", detail);
        if dialog::confirm(&content) {
            send_command(ui, Command::RepairAutostart);
        }
    }
    ui.startup_checked.set(checked);
}

/// 在 UI 线程应用一条功能线程事件；消息框为模态，期间新到事件留在队列等待下次处理。
fn apply_event(ui: &Ui, ev: Event) {
    match ev {
        Event::Status(snap) => apply_status(ui, &snap),
        Event::ShowMain => show_page(ui, Page::Main),
        Event::ShowAccount => open_account_page(ui),
        Event::Message { is_error, text } => {
            if is_error {
                dialog::error(&text);
            } else {
                dialog::info(&text);
            }
        }
        Event::DiagDone { text } => {
            ui.diag_output.set_text(&text);
        }
        Event::AuthText { text } => {
            let mut all = ui.diag_output.text();
            all.push_str(&text);
            ui.diag_output.set_text(&all);
        }
        Event::ExitApp => nwg::stop_thread_dispatch(),
    }
}

/// 取出并顺序处理事件队列中的全部事件。
fn apply_pending_events(ui: &Ui) {
    let queue: Vec<Event> = {
        let mut guard = ui.events.lock().unwrap_or_else(|e| e.into_inner());
        std::mem::take(&mut *guard)
    };
    for ev in queue {
        apply_event(ui, ev);
    }
}

fn open_account_page(ui: &Ui) {
    let config = Config::load(&paths::config_path()).unwrap_or_default();
    ui.input_account.set_text(&config.account);
    ui.input_password.set_text(&config.password);
    ui.combo_isp.set_selection(Some(
        isp::index_of_suffix(&config.account_suffix).clamp(0, 4) as usize,
    ));
    show_page(ui, Page::Account);
    ui.input_account.set_focus();
}

fn save_account(ui: &Ui) {
    let account = ui.input_account.text().trim().to_string();
    let password = ui.input_password.text();
    if account.is_empty() {
        dialog::error("账号不能为空。");
        return;
    }
    if password.is_empty() {
        dialog::error("密码不能为空。");
        return;
    }
    let isp_index = ui.combo_isp.selection().unwrap_or(0) as i32;
    send_command(
        ui,
        Command::SaveAccount {
            account,
            password,
            isp_index,
        },
    );
}

fn log_combo_index(config: &Config) -> usize {
    if !config.log_enabled {
        return 0;
    }
    match logger::parse_level(&config.log_level_text) {
        logger::LogLevel::Off => 0,
        logger::LogLevel::Problem => 1,
        logger::LogLevel::All => 2,
    }
}

fn open_config_page(ui: &Ui) {
    let config = match Config::load(&paths::config_path()) {
        Some(c) => c,
        None => {
            dialog::error("配置文件不存在，请先配置登录账号。");
            return;
        }
    };
    ui.cfg_interval.set_text(&config.probe_interval_sec.to_string());
    ui.cfg_retry_count.set_text(&config.retry_count.to_string());
    ui.cfg_timeout.set_text(&config.probe_timeout_ms.to_string());
    ui.cfg_host.set_text(&config.probe_host);
    ui.cfg_retry_interval.set_text(&config.retry_interval_sec.to_string());
    ui.combo_log.set_selection(Some(log_combo_index(&config)));
    ui.cfg_log_max.set_text(&config.log_max_lines.to_string());
    show_page(ui, Page::Config);
}

/// 解析整数输入框并校验区间；非法输入返回可直接展示的错误信息。
fn parse_int_field(input: &nwg::TextInput, name: &str, min: i32, max: i32) -> Result<i32, String> {
    match input.text().trim().parse::<i32>() {
        Ok(v) if v >= min && v <= max => Ok(v),
        _ => Err(format!("{}：请输入 {} 至 {} 之间的整数。", name, min, max)),
    }
}

/// 校验设置页输入后提交保存；数值区间与地址格式错误在 UI 线程即时提示。
fn save_config(ui: &Ui) {
    if !ui.snapshot.borrow().config_exists {
        dialog::error("配置文件不存在，请先配置登录账号。");
        return;
    }

    let interval = match parse_int_field(
        &ui.cfg_interval,
        "探测间隔（秒）",
        paths::PROBE_INTERVAL_MIN,
        paths::PROBE_INTERVAL_MAX,
    ) {
        Ok(v) => v,
        Err(msg) => {
            dialog::error(&msg);
            return;
        }
    };
    let retry_count = match parse_int_field(
        &ui.cfg_retry_count,
        "尝试次数",
        paths::RETRY_COUNT_MIN,
        paths::RETRY_COUNT_MAX,
    ) {
        Ok(v) => v,
        Err(msg) => {
            dialog::error(&msg);
            return;
        }
    };
    let timeout = match parse_int_field(
        &ui.cfg_timeout,
        "探测超时（毫秒）",
        paths::TIMEOUT_MIN_MS,
        paths::TIMEOUT_MAX_MS,
    ) {
        Ok(v) => v,
        Err(msg) => {
            dialog::error(&msg);
            return;
        }
    };
    let retry_interval = match parse_int_field(
        &ui.cfg_retry_interval,
        "重试间隔（秒）",
        paths::RETRY_INTERVAL_MIN,
        paths::RETRY_INTERVAL_MAX,
    ) {
        Ok(v) => v,
        Err(msg) => {
            dialog::error(&msg);
            return;
        }
    };
    let log_max = match parse_int_field(
        &ui.cfg_log_max,
        "日志数量上限",
        paths::LOG_MAX_LINES_MIN,
        paths::LOG_MAX_LINES_MAX,
    ) {
        Ok(v) => v,
        Err(msg) => {
            dialog::error(&msg);
            return;
        }
    };
    let host = ui.cfg_host.text().trim().to_string();
    if !net::is_valid_host(&host) {
        dialog::error("探测地址：请输入合法的 IPv4 地址或域名。");
        return;
    }
    let log_index = ui.combo_log.selection().unwrap_or(1);
    send_command(
        ui,
        Command::SaveConfig {
            interval,
            retry_count,
            timeout,
            host,
            retry_interval,
            log_max,
            log_index,
        },
    );
}

fn open_log() {
    let log_path = paths::log_path();
    if !log_path.exists() {
        dialog::info(text::TRAY_LOG_MISSING);
        return;
    }
    shell::start_detached(&log_path.to_string_lossy(), "", false);
}

/// 注销确认流程：二次确认是否同时关闭自动登录后提交后台执行。
fn do_logout(ui: &Ui) {
    let snap = ui.snapshot.borrow().clone();
    if !snap.has_credentials {
        dialog::error(text::LOGOUT_NEEDS_ACCOUNT);
        return;
    }

    if !dialog::confirm("确定要注销当前校园网登录吗？注销后将无法访问外网。") {
        return;
    }

    let disable_enabled = snap.daemon_running
        && dialog::confirm("检测到后台服务正在运行，注销后会被自动重新登录。\n是否同时关闭自动登录？");
    send_command(ui, Command::Logout { disable_enabled });
}

fn do_uninstall(ui: &Ui) {
    let content = format!(
        "确定要卸载本程序吗？\n将删除 {} 和所有配置文件。",
        paths::install_dir().to_string_lossy()
    );
    if !dialog::confirm(&content) {
        return;
    }
    send_command(ui, Command::Uninstall);
}

fn open_diag_page(ui: &Ui) {
    ui.diag_output.set_text("点击“开始诊断”检查网卡与网络连通性。");
    send_command(ui, Command::ResetDiagNic);
    show_page(ui, Page::Diag);
}

fn run_diagnostics(ui: &Ui) {
    ui.diag_output.set_text("正在诊断，请稍候...");
    send_command(ui, Command::Diagnostics);
}

fn diag_send_auth(ui: &Ui) {
    send_command(ui, Command::DiagAuth);
}

fn on_event(ui: &Rc<Ui>, evt: nwg::Event, evt_data: nwg::EventData, handle: nwg::ControlHandle) {
    match evt {
        nwg::Event::OnButtonClick => {
            if handle == ui.btn_toggle.handle {
                send_command(ui, Command::ToggleEnabled);
            } else if handle == ui.btn_account.handle {
                open_account_page(ui);
            } else if handle == ui.btn_settings.handle {
                open_config_page(ui);
            } else if handle == ui.btn_diag.handle {
                open_diag_page(ui);
            } else if handle == ui.btn_logout.handle {
                do_logout(ui);
            } else if handle == ui.btn_autostart.handle {
                send_command(ui, Command::ToggleAutostart);
            } else if handle == ui.btn_log.handle {
                open_log();
            } else if handle == ui.btn_uninstall.handle {
                do_uninstall(ui);
            } else if handle == ui.btn_acc_save.handle {
                save_account(ui);
            } else if handle == ui.btn_acc_back.handle {
                show_page(ui, Page::Main);
            } else if handle == ui.btn_cfg_save.handle {
                save_config(ui);
            } else if handle == ui.btn_cfg_back.handle {
                show_page(ui, Page::Main);
            } else if handle == ui.btn_diag_run.handle {
                run_diagnostics(ui);
            } else if handle == ui.btn_diag_auth.handle {
                diag_send_auth(ui);
            } else if handle == ui.btn_diag_back.handle {
                show_page(ui, Page::Main);
            }
        }
        nwg::Event::OnNotice => {
            if handle == ui.notice.handle {
                apply_pending_events(ui);
            }
        }
        nwg::Event::OnWindowClose => {
            if handle == ui.window.handle {
                if let nwg::EventData::OnWindowClose(data) = evt_data {
                    data.close(true);
                }
                nwg::stop_thread_dispatch();
            }
        }
        _ => {}
    }
}

/// 单实例：创建并持有 `MUTEX_UI`；已有实例运行时返回 `false`。
///
/// 互斥体句柄不主动关闭，随进程退出由系统释放；创建失败时放行运行。
fn acquire_ui_instance() -> bool {
    unsafe {
        let name = crate::winutil::to_wide(paths::MUTEX_UI);
        match CreateMutexW(None, true, crate::winutil::pcwstr(&name)) {
            Ok(_) => GetLastError() != ERROR_ALREADY_EXISTS,
            Err(_) => true,
        }
    }
}

/// 将已存在的主界面窗口还原并切到前台；窗口尚未创建时静默返回。
fn activate_existing_ui() {
    unsafe {
        let title = crate::winutil::to_wide(paths::DISPLAY_NAME);
        let Ok(hwnd) = FindWindowW(windows::core::w!("NativeWindowsGuiWindow"), crate::winutil::pcwstr(&title))
        else {
            return;
        };
        if hwnd.is_invalid() {
            return;
        }
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        } else {
            let _ = ShowWindow(hwnd, SW_SHOW);
        }
        let _ = SetForegroundWindow(hwnd);
    }
}

/// 安装版主界面入口。
///
/// 单实例检查先于任何窗口创建；重复启动时激活已有窗口并返回 0。
/// 事件循环退出后通知功能线程结束并解绑事件处理器。
pub fn run_installed_gui() -> i32 {
    if !acquire_ui_instance() {
        activate_existing_ui();
        return 0;
    }

    nwg::enable_visual_styles();
    if nwg::init().is_err() {
        return 1;
    }
    setup_font();

    let ui = match build_ui() {
        Ok(u) => u,
        Err(e) => {
            dialog::error(&format!("界面初始化失败：{}", e));
            return 1;
        }
    };
    set_window_icon(&ui);
    if let Some(hwnd) = ui.window.handle.hwnd() {
        unsafe { theme_dark_controls(HWND(hwnd as *mut core::ffi::c_void)) };
    }

    // 首次使用（尚未配置账号）直接进入账号配置页
    let config = Config::load(&paths::config_path());
    let needs_account = match &config {
        Some(c) => c.account.is_empty() || c.password.is_empty(),
        None => true,
    };
    if needs_account {
        open_account_page(&ui);
    } else {
        show_page(&ui, Page::Main);
    }

    let weak = Rc::downgrade(&ui);
    let handler = nwg::full_bind_event_handler(&ui.window.handle, move |evt, evt_data, handle| {
        if let Some(ui) = weak.upgrade() {
            on_event(&ui, evt, evt_data, handle);
        }
    });

    let (tx, rx) = mpsc::channel::<Command>();
    *ui.worker_tx.borrow_mut() = Some(tx);
    let alive: Arc<AtomicBool> = worker::spawn(rx, ui.notice.sender(), ui.events.clone());

    nwg::dispatch_thread_events();

    alive.store(false, Ordering::Relaxed);
    nwg::unbind_event_handler(&handler);
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gui_builds() {
        nwg::enable_visual_styles();
        assert!(nwg::init().is_ok());
        setup_font();
        let ui = build_ui();
        assert!(
            ui.is_ok(),
            "build_ui failed: {:?}",
            ui.err().map(|e| e.to_string())
        );
        let ui = ui.unwrap();
        set_window_icon(&ui);
        apply_status(&ui, &StatusSnapshot::default());
    }

    #[test]
    fn startup_issue_prompted_only_at_startup() {
        let mut checked = false;
        assert_eq!(startup_issue_to_prompt(&mut checked, None), None);
        assert!(checked);
        assert_eq!(
            startup_issue_to_prompt(&mut checked, Some("开机自启快捷方式不存在")),
            None
        );

        let mut checked = false;
        assert_eq!(
            startup_issue_to_prompt(&mut checked, Some("开机自启快捷方式不存在")).as_deref(),
            Some("开机自启快捷方式不存在")
        );
        assert_eq!(
            startup_issue_to_prompt(&mut checked, Some("开机自启快捷方式不存在")),
            None
        );
    }
}
