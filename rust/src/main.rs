#![windows_subsystem = "windows"]

mod config;
mod daemon;
mod dialog;
mod gui;
mod installer;
mod isp;
mod logger;
mod net;
mod paths;
mod registration;
mod shell;
mod shortcut;
mod state;
mod text;
mod tray;
mod winutil;
mod wlan;

use std::thread;
use std::time::Duration;

use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Threading::GetCurrentProcessId;

use crate::config::Config;

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }

    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.first().map(|s| s.to_lowercase()).unwrap_or_default();

    let code = match mode.as_str() {
        m if m == paths::ARG_BOOT => daemon::run(),
        m if m == paths::ARG_INSTALL_ELEVATED => run_install_elevated(),
        m if m == paths::ARG_UNINSTALL_ELEVATED => run_uninstall_elevated(&args),
        m if m == paths::ARG_REPAIR_ELEVATED => run_repair_elevated(),
        m if m == paths::ARG_UPDATE_ELEVATED => run_update_elevated(),
        m if m == paths::ARG_UNINSTALL => run_uninstall_interactive(),
        m if m == paths::ARG_UNINSTALL_QUIET => run_uninstall_quiet(),
        m if m == paths::ARG_INSTALLED => {
            if args.len() > 1 {
                installer::signal_ready(&args[1]);
            }
            run_interactive_entry_guarded()
        }
        _ => run_interactive_entry_guarded(),
    };
    std::process::exit(code);
}

/// 以 panic 边界包裹交互入口，异常信息通过消息框呈现。
fn run_interactive_entry_guarded() -> i32 {
    match std::panic::catch_unwind(run_interactive_entry) {
        Ok(code) => code,
        Err(payload) => {
            let msg = if let Some(s) = payload.downcast_ref::<&str>() {
                (*s).to_string()
            } else if let Some(s) = payload.downcast_ref::<String>() {
                s.clone()
            } else {
                "未知错误".to_string()
            };
            dialog::error(&format!("程序运行异常：{}", msg));
            1
        }
    }
}

/// 交互入口：区分安装目录副本、已安装机器与首次运行三种状态。
fn run_interactive_entry() -> i32 {
    let installed_copy = installer::is_installed_copy();
    let installed = installer::is_installed() || installer::has_legacy_install();

    if !installed_copy {
        if installed {
            return handle_reinstall_or_launch();
        }
        return first_run_install();
    }

    gui::run_installed_gui()
}

/// 已安装机器上运行非安装目录副本时的处理：版本较新时提示更新，否则启动已安装版本。
///
/// 旧安装目录（v1.1 及以前）同样视为已安装，更新时由提权进程迁移数据并清理。
fn handle_reinstall_or_launch() -> i32 {
    let installed_dir = if installer::is_installed() {
        paths::install_dir()
    } else {
        paths::legacy_install_dir()
    };
    let installed_exe = installed_dir.join(paths::EXE_NAME);

    let installed_version = installer::read_installed_version();
    if !installer::is_newer_version(paths::APP_VERSION, installed_version.as_deref()) {
        shell::start_detached(&installed_exe.to_string_lossy(), "", false);
        return 0;
    }

    let content = format!(
        "检测到已安装版本 {}，当前程序版本为 {}。\n\n是否立即更新？\n更新不会影响账号配置、运行状态与日志。",
        installed_version.as_deref().unwrap_or("未知"),
        paths::APP_VERSION
    );
    if !dialog::confirm(&content) {
        shell::start_detached(&installed_exe.to_string_lossy(), "", false);
        return 0;
    }

    let (exit_code, started) = shell::run_elevated_self(paths::ARG_UPDATE_ELEVATED, 120000);
    if !started {
        dialog::error("无法启动更新程序（可能取消了管理员授权），更新未执行。");
        return 1;
    }
    if exit_code != 0 {
        return 1;
    }

    // 更新过程结束了旧后台服务，账号已配置时重新启动它
    let updated = Config::load(&paths::config_path());
    if let Some(c) = updated {
        if !c.account.is_empty() && !shell::wake_daemon() && !shell::start_daemon() {
            dialog::error("后台服务启动失败，请在新版本主界面重新开启自动登录。");
        }
    }

    if !installer::launch_installed_with_handshake() {
        dialog::error("更新已完成，但启动新版本失败。\n请从桌面或开始菜单启动程序。");
        return 1;
    }
    0
}

/// 首次安装流程：确认、提权安装、拉起安装版界面；界面拉不起来时回滚安装。
fn first_run_install() -> i32 {
    let content = format!(
        "本程序在后台自动检查校园网登录健康状态，掉线时自动重新登录。\n\n是否安装到 {}？",
        paths::install_dir().to_string_lossy()
    );
    if !dialog::confirm(&content) {
        return 0;
    }

    let (exit_code, started) = shell::run_elevated_self(paths::ARG_INSTALL_ELEVATED, 120000);
    if !started {
        dialog::error("无法获取管理员权限，安装已取消。");
        return 1;
    }
    if exit_code != 0 || !installer::is_installed() {
        if exit_code == 0 {
            dialog::error("安装失败：未检测到安装结果。");
        }
        return 1;
    }

    if !installer::launch_installed_with_handshake() {
        let pid = unsafe { GetCurrentProcessId() };
        let args = format!("{} {}", paths::ARG_UNINSTALL_ELEVATED, pid);
        let _ = shell::run_elevated_self(&args, 60000);
        installer::wait_directory_removed(&paths::install_dir(), paths::DIRECTORY_REMOVE_WAIT_MS);
        dialog::error("安装未完成：无法启动程序，已回滚。\n请检查杀毒软件拦截记录后重试。");
        return 1;
    }

    0
}

/// 提权安装子流程；失败时弹窗说明原因并返回非零退出码。
fn run_install_elevated() -> i32 {
    match installer::install() {
        Err(error) => {
            dialog::error(&format!(
                "安装失败：{}\n\n可能被 Windows 安全中心或杀毒软件拦截，请检查后重试。",
                error
            ));
            1
        }
        Ok(()) => 0,
    }
}

/// 卸载入口（开始菜单卸载快捷方式与手动调用）：确认后执行卸载。
fn run_uninstall_interactive() -> i32 {
    let content = format!(
        "确定要卸载本程序吗？\n将删除 {} 和所有配置文件。",
        paths::install_dir().to_string_lossy()
    );
    if !dialog::confirm(&content) {
        return 0;
    }
    execute_uninstall()
}

/// 静默卸载入口（系统“应用和功能”），不显示确认与结果提示。
fn run_uninstall_quiet() -> i32 {
    let pid = unsafe { GetCurrentProcessId() };
    let (exit_code, started) = installer::run_elevated_uninstall(pid);
    if !started || exit_code != 0 {
        return 1;
    }
    0
}

/// 启动提权卸载并以消息框回报结果；调用方位于安装目录内时由延迟删除进程清理目录。
fn execute_uninstall() -> i32 {
    let running_inside = paths::is_under(&paths::self_exe(), &paths::install_dir());
    let pid = unsafe { GetCurrentProcessId() };
    let (exit_code, started) = installer::run_elevated_uninstall(pid);
    if !started {
        dialog::error("无法启动卸载程序（可能取消了管理员授权），卸载未执行。");
        return 1;
    }
    if exit_code != 0 {
        return 1;
    }

    if running_inside {
        dialog::info("已卸载，程序目录将在本窗口关闭后自动清理。");
        thread::sleep(Duration::from_millis(800));
        return 0;
    }

    let removed = installer::wait_directory_removed(
        &paths::install_dir(),
        paths::DIRECTORY_REMOVE_WAIT_MS,
    );
    let residue = installer::collect_uninstall_residue();
    if removed && residue.is_empty() {
        dialog::info("已卸载，程序目录、快捷方式与注册表信息已全部清除。");
    } else {
        dialog::info(&format!("卸载已执行，但仍有残留，请手动处理：{}", residue));
    }
    0
}

/// 提权卸载子流程；`args[1]` 为受保护进程 PID，失败时弹窗说明原因与残留。
fn run_uninstall_elevated(args: &[String]) -> i32 {
    let protected_pid = args
        .get(1)
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(0);

    match installer::uninstall(protected_pid) {
        Err(error) => {
            dialog::error(&format!("卸载失败：{}", error));
            1
        }
        Ok(()) => 0,
    }
}

/// 提权更新子流程；失败时弹窗说明原因。
fn run_update_elevated() -> i32 {
    match installer::update() {
        Err(error) => {
            dialog::error(&format!("更新失败：{}", error));
            1
        }
        Ok(()) => 0,
    }
}

/// 提权修复开机自启子流程；结果由调用方根据退出码弹窗提示。
fn run_repair_elevated() -> i32 {
    match installer::repair() {
        Ok(()) => 0,
        Err(_) => 1,
    }
}
