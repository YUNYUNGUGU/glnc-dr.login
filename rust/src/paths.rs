use std::ffi::c_void;
use std::path::{Path, PathBuf};

use windows::core::PWSTR;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Registry::{
    RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, HKEY, HKEY_LOCAL_MACHINE, KEY_ENUMERATE_SUB_KEYS,
    KEY_READ,
};
use windows::Win32::System::RemoteDesktop::{
    WTSFreeMemory, WTSGetActiveConsoleSessionId, WTSQuerySessionInformationW, WTSUserName,
};
use windows::Win32::UI::Shell::{
    SHGetKnownFolderPath, FOLDERID_CommonPrograms, FOLDERID_PublicDesktop, KNOWN_FOLDER_FLAG,
};

use crate::winutil::{from_wide_ptr, pcwstr, to_wide};

pub const DISPLAY_NAME: &str = "桂林师院校园网自动登录";
pub const APP_VERSION: &str = "2.0.0";

pub const EXE_NAME: &str = "GuishiNetLogin.exe";
pub const MARKER_FILE: &str = "install.marker";
pub const CONFIG_FILE: &str = "config.json";
pub const STATE_FILE: &str = "state.json";
pub const LOG_FILE: &str = "log.txt";
pub const NOTE_FILE: &str = "卸载说明.txt";
pub const SHORTCUT_FILE: &str = "桂林师院校园网助手.lnk";
pub const START_MENU_FOLDER: &str = "桂林师院校园网自动登录";
pub const START_MENU_SHORTCUT_FILE: &str = "桂林师院校园网自动登录.lnk";
pub const UNINSTALL_SHORTCUT_FILE: &str = "卸载 桂林师院校园网自动登录.lnk";
pub const DESKTOP_SHORTCUT_FILE: &str = "桂林师院校园网自动登录.lnk";
pub const PUBLISHER: &str = "桂林师范学院校园网助手";

pub const LEGACY_START_MENU_FOLDER: &str = "桂林师院校园网自动认证";
pub const LEGACY_START_MENU_SHORTCUT_FILE: &str = "桂林师院校园网自动认证.lnk";
pub const LEGACY_UNINSTALL_SHORTCUT_FILE: &str = "卸载 桂林师院校园网自动认证.lnk";
pub const LEGACY_DESKTOP_SHORTCUT_FILE: &str = "桂林师院校园网自动认证.lnk";

pub const ARG_BOOT: &str = "-boot";
pub const ARG_INSTALLED: &str = "-installed";
pub const ARG_INSTALL_ELEVATED: &str = "-install-elevated";
pub const ARG_UNINSTALL_ELEVATED: &str = "-uninstall-elevated";
pub const ARG_REPAIR_ELEVATED: &str = "-repair-elevated";
pub const ARG_UPDATE_ELEVATED: &str = "-update-elevated";
pub const ARG_UNINSTALL: &str = "-uninstall";
pub const ARG_UNINSTALL_QUIET: &str = "-uninstall-quiet";

/// 会话内命名对象，跨会话实例互不干扰。
pub const MUTEX_DAEMON: &str = "Local\\GuishiNet_Daemon";
pub const MUTEX_UI: &str = "Local\\GuishiNet_UI";
pub const EVENT_READY_PREFIX: &str = "Local\\GuishiReady_";
pub const EVENT_WAKE_DAEMON: &str = "Local\\GuishiNet_Wake";

pub const LOG_MAX_LINES: i32 = 300;
pub const LOG_MAX_LINES_MIN: i32 = 50;
pub const LOG_MAX_LINES_MAX: i32 = 2000;
pub const LOG_KEEP_MARGIN_LINES: i32 = 40;
pub const COPY_VERIFY_TIMEOUT_MS: u64 = 30000;
pub const COPY_VERIFY_INTERVAL_MS: u64 = 1000;
pub const UPDATE_COPY_TIMEOUT_MS: u64 = 10000;
pub const UPDATE_COPY_RETRY_MS: u64 = 300;
pub const CHILD_READY_TIMEOUT_MS: u32 = 15000;
pub const DAEMON_IDLE_POLL_MS: u32 = 5000;
pub const HTTP_TIMEOUT_MS: u32 = 10000;
pub const PROCESS_KILL_WAIT_MS: u32 = 3000;
pub const DIRECTORY_REMOVE_WAIT_MS: u64 = 15000;

pub const PROBE_INTERVAL_MIN: i32 = 3;
pub const PROBE_INTERVAL_MAX: i32 = 3600;
pub const RETRY_COUNT_MIN: i32 = 1;
pub const RETRY_COUNT_MAX: i32 = 10;
pub const TIMEOUT_MIN_MS: i32 = 500;
pub const TIMEOUT_MAX_MS: i32 = 10000;
pub const RETRY_INTERVAL_MIN: i32 = 10;
pub const RETRY_INTERVAL_MAX: i32 = 3600;

pub const NOTIFY_TEXT_LIMIT: usize = 180;
pub const NOTIFY_VISIBLE_MS: u32 = 8000;

pub const INSTALL_FOLDER_NAME: &str = "GuishiCampusNet";
pub const LEGACY_INSTALL_DIR: &str = r"C:\GuishiCampusNet";

/// 系统 Program Files 目录；缺失环境变量时按 64 位系统的默认位置回退。
pub fn program_files_dir() -> PathBuf {
    match std::env::var_os("ProgramFiles") {
        Some(v) if !v.is_empty() => PathBuf::from(v),
        _ => PathBuf::from(r"C:\Program Files"),
    }
}

/// 当前安装目录。
pub fn install_dir() -> PathBuf {
    program_files_dir().join(INSTALL_FOLDER_NAME)
}

/// 旧版本安装目录，仅供升级迁移与卸载清理使用。
pub fn legacy_install_dir() -> PathBuf {
    PathBuf::from(LEGACY_INSTALL_DIR)
}

/// 安装目录内的主程序路径。
pub fn installed_exe() -> PathBuf {
    install_dir().join(EXE_NAME)
}

/// 旧安装目录内的主程序路径。
pub fn legacy_installed_exe() -> PathBuf {
    legacy_install_dir().join(EXE_NAME)
}

/// 旧安装目录的安装标记路径。
pub fn legacy_marker_path() -> PathBuf {
    legacy_install_dir().join(MARKER_FILE)
}

/// 旧安装目录的配置文件路径。
pub fn legacy_config_path() -> PathBuf {
    legacy_install_dir().join(CONFIG_FILE)
}

/// 旧安装目录的运行状态路径。
pub fn legacy_state_path() -> PathBuf {
    legacy_install_dir().join(STATE_FILE)
}

/// 旧安装目录的日志路径。
pub fn legacy_log_path() -> PathBuf {
    legacy_install_dir().join(LOG_FILE)
}

/// 安装标记路径，记录已安装版本与程序文件校验信息。
pub fn marker_path() -> PathBuf {
    install_dir().join(MARKER_FILE)
}

/// 配置文件路径。
pub fn config_path() -> PathBuf {
    install_dir().join(CONFIG_FILE)
}

/// 运行状态文件路径。
pub fn state_path() -> PathBuf {
    install_dir().join(STATE_FILE)
}

/// 日志文件路径。
pub fn log_path() -> PathBuf {
    install_dir().join(LOG_FILE)
}

/// 卸载说明文件路径。
pub fn note_path() -> PathBuf {
    install_dir().join(NOTE_FILE)
}

/// 当前登录用户的开机启动目录。
pub fn startup_dir() -> PathBuf {
    resolve_startup_dir()
}

/// 所有用户共享的开始菜单程序组目录，不存在时创建。
pub fn start_menu_dir() -> PathBuf {
    resolve_common_folder(&FOLDERID_CommonPrograms, true, Some(START_MENU_FOLDER))
}

/// 公共桌面目录，不存在时创建。
pub fn desktop_dir() -> PathBuf {
    resolve_common_folder(&FOLDERID_PublicDesktop, false, None)
}

/// 开机自启快捷方式路径。
pub fn shortcut_path() -> PathBuf {
    startup_dir().join(SHORTCUT_FILE)
}

/// 开始菜单主程序快捷方式路径。
pub fn start_menu_shortcut_path() -> PathBuf {
    start_menu_dir().join(START_MENU_SHORTCUT_FILE)
}

/// 开始菜单卸载快捷方式路径。
pub fn uninstall_shortcut_path() -> PathBuf {
    start_menu_dir().join(UNINSTALL_SHORTCUT_FILE)
}

/// 公共桌面快捷方式路径。
pub fn desktop_shortcut_path() -> PathBuf {
    desktop_dir().join(DESKTOP_SHORTCUT_FILE)
}

/// 旧名称的开始菜单程序组目录。
pub fn legacy_start_menu_dir() -> PathBuf {
    start_menu_dir()
        .parent()
        .map(|p| p.join(LEGACY_START_MENU_FOLDER))
        .unwrap_or_else(|| PathBuf::from(LEGACY_START_MENU_FOLDER))
}

/// 旧名称的开始菜单快捷方式路径。
pub fn legacy_start_menu_shortcut_path() -> PathBuf {
    legacy_start_menu_dir().join(LEGACY_START_MENU_SHORTCUT_FILE)
}

/// 旧名称的开始菜单卸载快捷方式路径。
pub fn legacy_uninstall_shortcut_path() -> PathBuf {
    legacy_start_menu_dir().join(LEGACY_UNINSTALL_SHORTCUT_FILE)
}

/// 旧名称的桌面快捷方式路径。
pub fn legacy_desktop_shortcut_path() -> PathBuf {
    desktop_dir().join(LEGACY_DESKTOP_SHORTCUT_FILE)
}

/// 当前进程的可执行文件路径。
pub fn self_exe() -> PathBuf {
    std::env::current_exe().unwrap_or_else(|_| {
        std::env::args_os()
            .next()
            .map(PathBuf::from)
            .unwrap_or_default()
    })
}

/// 判断两个路径是否指向同一位置，忽略大小写、斜杠方向与结尾分隔符。
pub fn same_path(left: &Path, right: &Path) -> bool {
    let a = normalize_path(left);
    let b = normalize_path(right);
    if a.is_empty() || b.is_empty() {
        return false;
    }
    a.eq_ignore_ascii_case(&b) || a.to_lowercase() == b.to_lowercase()
}

/// 词法归一化路径：拼接相对路径的当前目录，折叠 `.` 与 `..`，不访问文件系统。
fn normalize_path(path: &Path) -> String {
    let s = path.to_string_lossy().replace('/', "\\");
    let s = s.trim_end_matches('\\').to_string();
    let full = if Path::new(&s).is_absolute() {
        s
    } else {
        match std::env::current_dir() {
            Ok(cwd) => format!(
                "{}\\{}",
                cwd.to_string_lossy().replace('/', "\\").trim_end_matches('\\'),
                s
            ),
            Err(_) => s,
        }
    };
    lexical_clean(&full)
}

/// 折叠路径片段；复杂度 O(n)。
fn lexical_clean(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    let has_root = path.starts_with('\\');
    for seg in path.split('\\') {
        match seg {
            "" | "." => {}
            ".." => {
                if !parts.is_empty() {
                    parts.pop();
                }
            }
            other => parts.push(other),
        }
    }
    let joined = parts.join("\\");
    if has_root {
        format!("\\{}", joined)
    } else {
        joined
    }
}

/// 判断 `path` 是否位于 `directory` 之下（按词法比较，不解析符号链接）。
pub fn is_under(path: &Path, directory: &Path) -> bool {
    let dir = normalize_path(directory);
    let p = normalize_path(path);
    if dir.is_empty() || p.is_empty() {
        return false;
    }
    let prefix = format!("{}\\", dir).to_lowercase();
    let p_lower = p.to_lowercase();
    p_lower.len() >= prefix.len() && p_lower.starts_with(&prefix)
}

/// 解析所有用户共享的已知文件夹；失败时回退到环境变量或临时目录。
fn resolve_common_folder(
    known: &windows::core::GUID,
    is_programs: bool,
    leaf: Option<&str>,
) -> PathBuf {
    let mut directory = String::new();
    unsafe {
        if let Ok(pwstr) = SHGetKnownFolderPath(known, KNOWN_FOLDER_FLAG(0), None) {
            directory = from_wide_ptr(pwstr.0);
            CoTaskMemFree(Some(pwstr.0 as *const c_void));
        }
    }

    if directory.is_empty() {
        if is_programs {
            if let Ok(appdata) = std::env::var("APPDATA") {
                directory = format!("{}\\Microsoft\\Windows\\Start Menu\\Programs", appdata);
            }
        } else if let Ok(profile) = std::env::var("USERPROFILE") {
            directory = format!("{}\\Desktop", profile);
        }
    }
    if directory.is_empty() {
        directory = std::env::temp_dir().to_string_lossy().to_string();
    }

    let mut result = PathBuf::from(directory);
    if let Some(leaf) = leaf {
        result = result.join(leaf);
    }
    let _ = std::fs::create_dir_all(&result);
    result
}

/// 解析启动目录。提权进程的 `APPDATA` 可能指向其他账户，
/// 因此优先按控制台会话用户名在 ProfileList 中查找真实用户目录。
fn resolve_startup_dir() -> PathBuf {
    if let Some(profile) = resolve_console_user_profile() {
        let dir = PathBuf::from(profile)
            .join("AppData")
            .join("Roaming")
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("Startup");
        let _ = std::fs::create_dir_all(&dir);
        return dir;
    }

    let appdata = std::env::var("APPDATA").unwrap_or_default();
    let dir = PathBuf::from(appdata)
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs")
        .join("Startup");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// 通过 WTS 会话用户名与 HKLM ProfileList 得到控制台用户的用户目录。
fn resolve_console_user_profile() -> Option<String> {
    let mut user_name = String::new();
    unsafe {
        let session_id = WTSGetActiveConsoleSessionId();
        if session_id != 0xFFFFFFFF {
            let mut buffer = PWSTR::null();
            let mut bytes: u32 = 0;
            if WTSQuerySessionInformationW(None, session_id, WTSUserName, &mut buffer, &mut bytes)
                .is_ok()
            {
                user_name = from_wide_ptr(buffer.0);
                WTSFreeMemory(buffer.0 as *mut c_void);
            }
        }
    }
    if user_name.is_empty() {
        return None;
    }

    unsafe {
        let subkey = to_wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList");
        let mut root = HKEY::default();
        if RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            pcwstr(&subkey),
            Some(0),
            KEY_READ | KEY_ENUMERATE_SUB_KEYS,
            &mut root,
        )
        .is_err()
        {
            return None;
        }
        let mut result: Option<String> = None;
        let mut index: u32 = 0;
        loop {
            let mut name_buf = [0u16; 256];
            let mut name_len = name_buf.len() as u32;
            let res = RegEnumKeyExW(
                root,
                index,
                Some(PWSTR(name_buf.as_mut_ptr())),
                &mut name_len,
                None,
                None,
                None,
                None,
            );
            if res.is_err() {
                break;
            }
            index += 1;
            let child_name = crate::winutil::from_wide(&name_buf);
            let child = to_wide(&format!(
                r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList\{}",
                child_name
            ));
            let mut key = HKEY::default();
            if RegOpenKeyExW(HKEY_LOCAL_MACHINE, pcwstr(&child), Some(0), KEY_READ, &mut key)
                .is_err()
            {
                continue;
            }
            let profile_path = crate::winutil::reg_query_string(key, "ProfileImagePath");
            let _ = RegCloseKey(key);
            if let Some(profile_path) = profile_path {
                if profile_path.is_empty() {
                    continue;
                }
                let trimmed = profile_path.trim_end_matches('\\');
                let leaf = Path::new(trimmed)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                if crate::winutil::eq_ignore_case(&leaf, &user_name)
                    && Path::new(trimmed).exists()
                {
                    result = Some(trimmed.to_string());
                    break;
                }
            }
        }
        let _ = RegCloseKey(root);
        result
    }
}
