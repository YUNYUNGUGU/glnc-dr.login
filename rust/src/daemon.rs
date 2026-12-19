use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::thread;
use std::time::SystemTime;

use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, WAIT_OBJECT_0,
};
use windows::Win32::System::Threading::{
    CreateEventW, CreateMutexW, ReleaseMutex, SetEvent, WaitForMultipleObjects,
    WaitForSingleObject,
};

use crate::config::Config;
use crate::logger;
use crate::net;
use crate::paths;
use crate::shell;
use crate::state::RuntimeState;
use crate::text;
use crate::tray::{self, InfoIcon, TrayActions};
use crate::winutil::{now_string, pcwstr, to_wide};
use crate::wlan;

/// 跨线程共享的内核句柄包装；句柄本身无生命周期语义，由 `EVENTS` 静态持有。
#[derive(Clone, Copy)]
struct RawHandle(HANDLE);
unsafe impl Send for RawHandle {}
unsafe impl Sync for RawHandle {}

struct DaemonEvents {
    stop: RawHandle,
    wake: RawHandle,
    external_wake: RawHandle,
}

static EVENTS: OnceLock<DaemonEvents> = OnceLock::new();
static WORKER_ALIVE: AtomicBool = AtomicBool::new(false);
static AUTH_NOW_REQUESTED: AtomicBool = AtomicBool::new(false);

/// 探测线程是否仍在运行，供托盘菜单显示状态。
pub fn worker_alive() -> bool {
    WORKER_ALIVE.load(Ordering::SeqCst)
}

/// 打开或创建外部唤醒事件（命名事件在多进程间共享）。
fn create_external_wake() -> HANDLE {
    unsafe {
        let name = to_wide(paths::EVENT_WAKE_DAEMON);
        match CreateEventW(None, false, false, pcwstr(&name)) {
            Ok(h) => h,
            Err(_) => CreateEventW(None, true, false, PCWSTR::null()).unwrap_or_default(),
        }
    }
}

/// 后台服务入口；已有实例或未配置账号时直接退出。
///
/// 托盘消息循环返回后停止探测线程，并结束安装目录内其余进程（主界面随服务一起退出）。
pub fn run() -> i32 {
    unsafe {
        let mutex_name = to_wide(paths::MUTEX_DAEMON);
        let mutex = match CreateMutexW(None, true, pcwstr(&mutex_name)) {
            Ok(h) => h,
            Err(_) => {
                logger::warn("已有后台服务在运行，本次启动退出");
                return 0;
            }
        };
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let _ = CloseHandle(mutex);
            logger::warn("已有后台服务在运行，本次启动退出");
            return 0;
        }

        let initial = Config::load(&paths::config_path());
        let has_account = initial
            .as_ref()
            .map(|c| !c.account.is_empty())
            .unwrap_or(false);
        if !has_account {
            logger::configure(true, "problem");
            logger::warn("未找到登录账号，后台服务未启动");
            let _ = CloseHandle(mutex);
            return 0;
        }

        let stop = match CreateEventW(None, true, false, PCWSTR::null()) {
            Ok(h) => h,
            Err(_) => {
                let _ = CloseHandle(mutex);
                return 1;
            }
        };
        let wake = match CreateEventW(None, false, false, PCWSTR::null()) {
            Ok(h) => h,
            Err(_) => {
                let _ = CloseHandle(stop);
                let _ = CloseHandle(mutex);
                return 1;
            }
        };
        let external_wake = create_external_wake();
        let _ = EVENTS.set(DaemonEvents {
            stop: RawHandle(stop),
            wake: RawHandle(wake),
            external_wake: RawHandle(external_wake),
        });

        let worker = thread::spawn(|| {
            WORKER_ALIVE.store(true, Ordering::SeqCst);
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(worker_main));
            if let Err(payload) = result {
                let msg = if let Some(s) = payload.downcast_ref::<&str>() {
                    (*s).to_string()
                } else if let Some(s) = payload.downcast_ref::<String>() {
                    s.clone()
                } else {
                    "未知错误".to_string()
                };
                logger::error(&format!("后台探测线程异常停止：{}", msg));
            }
            WORKER_ALIVE.store(false, Ordering::SeqCst);
        });

        tray::run(TrayActions {
            toggle: Box::new(on_toggle),
            authenticate_now: Box::new(on_authenticate_now),
            exit: Box::new(on_exit),
        });

        set_stop();
        let _ = worker.join();

        let closed = shell::kill_processes_in_dir(&paths::install_dir(), 0);
        if closed > 0 {
            logger::warn(&format!("后台服务已退出，同时关闭 {} 个主菜单窗口", closed));
        }
        let _ = ReleaseMutex(mutex);
        let _ = CloseHandle(mutex);
    }
    0
}

fn set_stop() {
    if let Some(ev) = EVENTS.get() {
        unsafe {
            let _ = SetEvent(ev.stop.0);
        }
    }
}

fn set_wake() {
    if let Some(ev) = EVENTS.get() {
        unsafe {
            let _ = SetEvent(ev.wake.0);
        }
    }
}

/// 托盘菜单：切换自动登录开关并持久化。
fn on_toggle() {
    let path = paths::config_path();
    let mut config = match Config::load(&path) {
        Some(c) => c,
        None => return,
    };
    config.enabled = !config.enabled;
    config.save(&path);
    logger::info(if config.enabled {
        "托盘菜单：已开启自动登录"
    } else {
        "托盘菜单：已关闭自动登录"
    });
    set_wake();
}

/// 托盘菜单：立即执行一次重新认证。
fn on_authenticate_now() {
    AUTH_NOW_REQUESTED.store(true, Ordering::SeqCst);
    set_wake();
}

/// 托盘菜单：退出后台服务。
fn on_exit() {
    set_stop();
}

#[derive(Default)]
struct LoopCtx {
    reconnect_quiet: bool,
    recovery_pending: bool,
}

fn file_modified(path: &std::path::Path) -> Option<SystemTime> {
    std::fs::metadata(path).ok().and_then(|m| m.modified().ok())
}

/// 一轮内的认证尝试次数；配置低于下限时按下限执行。
pub fn attempts_for(config: &Config) -> i32 {
    if config.retry_count < paths::RETRY_COUNT_MIN {
        return paths::RETRY_COUNT_MIN;
    }
    config.retry_count
}

/// 失败通知是否应推送；静默期内仅在强制（手动触发）时推送。
pub fn should_notify(ok: bool, quiet: bool, force: bool) -> bool {
    if ok {
        return true;
    }
    force || !quiet
}

/// 恢复通知是否应推送；静默期后须经探测确认网络恢复。
pub fn should_notify_recovery(force: bool, quiet: bool, probe_ok: bool) -> bool {
    if force {
        return true;
    }
    quiet && probe_ok
}

/// 折叠换行并截断超长文本。
fn truncate(value: &str, max_length: usize) -> String {
    if value.is_empty() {
        return String::new();
    }
    let single_line = value.replace('\r', " ").replace('\n', " ");
    if single_line.chars().count() <= max_length {
        single_line
    } else {
        format!(
            "{}...",
            single_line.chars().take(max_length).collect::<String>()
        )
    }
}

/// 探测主循环：外网可达时等待下一轮；不可达时校验网关并执行认证。
///
/// 每轮重新读取配置与唤醒事件，配置修改、托盘操作与停止信号均在等待期间生效。
fn worker_main() {
    let config_path = paths::config_path();
    let state_path = paths::state_path();

    let mut config = match Config::load(&config_path) {
        Some(c) if !c.account.is_empty() => c,
        _ => {
            logger::configure(true, "problem");
            logger::warn("未找到登录账号，后台服务未启动");
            return;
        }
    };

    logger::configure_with_max(config.log_enabled, &config.log_level_text, config.log_max_lines);
    logger::info(&format!(
        "后台服务启动，探测 {} 每 {} 秒",
        config.probe_host, config.probe_interval_sec
    ));
    if wlan::mac_randomization_enabled() {
        logger::info("检测到系统已开启随机硬件地址，可能导致认证掉线");
    }

    let mut stamp = file_modified(&config_path);
    let mut state = RuntimeState::load(&state_path);
    state.daemon_started = now_string();
    state.save(&state_path);

    let mut last_probe_ok = state.last_probe_ok;
    let mut first_round = true;
    let mut ctx = LoopCtx::default();

    loop {
        let current_stamp = file_modified(&config_path);
        if current_stamp != stamp {
            if let Some(reloaded) = Config::load(&config_path) {
                config = reloaded;
                logger::configure_with_max(
                    config.log_enabled,
                    &config.log_level_text,
                    config.log_max_lines,
                );
                logger::info("配置文件已重新加载");
            }
            stamp = current_stamp;
        }

        if AUTH_NOW_REQUESTED.swap(false, Ordering::SeqCst) {
            logger::info("收到托盘菜单的手动认证请求");
            let mut fail_reason = String::new();
            let manual_ok = try_reauthenticate(&config, &mut state, &state_path, &mut fail_reason);
            report_auth_result(manual_ok, &fail_reason, &config, true, &mut ctx);
            if wait_for_next_round(interval_ms(config.probe_interval_sec)) {
                return;
            }
            continue;
        }

        if !config.enabled {
            if wait_for_next_round(paths::DAEMON_IDLE_POLL_MS as i32) {
                return;
            }
            continue;
        }

        let probe = net::ping(&config.probe_host, config.probe_timeout_ms, None);
        state.last_probe_ok = probe.ok;
        state.last_probe_time = now_string();
        state.last_probe_detail = probe.detail.clone();
        state.save(&state_path);

        if probe.ok {
            if !first_round && !last_probe_ok {
                logger::warn(&format!("网络已恢复正常（探测 {} 成功）", config.probe_host));
            } else {
                logger::info(&format!(
                    "探测 {} 成功，耗时 {} 毫秒",
                    config.probe_host, probe.rtt_ms
                ));
            }
            if should_notify_recovery(false, ctx.reconnect_quiet, true) && ctx.recovery_pending {
                ctx.recovery_pending = false;
                ctx.reconnect_quiet = false;
                logger::warn("推送认证通知：网络已恢复（登录成功且探测确认）");
                tray::notify(text::NOTIFY_AUTH_TITLE, text::NOTIFY_AUTH_OK_TEXT, InfoIcon::Info);
            }
            last_probe_ok = true;
            first_round = false;
            if wait_for_next_round(interval_ms(config.probe_interval_sec)) {
                return;
            }
            continue;
        }

        first_round = false;
        last_probe_ok = false;
        logger::warn(&format!("探测 {} 失败：{}", config.probe_host, probe.detail));

        let mut fail_reason = String::new();
        let authenticated = try_reauthenticate(&config, &mut state, &state_path, &mut fail_reason);
        report_auth_result(authenticated, &fail_reason, &config, false, &mut ctx);
        let wait_ms = if authenticated {
            interval_ms(config.probe_interval_sec)
        } else {
            interval_ms(config.retry_interval_sec)
        };
        if wait_for_next_round(wait_ms) {
            return;
        }
    }
}

fn interval_ms(seconds: i32) -> i32 {
    if seconds <= 0 {
        return 0;
    }
    seconds.saturating_mul(1000)
}

/// 校验网关可达后查找网卡并提交认证；按配置次数重试，返回最终结果。
///
/// 网关不可达或找不到网卡时直接失败并记录原因，不重试。
fn try_reauthenticate(
    config: &Config,
    state: &mut RuntimeState,
    state_path: &std::path::Path,
    fail_reason: &mut String,
) -> bool {
    *fail_reason = String::new();

    let gateway = net::ping(&config.gateway, config.gateway_timeout_ms, None);
    if !gateway.ok {
        *fail_reason = format!("网关 {} 不可达（{}）", config.gateway, gateway.detail);
        logger::warn(&format!("{}，跳过本轮认证", fail_reason));
        return false;
    }

    let nic = match net::find_gateway_nic(&config.gateway, config.gateway_timeout_ms) {
        Some(n) => n,
        None => {
            *fail_reason = "未找到可访问网关的网卡".to_string();
            logger::warn(&format!("{}，跳过本轮认证", fail_reason));
            return false;
        }
    };

    state.nic_ip = nic.ip.clone();
    state.nic_mac = nic.mac.clone();
    state.save(state_path);

    let mut authenticated = false;
    let attempts = attempts_for(config);
    for attempt in 0..attempts {
        if authenticated {
            break;
        }
        let auth = net::login(config, &nic);
        state.last_auth_time = now_string();
        state.last_auth_result = if auth.ok {
            "成功".to_string()
        } else {
            truncate(&auth.raw, 200)
        };
        state.save(state_path);

        if auth.ok {
            logger::warn(&format!(
                "重新认证成功（网卡 {}，MAC {}）",
                nic.ip, nic.mac
            ));
            authenticated = true;
        } else {
            logger::warn(&format!(
                "重新认证失败（第 {}/{} 次）：{}",
                attempt + 1,
                attempts,
                truncate(&auth.raw, 500)
            ));
            *fail_reason = truncate(&auth.raw, 120);
            if attempt + 1 < attempts {
                let delay = if config.auth_retry_delay_ms > 0 {
                    config.auth_retry_delay_ms as u32
                } else {
                    0
                };
                if wait_stop(delay) {
                    *fail_reason = "后台服务已停止".to_string();
                    return false;
                }
            }
        }
    }

    if !authenticated {
        logger::error("本轮认证全部失败");
        if fail_reason.is_empty() {
            *fail_reason = "服务端无有效返回".to_string();
        }
    }
    authenticated
}

/// 按静默策略推送认证结果通知。
///
/// 首次失败推送一次并进入静默期；静默期内再次失败不推送；
/// 重新认证成功后置位恢复待确认标志，待下一轮探测确认后推送恢复通知。
fn report_auth_result(
    ok: bool,
    fail_reason: &str,
    config: &Config,
    force: bool,
    ctx: &mut LoopCtx,
) {
    if ok {
        if force {
            ctx.reconnect_quiet = false;
            ctx.recovery_pending = false;
            logger::warn("推送认证通知：成功（手动触发，立即反馈）");
            tray::notify(text::NOTIFY_AUTH_TITLE, text::NOTIFY_AUTH_OK_TEXT, InfoIcon::Info);
            return;
        }
        if ctx.reconnect_quiet && !ctx.recovery_pending {
            ctx.recovery_pending = true;
            logger::warn("重新认证成功，等待探测确认网络恢复后再提示");
        }
        return;
    }

    if !should_notify(false, ctx.reconnect_quiet, force) {
        logger::info("静默期内不再推送失败通知");
        return;
    }
    ctx.reconnect_quiet = true;

    let reason = if fail_reason.is_empty() {
        "无返回内容"
    } else {
        fail_reason
    };
    logger::warn("推送认证通知：失败（此后进入静默，仅登录成功时解除）");
    let body = format!(
        "认证失败：{}。已进入静默重试，每 {} 秒重试一次，期间不再提示。",
        reason, config.retry_interval_sec
    );
    tray::notify(text::NOTIFY_AUTH_TITLE, &body, InfoIcon::Warning);
}

/// 等待下一轮探测，可被停止信号、内部唤醒或外部命名唤醒事件中断；返回是否停止。
fn wait_for_next_round(milliseconds: i32) -> bool {
    let ev = match EVENTS.get() {
        Some(e) => e,
        None => return false,
    };
    let handles = [ev.stop.0, ev.wake.0, ev.external_wake.0];
    let ms = if milliseconds < 0 { 0 } else { milliseconds as u32 };
    unsafe { WaitForMultipleObjects(&handles, false, ms) == WAIT_OBJECT_0 }
}

/// 等待重试间隔，可被停止信号中断；返回是否停止。
fn wait_stop(milliseconds: u32) -> bool {
    let ev = match EVENTS.get() {
        Some(e) => e,
        None => return false,
    };
    unsafe { WaitForSingleObject(ev.stop.0, milliseconds) == WAIT_OBJECT_0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notify_silence_logic() {
        assert!(should_notify(false, false, false));
        assert!(!should_notify(false, true, false));
        assert!(should_notify(false, true, true));
        assert!(should_notify(true, true, false));

        let mut config = Config::default();
        assert_eq!(config.auth_retry_delay_ms, 0);
        assert_eq!(attempts_for(&config), 3);
        config.retry_count = 0;
        assert_eq!(attempts_for(&config), 1);

        assert!(should_notify_recovery(true, false, false));
        assert!(!should_notify_recovery(false, false, true));
        assert!(should_notify_recovery(false, true, true));
    }

    fn simulate_flapping(legacy: bool) -> i32 {
        let mut quiet = false;
        let mut pending = false;
        let mut notifications = 0;
        let probe_ok = [false, false, false, true, false, true, false, true];
        let auth_ok = [false, false, true, true, true, true, true, true];
        for i in 0..probe_ok.len() {
            if probe_ok[i] {
                if legacy {
                    if quiet {
                        quiet = false;
                        notifications += 1;
                    }
                    continue;
                }
                if pending && should_notify_recovery(false, quiet, true) {
                    pending = false;
                    quiet = false;
                    notifications += 1;
                }
                continue;
            }
            if auth_ok[i] {
                if legacy {
                    quiet = false;
                    notifications += 1;
                    continue;
                }
                if quiet && !pending {
                    pending = true;
                }
                continue;
            }
            if !should_notify(false, quiet, false) {
                continue;
            }
            quiet = true;
            notifications += 1;
        }
        notifications
    }

    #[test]
    fn flapping_sequence_only_two_notifications() {
        assert_eq!(simulate_flapping(false), 2);
        assert_eq!(simulate_flapping(true), 4);
    }
}
