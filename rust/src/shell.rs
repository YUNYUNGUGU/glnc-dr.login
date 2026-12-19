use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ACCESS_DENIED, HWND, WAIT_OBJECT_0,
};
use windows::Win32::Globalization::{MultiByteToWideChar, CP_ACP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, GetExitCodeProcess, OpenEventW, OpenMutexW, OpenProcess,
    QueryFullProcessImageNameW, SetEvent, TerminateProcess, WaitForSingleObject, EVENT_MODIFY_STATE,
    PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
    SYNCHRONIZATION_ACCESS_RIGHTS,
};
use windows::Win32::UI::Shell::{
    ShellExecuteExW, ShellExecuteW, SHELLEXECUTEINFOW, SEE_MASK_NOCLOSEPROCESS,
};
use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOWNORMAL};

use crate::paths;
use crate::winutil::{from_wide, pcwstr, to_wide};

const CREATE_NO_WINDOW: u32 = 0x08000000;

/// ANSI (CP_ACP) 字节转字符串，对应 .NET `Encoding.Default` 的解码行为。
fn decode_ansi(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    unsafe {
        let len = MultiByteToWideChar(CP_ACP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0), bytes, None);
        if len <= 0 {
            return String::from_utf8_lossy(bytes).to_string();
        }
        let mut buf = vec![0u16; len as usize];
        let written =
            MultiByteToWideChar(CP_ACP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0), bytes, Some(&mut buf));
        if written <= 0 {
            return String::from_utf8_lossy(bytes).to_string();
        }
        String::from_utf16_lossy(&buf[..written as usize])
    }
}

/// 运行外部程序并等待结束，返回 (是否正常完成, 合并的 stdout+stderr, 退出码)。
///
/// 标准输出与标准错误由独立线程并发读取，避免子进程写满管道导致死锁；
/// 超时后强制结束子进程并返回 `(false, 输出, -1)`。
pub fn run(file_name: &str, arguments: &str, timeout_ms: u64) -> (bool, String, i32) {
    let mut cmd = Command::new(file_name);
    if !arguments.is_empty() {
        cmd.raw_arg(arguments);
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW);

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(_) => return (false, String::new(), -1),
    };

    let mut stdout_pipe = match child.stdout.take() {
        Some(p) => p,
        None => return (false, String::new(), -1),
    };
    let mut stderr_pipe = match child.stderr.take() {
        Some(p) => p,
        None => return (false, String::new(), -1),
    };

    let out_thread = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout_pipe.read_to_end(&mut buf);
        buf
    });
    let err_thread = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stderr_pipe.read_to_end(&mut buf);
        buf
    });

    let start = Instant::now();
    let mut timed_out = false;
    let mut exit_code: i32 = -1;
    let mut completed = false;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                exit_code = status.code().unwrap_or(-1);
                completed = true;
                break;
            }
            Ok(None) => {
                if start.elapsed() >= Duration::from_millis(timeout_ms) {
                    timed_out = true;
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
                thread::sleep(Duration::from_millis(20));
            }
            Err(_) => break,
        }
    }

    let stdout_bytes = out_thread.join().unwrap_or_default();
    let stderr_bytes = err_thread.join().unwrap_or_default();
    let mut all = stdout_bytes;
    all.extend_from_slice(&stderr_bytes);
    let output = decode_ansi(&all);

    if timed_out || !completed {
        return (false, output, -1);
    }
    (true, output, exit_code)
}

/// 计算文件 SHA256，返回大写十六进制字符串；失败返回空串。
pub fn sha256_file(path: &Path) -> String {
    let mut file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(_) => return String::new(),
    };
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        match file.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => hasher.update(&buf[..n]),
            Err(_) => return String::new(),
        }
    }
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{:02X}", b));
    }
    out
}

/// 判断命名互斥量是否已被其他进程创建。
///
/// 打不开且返回 `ERROR_ACCESS_DENIED` 时同样视为存在（对象已存在但无访问权限）。
pub fn mutex_exists(name: &str) -> bool {
    let name_w = to_wide(name);
    unsafe {
        match OpenMutexW(SYNCHRONIZATION_ACCESS_RIGHTS(0x00100000), false, pcwstr(&name_w)) {
            Ok(handle) => {
                let _ = CloseHandle(handle);
                true
            }
            Err(_) => GetLastError() == ERROR_ACCESS_DENIED,
        }
    }
}

/// 结束镜像路径位于 `directory` 下的所有同类进程，返回结束的进程数。
///
/// 仅匹配与当前程序同名的进程；`protected_process_id` 用于卸载流程中保护
/// 发起卸载的进程自身。等待句柄必须包含 `PROCESS_SYNCHRONIZE`，否则
/// `WaitForSingleObject` 会立即失败而不等待进程实际退出，随后的覆盖写入将因
/// 映像文件仍被占用而失败。最坏复杂度 O(进程数 × PROCESS_KILL_WAIT_MS)。
pub fn kill_processes_in_dir(directory: &Path, protected_process_id: u32) -> u32 {
    let current_id = unsafe { GetCurrentProcessId() };
    let mut killed = 0u32;
    let target_stem = paths::EXE_NAME.trim_end_matches(".exe");

    unsafe {
        let snapshot = match CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
            Ok(h) => h,
            Err(_) => return 0,
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snapshot, &mut entry).is_ok() {
            loop {
                let exe_name = from_wide(&entry.szExeFile);
                let stem = exe_name
                    .strip_suffix(".exe")
                    .or_else(|| exe_name.strip_suffix(".EXE"))
                    .unwrap_or(&exe_name);
                if stem.eq_ignore_ascii_case(target_stem) {
                    let pid = entry.th32ProcessID;
                    if pid != current_id && pid != protected_process_id && pid != 0 {
                        if let Ok(process) = OpenProcess(
                            PROCESS_QUERY_LIMITED_INFORMATION
                                | PROCESS_TERMINATE
                                | PROCESS_SYNCHRONIZE,
                            false,
                            pid,
                        ) {
                            let mut buf = [0u16; 1024];
                            let mut len = buf.len() as u32;
                            let got = QueryFullProcessImageNameW(
                                process,
                                PROCESS_NAME_WIN32,
                                windows::core::PWSTR(buf.as_mut_ptr()),
                                &mut len,
                            );
                            if got.is_ok() {
                                let path = String::from_utf16_lossy(&buf[..len as usize]);
                                if paths::is_under(Path::new(&path), directory)
                                    && TerminateProcess(process, 1).is_ok()
                                {
                                    let _ = WaitForSingleObject(process, paths::PROCESS_KILL_WAIT_MS);
                                    killed += 1;
                                }
                            }
                            let _ = CloseHandle(process);
                        }
                    }
                }
                if Process32NextW(snapshot, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snapshot);
    }
    killed
}

/// 以管理员权限重新运行自身并等待结束，返回 (退出码, 是否已启动)。
///
/// 退出码 `-2` 表示等待超时；`-1` 表示无法获取子进程句柄。
pub fn run_elevated_self(arguments: &str, timeout_ms: u32) -> (i32, bool) {
    unsafe {
        let verb = to_wide("runas");
        let file = to_wide(&paths::self_exe().to_string_lossy());
        let params = to_wide(arguments);
        let dir = to_wide(&std::env::temp_dir().to_string_lossy());

        let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_NOCLOSEPROCESS;
        info.hwnd = HWND::default();
        info.lpVerb = pcwstr(&verb);
        info.lpFile = pcwstr(&file);
        info.lpParameters = pcwstr(&params);
        info.lpDirectory = pcwstr(&dir);
        info.nShow = SW_SHOWNORMAL.0 as i32;

        if ShellExecuteExW(&mut info).is_err() || info.hProcess.is_invalid() {
            return (-1, false);
        }
        let wait = WaitForSingleObject(info.hProcess, timeout_ms);
        let code = if wait == WAIT_OBJECT_0 {
            let mut exit_code: u32 = 0;
            if GetExitCodeProcess(info.hProcess, &mut exit_code).is_ok() {
                exit_code as i32
            } else {
                -1
            }
        } else {
            -2
        };
        let _ = CloseHandle(info.hProcess);
        (code, true)
    }
}

/// 启动安装目录内的后台服务进程，无窗口且不继承标准流。
pub fn start_daemon() -> bool {
    Command::new(paths::installed_exe())
        .arg(paths::ARG_BOOT)
        .current_dir(paths::install_dir())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .is_ok()
}

/// 通过 Shell 打开文件或程序；`hidden` 为真时以隐藏窗口启动。
pub fn start_detached(file_name: &str, arguments: &str, hidden: bool) -> bool {
    unsafe {
        let op = to_wide("open");
        let file_w = to_wide(file_name);
        let params_w = to_wide(arguments);
        let dir_w = to_wide(&std::env::temp_dir().to_string_lossy());
        let show = if hidden { SW_HIDE } else { SW_SHOWNORMAL };
        let result = if arguments.is_empty() {
            ShellExecuteW(
                None,
                pcwstr(&op),
                pcwstr(&file_w),
                PCWSTR::null(),
                pcwstr(&dir_w),
                show,
            )
        } else {
            ShellExecuteW(
                None,
                pcwstr(&op),
                pcwstr(&file_w),
                pcwstr(&params_w),
                pcwstr(&dir_w),
                show,
            )
        };
        (result.0 as isize) > 32
    }
}

/// 唤醒后台服务的等待循环；事件不存在时返回 `false`。
pub fn wake_daemon() -> bool {
    let name = to_wide(paths::EVENT_WAKE_DAEMON);
    unsafe {
        match OpenEventW(EVENT_MODIFY_STATE, false, pcwstr(&name)) {
            Ok(handle) => {
                let ok = SetEvent(handle).is_ok();
                let _ = CloseHandle(handle);
                ok
            }
            Err(_) => false,
        }
    }
}

/// 授予本机普通用户组对目录的修改权限，使非提权进程可写配置、状态与日志。
pub fn grant_users_modify(directory: &Path) {
    let args = format!(
        "\"{}\" /grant *S-1-5-32-545:(OI)(CI)M",
        directory.to_string_lossy()
    );
    let _ = run("icacls.exe", &args, 10000);
}
