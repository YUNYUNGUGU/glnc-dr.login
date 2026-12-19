use std::fs;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, HWND, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{
    CreateEventW, GetCurrentProcessId, OpenEventW, SetEvent, WaitForSingleObject, EVENT_MODIFY_STATE,
};
use windows::Win32::UI::Shell::{ShellExecuteExW, SHELLEXECUTEINFOW, SEE_MASK_NOCLOSEPROCESS};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::logger;
use crate::paths;
use crate::registration;
use crate::shell;
use crate::shortcut;
use crate::text;
use crate::winutil::{now_string, pcwstr, to_wide};

/// 安装目录内存在有效的标记与程序文件。
pub fn is_installed() -> bool {
    paths::marker_path().exists() && paths::installed_exe().exists()
}

/// 旧安装目录（`C:\GuishiCampusNet`）存在有效的标记与程序文件。
pub fn has_legacy_install() -> bool {
    paths::legacy_marker_path().exists() && paths::legacy_installed_exe().exists()
}

/// 当前进程是安装目录内的副本。
pub fn is_installed_copy() -> bool {
    paths::same_path(&paths::self_exe(), &paths::installed_exe()) && is_installed()
}

/// 以 UTF-8 BOM 写入文本文件。
fn write_bom(path: &Path, content: &str) -> std::io::Result<()> {
    let mut bytes = Vec::with_capacity(content.len() + 3);
    bytes.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    bytes.extend_from_slice(content.as_bytes());
    fs::write(path, bytes)
}

/// 执行安装；失败时清理本次产生的文件、快捷方式与注册表项后返回原因。
pub fn install() -> Result<(), String> {
    let result = install_inner();
    if result.is_err() {
        rollback();
    }
    result
}

fn install_inner() -> Result<(), String> {
    let install_dir = paths::install_dir();
    if !install_dir.exists() {
        fs::create_dir_all(&install_dir).map_err(|e| e.to_string())?;
    }

    let source = paths::self_exe();
    let destination = paths::installed_exe();
    if !paths::same_path(&source, &destination) {
        copy_file_with_retry(&source, &destination)?;
        verify_copy(&source, &destination)?;
    } else if !destination.exists() {
        return Err("安装目录内的程序文件缺失".to_string());
    }

    let hash = shell::sha256_file(&destination);
    let size = fs::metadata(&destination).map(|m| m.len()).unwrap_or(0);
    let marker = build_marker(&source, size, &hash);
    write_bom(&paths::marker_path(), &marker).map_err(|e| e.to_string())?;

    if !paths::log_path().exists() {
        write_bom(&paths::log_path(), &format!("{}\r\n", logger::FILE_HEADER))
            .map_err(|e| e.to_string())?;
    }
    write_bom(&paths::note_path(), text::UNINSTALL_NOTE).map_err(|e| e.to_string())?;

    shell::grant_users_modify(&install_dir);

    let startup_dir = paths::startup_dir();
    let _ = fs::create_dir_all(&startup_dir);

    create_startup_shortcut()?;
    create_shell_shortcuts()?;
    registration::write()?;

    // 若本机留有旧目录安装，迁移配置并清理旧安装
    migrate_legacy_data();
    cleanup_legacy_install();
    Ok(())
}

/// 复制程序文件并在目标被短暂占用时重试；总时长受 `UPDATE_COPY_TIMEOUT_MS` 限制。
///
/// 用于旧进程刚被结束或杀毒软件正在扫描目标文件时，映像文件句柄尚未完全释放的窗口期。
fn copy_file_with_retry(source: &Path, destination: &Path) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_millis(paths::UPDATE_COPY_TIMEOUT_MS);
    loop {
        match fs::copy(source, destination) {
            Ok(_) => return Ok(()),
            Err(e) => {
                if Instant::now() >= deadline {
                    return Err(format!("复制新程序文件失败：{}", e));
                }
                thread::sleep(Duration::from_millis(paths::UPDATE_COPY_RETRY_MS));
            }
        }
    }
}

/// 校验复制结果：文件存在、大小一致、SHA256 一致；超时返回失败原因。
fn verify_copy(source: &Path, destination: &Path) -> Result<(), String> {
    let source_hash = shell::sha256_file(source);
    let source_length = fs::metadata(source).map(|m| m.len()).unwrap_or(0);
    let deadline = Instant::now() + Duration::from_millis(paths::COPY_VERIFY_TIMEOUT_MS);

    while Instant::now() < deadline {
        if let Ok(meta) = fs::metadata(destination) {
            if meta.len() == source_length {
                let destination_hash = shell::sha256_file(destination);
                if destination_hash.eq_ignore_ascii_case(&source_hash) {
                    return Ok(());
                }
            }
        }
        thread::sleep(Duration::from_millis(paths::COPY_VERIFY_INTERVAL_MS));
    }

    Err("程序文件校验失败，可能被 Windows 安全中心或第三方杀毒软件拦截".to_string())
}

/// 生成安装标记文本（版本、安装时间、来源路径、大小与 SHA256）。
fn build_marker(source: &Path, size: u64, hash: &str) -> String {
    format!(
        "app={}\r\nversion={}\r\ninstalled_at={}\r\nsource={}\r\nexe_size={}\r\nexe_sha256={}\r\n",
        paths::DISPLAY_NAME,
        paths::APP_VERSION,
        now_string(),
        source.to_string_lossy(),
        size,
        hash
    )
}

/// 从安装标记中解析已安装版本号（依次检查新安装目录与旧安装目录）。
pub fn read_installed_version() -> Option<String> {
    read_marker_version(&paths::marker_path())
        .or_else(|| read_marker_version(&paths::legacy_marker_path()))
}

fn read_marker_version(marker: &Path) -> Option<String> {
    let content = match fs::read_to_string(marker) {
        Ok(c) => c,
        Err(_) => return None,
    };
    let content = content.strip_prefix('\u{feff}').unwrap_or(&content);
    for line in content.lines() {
        let line = line.trim_end_matches('\r');
        if let Some(rest) = line.strip_prefix("version=") {
            let value = rest.trim();
            return if value.is_empty() {
                None
            } else {
                Some(value.to_string())
            };
        }
    }
    None
}

/// 解析点分版本号为 4 段整数，段数须为 2 至 4 且均为纯数字。
fn parse_version(text: &str) -> Option<(i32, i32, i32, i32)> {
    let parts: Vec<&str> = text.split('.').collect();
    if parts.len() < 2 || parts.len() > 4 {
        return None;
    }
    let mut nums = [0i32; 4];
    for (i, part) in parts.iter().enumerate() {
        if part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        nums[i] = part.parse::<i32>().ok()?;
    }
    Some((nums[0], nums[1], nums[2], nums[3]))
}

/// 判断候选版本是否严格大于当前版本；任一方无法解析时返回 `false`。
pub fn is_newer_version(candidate: &str, current: Option<&str>) -> bool {
    let current = match current {
        Some(c) => c,
        None => return false,
    };
    let a = match parse_version(candidate) {
        Some(v) => v,
        None => return false,
    };
    let b = match parse_version(current) {
        Some(v) => v,
        None => return false,
    };
    a > b
}

/// 将旧安装目录中的配置、状态与日志复制到新目录；目标已存在时不覆盖。
fn migrate_legacy_data() {
    let legacy_dir = paths::legacy_install_dir();
    let new_dir = paths::install_dir();
    if !legacy_dir.exists() || paths::same_path(&legacy_dir, &new_dir) {
        return;
    }
    let pairs = [
        (paths::legacy_config_path(), paths::config_path()),
        (paths::legacy_state_path(), paths::state_path()),
        (paths::legacy_log_path(), paths::log_path()),
    ];
    for (old, new) in pairs {
        if old.exists() && !new.exists() {
            let _ = fs::copy(&old, &new);
        }
    }
}

/// 清理旧安装目录及其旧名称快捷方式；目录无法立即删除时交由独立进程延迟处理。
fn cleanup_legacy_install() {
    let legacy_dir = paths::legacy_install_dir();
    if paths::same_path(&legacy_dir, &paths::install_dir()) {
        return;
    }
    delete_shortcut_with_retry(&paths::legacy_start_menu_shortcut_path());
    delete_shortcut_with_retry(&paths::legacy_uninstall_shortcut_path());
    delete_shortcut_with_retry(&paths::legacy_desktop_shortcut_path());
    try_delete_empty_directory(&paths::legacy_start_menu_dir());

    if legacy_dir.exists() {
        shell::kill_processes_in_dir(&legacy_dir, 0);
        if !delete_directory_with_retry(&legacy_dir) {
            schedule_directory_removal(&legacy_dir);
        }
    }
}

/// 就地更新/迁移到新安装目录。
///
/// 结束旧进程后复制并校验程序文件，重写安装标记、快捷方式与注册表卸载项，
/// 迁移旧目录用户数据并清理旧安装目录。任一步失败返回原因，已写入的部分不自动回滚。
pub fn update() -> Result<(), String> {
    let has_current = is_installed();
    let has_legacy = has_legacy_install();
    if !has_current && !has_legacy {
        return Err("本机未安装，无法更新".to_string());
    }

    let source = paths::self_exe();
    let destination = paths::installed_exe();
    if paths::same_path(&source, &destination) {
        return Err("更新源与目标为同一文件".to_string());
    }

    shell::kill_processes_in_dir(&paths::install_dir(), 0);
    if has_legacy {
        shell::kill_processes_in_dir(&paths::legacy_install_dir(), 0);
    }

    if let Some(dir) = destination.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("创建安装目录失败：{}", e))?;
    }

    copy_file_with_retry(&source, &destination)?;
    verify_copy(&source, &destination)?;

    let size = fs::metadata(&destination).map(|m| m.len()).unwrap_or(0);
    let hash = shell::sha256_file(&destination);
    write_bom(&paths::marker_path(), &build_marker(&source, size, &hash))
        .map_err(|e| format!("更新失败：{}", e))?;

    shell::grant_users_modify(&paths::install_dir());
    let _ = write_bom(&paths::note_path(), text::UNINSTALL_NOTE);

    create_startup_shortcut()?;
    create_shell_shortcuts()?;
    registration::write()?;

    migrate_legacy_data();
    cleanup_legacy_install();
    Ok(())
}

/// 创建开始菜单主程序、卸载程序与公共桌面快捷方式，并逐个回读校验。
fn create_shell_shortcuts() -> Result<(), String> {
    let exe = paths::installed_exe().to_string_lossy().to_string();

    let start_menu_dir = paths::start_menu_dir();
    let desktop_dir = paths::desktop_dir();
    if !ensure_directory(&start_menu_dir) || !ensure_directory(&desktop_dir) {
        return Err("无法创建开始菜单或桌面目录".to_string());
    }

    let install_dir = paths::install_dir().to_string_lossy().to_string();

    if !shortcut::create(
        &paths::start_menu_shortcut_path(),
        &exe,
        "",
        &install_dir,
        &exe,
        text::MENU_SHORTCUT_DESCRIPTION,
    ) {
        return Err("创建开始菜单快捷方式失败".to_string());
    }
    if !shortcut::create(
        &paths::uninstall_shortcut_path(),
        &exe,
        paths::ARG_UNINSTALL,
        &install_dir,
        &exe,
        text::UNINSTALL_SHORTCUT_DESCRIPTION,
    ) {
        return Err("创建卸载程序快捷方式失败".to_string());
    }
    if !shortcut::create(
        &paths::desktop_shortcut_path(),
        &exe,
        "",
        &install_dir,
        &exe,
        text::MENU_SHORTCUT_DESCRIPTION,
    ) {
        return Err("创建桌面快捷方式失败".to_string());
    }

    shell_shortcuts_valid()?;
    Ok(())
}

/// 校验开始菜单、卸载程序与桌面快捷方式均指向安装目录内的程序。
pub fn shell_shortcuts_valid() -> Result<(), String> {
    let installed = paths::installed_exe();

    let (target, _args) = match shortcut::read(&paths::start_menu_shortcut_path()) {
        Some(v) => v,
        None => return Err("开始菜单快捷方式无效".to_string()),
    };
    if !paths::same_path(Path::new(&target), &installed) {
        return Err("开始菜单快捷方式无效".to_string());
    }

    let (target, arguments) = match shortcut::read(&paths::uninstall_shortcut_path()) {
        Some(v) => v,
        None => return Err("卸载程序快捷方式无效".to_string()),
    };
    if !paths::same_path(Path::new(&target), &installed)
        || !arguments.trim().eq_ignore_ascii_case(paths::ARG_UNINSTALL)
    {
        return Err("卸载程序快捷方式无效".to_string());
    }

    let (target, _args) = match shortcut::read(&paths::desktop_shortcut_path()) {
        Some(v) => v,
        None => return Err("桌面快捷方式无效".to_string()),
    };
    if !paths::same_path(Path::new(&target), &installed) {
        return Err("桌面快捷方式无效".to_string());
    }
    Ok(())
}

/// 删除全部快捷方式（含旧名称）并清理已为空的程序组目录。
fn remove_shell_shortcuts() {
    let _ = delete_shortcut_with_retry(&paths::start_menu_shortcut_path());
    let _ = delete_shortcut_with_retry(&paths::uninstall_shortcut_path());
    let _ = delete_shortcut_with_retry(&paths::desktop_shortcut_path());
    try_delete_empty_directory(&paths::start_menu_dir());

    let _ = delete_shortcut_with_retry(&paths::legacy_start_menu_shortcut_path());
    let _ = delete_shortcut_with_retry(&paths::legacy_uninstall_shortcut_path());
    let _ = delete_shortcut_with_retry(&paths::legacy_desktop_shortcut_path());
    try_delete_empty_directory(&paths::legacy_start_menu_dir());
}

/// 删除快捷方式并在被占用时重试 5 次，间隔 300ms。
fn delete_shortcut_with_retry(path: &Path) -> bool {
    for _ in 0..5 {
        if shortcut::delete(path) {
            return true;
        }
        thread::sleep(Duration::from_millis(300));
    }
    !path.exists()
}

/// 确保目录存在。
fn ensure_directory(directory: &Path) -> bool {
    if !directory.exists() {
        let _ = fs::create_dir_all(directory);
    }
    directory.exists()
}

/// 目录为空时删除之。
fn try_delete_empty_directory(directory: &Path) {
    if !directory.exists() {
        return;
    }
    if let Ok(mut entries) = fs::read_dir(directory) {
        if entries.next().is_none() {
            let _ = fs::remove_dir(directory);
        }
    }
}

/// 安装失败时清理本次产生的文件、快捷方式与注册表项（尽力而为，忽略错误）。
fn rollback() {
    remove_shell_shortcuts();
    let _ = registration::remove();
    let _ = delete_shortcut_with_retry(&paths::shortcut_path());
    let install_dir = paths::install_dir();
    if install_dir.exists() {
        shell::kill_processes_in_dir(&install_dir, 0);
        let _ = delete_directory_with_retry(&install_dir);
    }
}

/// 执行卸载；`protected_process_id` 为发起卸载的进程，避免误杀正在展示结果的界面。
///
/// 本进程位于安装目录内时，先删除其余文件，再由延迟删除进程在界面退出后移除目录。
pub fn uninstall(protected_process_id: u32) -> Result<(), String> {
    let _ = std::env::set_current_dir(std::env::temp_dir());

    let install_dir = paths::install_dir();
    shell::kill_processes_in_dir(&install_dir, protected_process_id);
    let _ = delete_shortcut_with_retry(&paths::shortcut_path());
    remove_shell_shortcuts();

    if !install_dir.exists() {
        remove_legacy_install_dir(protected_process_id);
        return finish_uninstall();
    }

    let running_inside = paths::is_under(&paths::self_exe(), &install_dir);
    if !running_inside {
        if !delete_directory_with_retry(&install_dir) {
            return Err("安装目录删除失败，可能仍有程序在运行".to_string());
        }
        remove_legacy_install_dir(protected_process_id);
        return finish_uninstall();
    }

    let self_exe = paths::self_exe();
    if let Ok(entries) = fs::read_dir(&install_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let _ = fs::remove_dir_all(&path);
            } else {
                if paths::same_path(&path, &self_exe) {
                    continue;
                }
                let _ = fs::remove_file(&path);
            }
        }
    }
    schedule_directory_removal(&install_dir);
    remove_legacy_install_dir(protected_process_id);
    finish_uninstall()
}

/// 卸载时一并清理旧安装目录（`C:\GuishiCampusNet`）。
fn remove_legacy_install_dir(protected_process_id: u32) {
    let legacy_dir = paths::legacy_install_dir();
    if !legacy_dir.exists() || paths::same_path(&legacy_dir, &paths::install_dir()) {
        return;
    }
    shell::kill_processes_in_dir(&legacy_dir, protected_process_id);
    if paths::is_under(&paths::self_exe(), &legacy_dir) {
        schedule_directory_removal(&legacy_dir);
    } else if !delete_directory_with_retry(&legacy_dir) {
        schedule_directory_removal(&legacy_dir);
    }
}

/// 卸载收尾：删除注册表卸载项并汇总快捷方式残留。
fn finish_uninstall() -> Result<(), String> {
    let registry_result = registration::remove();

    let residue = collect_shortcut_residue();
    if !residue.is_empty() {
        let suffix = match &registry_result {
            Ok(()) => String::new(),
            Err(reason) => format!("（{}）", reason),
        };
        return Err(format!("卸载后仍有残留：{}{}", residue, suffix));
    }
    registry_result?;
    Ok(())
}

/// 以管理员权限执行卸载子流程，返回 (退出码, 是否已启动)。
pub fn run_elevated_uninstall(protected_process_id: u32) -> (i32, bool) {
    let args = format!("{} {}", paths::ARG_UNINSTALL_ELEVATED, protected_process_id);
    shell::run_elevated_self(&args, 60000)
}

/// 汇总快捷方式与注册表项的残留路径，无残留时返回空串。
pub fn collect_shortcut_residue() -> String {
    let mut residue: Vec<String> = Vec::new();
    let candidates = [
        paths::shortcut_path(),
        paths::start_menu_shortcut_path(),
        paths::uninstall_shortcut_path(),
        paths::desktop_shortcut_path(),
        paths::legacy_start_menu_shortcut_path(),
        paths::legacy_uninstall_shortcut_path(),
        paths::legacy_desktop_shortcut_path(),
    ];
    for path in candidates {
        if path.exists() {
            residue.push(path.to_string_lossy().to_string());
        }
    }
    if registration::exists() {
        residue.push(registration::key_full_path());
    }
    residue.join("；")
}

/// 汇总卸载后残留的目录、快捷方式与注册表项，无残留时返回空串。
pub fn collect_uninstall_residue() -> String {
    let mut residue: Vec<String> = Vec::new();
    if paths::install_dir().exists() {
        residue.push(paths::install_dir().to_string_lossy().to_string());
    }
    let legacy_dir = paths::legacy_install_dir();
    if legacy_dir.exists() && !paths::same_path(&legacy_dir, &paths::install_dir()) {
        residue.push(legacy_dir.to_string_lossy().to_string());
    }
    let shortcut_residue = collect_shortcut_residue();
    if !shortcut_residue.is_empty() {
        residue.push(shortcut_residue);
    }
    residue.join("；")
}

/// 通过独立的隐藏命令进程延迟删除目录，规避运行中程序文件无法删除的限制。
fn schedule_directory_removal(directory: &Path) {
    let dir = directory.to_string_lossy();
    let arguments = format!(
        "/c ping 127.0.0.1 -n 5 >nul & rmdir /s /q \"{0}\" & ping 127.0.0.1 -n 3 >nul & rmdir /s /q \"{0}\"",
        dir
    );
    shell::start_detached("cmd.exe", &arguments, true);
}

/// 删除目录并按 300ms 间隔重试至多 12 次，应对短暂的文件占用。
pub fn delete_directory_with_retry(directory: &Path) -> bool {
    for _ in 0..12 {
        if !directory.exists() {
            return true;
        }
        clear_readonly_attribute(directory);
        let _ = fs::remove_dir_all(directory);
        if !directory.exists() {
            return true;
        }
        thread::sleep(Duration::from_millis(300));
    }
    !directory.exists()
}

/// 递归清除目录内文件的只读属性，避免残留文件阻止删除。
fn clear_readonly_attribute(directory: &Path) {
    if let Ok(entries) = fs::read_dir(directory) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                clear_readonly_attribute(&path);
            } else if let Ok(meta) = fs::metadata(&path) {
                let mut perms = meta.permissions();
                if perms.readonly() {
                    perms.set_readonly(false);
                    let _ = fs::set_permissions(&path, perms);
                }
            }
        }
    }
}

/// 轮询等待目录被删除（由延迟删除进程完成），超时返回 `false`。
pub fn wait_directory_removed(directory: &Path, timeout_ms: u64) -> bool {
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    while Instant::now() < deadline {
        if !directory.exists() {
            return true;
        }
        thread::sleep(Duration::from_millis(300));
    }
    !directory.exists()
}

/// 创建或修复开机自启快捷方式（目标为安装目录程序，参数 `-boot`），并回读校验。
pub fn create_startup_shortcut() -> Result<(), String> {
    let destination = paths::installed_exe().to_string_lossy().to_string();
    let install_dir = paths::install_dir().to_string_lossy().to_string();
    let startup_dir = paths::startup_dir();
    let _ = fs::create_dir_all(&startup_dir);

    if !shortcut::create(
        &paths::shortcut_path(),
        &destination,
        paths::ARG_BOOT,
        &install_dir,
        &destination,
        text::SHORTCUT_DESCRIPTION,
    ) {
        return Err("创建开机自启快捷方式失败".to_string());
    }

    match shortcut::read(&paths::shortcut_path()) {
        Some((target, arguments)) => {
            if !paths::same_path(Path::new(&target), &paths::installed_exe())
                || !arguments.to_lowercase().contains(paths::ARG_BOOT)
            {
                return Err("开机自启快捷方式校验失败".to_string());
            }
            Ok(())
        }
        None => Err("开机自启快捷方式校验失败".to_string()),
    }
}

/// 删除开机自启快捷方式；不存在视为已关闭。
pub fn remove_startup_shortcut() -> bool {
    delete_shortcut_with_retry(&paths::shortcut_path())
}

/// 校验开机自启快捷方式存在、指向安装目录程序且包含 `-boot` 参数。
pub fn startup_shortcut_valid() -> Result<(), String> {
    let path = paths::shortcut_path();
    if !path.exists() {
        return Err("开机自启快捷方式不存在".to_string());
    }
    let (target, arguments) = match shortcut::read(&path) {
        Some(v) => v,
        None => return Err("开机自启快捷方式无法读取".to_string()),
    };
    if !paths::same_path(Path::new(&target), &paths::installed_exe()) {
        return Err("开机自启快捷方式指向了错误的位置".to_string());
    }
    if !arguments.to_lowercase().contains(paths::ARG_BOOT) {
        return Err("开机自启快捷方式缺少后台启动参数".to_string());
    }
    Ok(())
}

/// 修复开机自启快捷方式；程序文件缺失时退化为完整安装。
pub fn repair() -> Result<(), String> {
    if !paths::installed_exe().exists() {
        return install();
    }
    create_startup_shortcut()?;
    create_shell_shortcuts()?;
    registration::write()?;
    Ok(())
}

/// 以管理员权限启动安装目录内的程序并等待其就绪事件。
///
/// 就绪事件名包含父进程 PID，避免多实例混淆；超时视为启动失败。
pub fn launch_installed_with_handshake() -> bool {
    unsafe {
        let pid = GetCurrentProcessId();
        let event_name = format!("{}{}", paths::EVENT_READY_PREFIX, pid);
        let event_name_w = to_wide(&event_name);
        let ready = match CreateEventW(None, true, false, pcwstr(&event_name_w)) {
            Ok(h) => h,
            Err(_) => return false,
        };

        let verb = to_wide("runas");
        let file = to_wide(&paths::installed_exe().to_string_lossy());
        let params = to_wide(&format!("{} {}", paths::ARG_INSTALLED, pid));
        let dir = to_wide(&paths::install_dir().to_string_lossy());

        let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_NOCLOSEPROCESS;
        info.hwnd = HWND::default();
        info.lpVerb = pcwstr(&verb);
        info.lpFile = pcwstr(&file);
        info.lpParameters = pcwstr(&params);
        info.lpDirectory = pcwstr(&dir);
        info.nShow = SW_SHOWNORMAL.0 as i32;

        let launched = ShellExecuteExW(&mut info).is_ok() && !info.hProcess.is_invalid();
        if !launched {
            let _ = CloseHandle(ready);
            return false;
        }
        let wait = WaitForSingleObject(ready, paths::CHILD_READY_TIMEOUT_MS);
        let _ = CloseHandle(info.hProcess);
        let _ = CloseHandle(ready);
        wait == WAIT_OBJECT_0
    }
}

/// 安装版界面启动后通知父进程已就绪。
pub fn signal_ready(parent_id_text: &str) {
    if let Ok(parent_id) = parent_id_text.trim().parse::<i32>() {
        let event_name = format!("{}{}", paths::EVENT_READY_PREFIX, parent_id);
        let event_name_w = to_wide(&event_name);
        unsafe {
            if let Ok(handle) = OpenEventW(EVENT_MODIFY_STATE, false, pcwstr(&event_name_w)) {
                let _ = SetEvent(handle);
                let _ = CloseHandle(handle);
            }
        }
    }
}
