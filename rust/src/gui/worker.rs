use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex as StdMutex};
use std::thread;
use std::time::Duration;

use native_windows_gui as nwg;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Threading::GetCurrentProcessId;

use crate::config::Config;
use crate::installer;
use crate::isp;
use crate::logger;
use crate::net;
use crate::paths;
use crate::shell;
use crate::state::RuntimeState;
use crate::text;

/// 功能线程采集的状态快照，UI 线程只读取它刷新界面。
#[derive(Clone, Default)]
pub(super) struct StatusSnapshot {
    pub(super) config_exists: bool,
    pub(super) enabled: bool,
    pub(super) account: String,
    pub(super) has_credentials: bool,
    pub(super) daemon_running: bool,
    pub(super) last_probe_time: String,
    pub(super) last_probe_ok: bool,
    pub(super) last_auth_time: String,
    pub(super) last_auth_result: String,
    pub(super) mac_randomized: bool,
    pub(super) autostart_on: bool,
    pub(super) startup_issue: Option<String>,
}

/// UI 线程提交给功能线程的命令。
pub(super) enum Command {
    ToggleEnabled,
    SaveAccount {
        account: String,
        password: String,
        isp_index: i32,
    },
    SaveConfig {
        interval: i32,
        retry_count: i32,
        timeout: i32,
        host: String,
        retry_interval: i32,
        log_max: i32,
        log_index: usize,
    },
    ToggleAutostart,
    RepairAutostart,
    Diagnostics,
    ResetDiagNic,
    DiagAuth,
    Logout { disable_enabled: bool },
    Uninstall,
}

/// 功能线程回传给 UI 线程的事件。
pub(super) enum Event {
    Status(StatusSnapshot),
    ShowMain,
    ShowAccount,
    Message { is_error: bool, text: String },
    DiagDone { text: String },
    AuthText { text: String },
    ExitApp,
}

/// 功能线程私有状态：最近一次诊断选出的网卡，供发送认证请求复用。
struct WorkerState {
    diag_nic: Option<net::NicInfo>,
}

/// 追加事件并唤醒 UI 线程；队列锁中毒时取回内部数据继续使用。
pub(super) fn push_event(events: &StdMutex<Vec<Event>>, sender: &nwg::NoticeSender, ev: Event) {
    events.lock().unwrap_or_else(|e| e.into_inner()).push(ev);
    sender.notice();
}

/// 启动功能线程，返回用于通知其退出的存活标志。
///
/// 线程首先采集一份初始快照（可能因首次 netsh 检测稍有延迟），
/// 之后以 1 秒超时等待命令；超时或命令执行完成后均重新采集并推送状态。
pub(super) fn spawn(
    rx: Receiver<Command>,
    sender: nwg::NoticeSender,
    events: Arc<StdMutex<Vec<Event>>>,
) -> Arc<AtomicBool> {
    let alive = Arc::new(AtomicBool::new(true));
    let alive_worker = alive.clone();
    thread::spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let mut state = WorkerState { diag_nic: None };
        push_event(&events, &sender, Event::Status(collect_snapshot()));
        loop {
            let cmd = if alive_worker.load(Ordering::Relaxed) {
                match rx.recv_timeout(Duration::from_millis(1000)) {
                    Ok(cmd) => Some(cmd),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            } else {
                break;
            };
            if let Some(cmd) = cmd {
                worker_handle(cmd, &mut state, &events, &sender);
            }
            push_event(&events, &sender, Event::Status(collect_snapshot()));
        }
    });
    alive
}

/// 采集状态快照：读取配置与运行状态、检测互斥体、缓存无线检测结果并校验自启快捷方式。
///
/// 首次调用包含一次 netsh 执行与若干 COM 调用，其余调用仅涉及小文件读取与校验。
fn collect_snapshot() -> StatusSnapshot {
    let config = Config::load(&paths::config_path());
    let state = RuntimeState::load(&paths::state_path());
    let mut snap = StatusSnapshot::default();
    snap.config_exists = config.is_some();
    if let Some(c) = &config {
        snap.enabled = c.enabled;
        snap.account = c.account.clone();
        snap.has_credentials = !c.account.is_empty() && !c.password.is_empty();
    }
    snap.daemon_running = shell::mutex_exists(paths::MUTEX_DAEMON);
    snap.last_probe_time = state.last_probe_time.clone();
    snap.last_probe_ok = state.last_probe_ok;
    snap.last_auth_time = state.last_auth_time.clone();
    snap.last_auth_result = state.last_auth_result.clone();
    snap.mac_randomized = crate::wlan::mac_randomization_enabled();
    match installer::startup_shortcut_valid() {
        Ok(()) => snap.autostart_on = true,
        Err(detail) => {
            snap.autostart_on = false;
            snap.startup_issue = Some(detail);
        }
    }
    snap
}

fn worker_handle(
    cmd: Command,
    st: &mut WorkerState,
    events: &StdMutex<Vec<Event>>,
    sender: &nwg::NoticeSender,
) {
    match cmd {
        Command::ToggleEnabled => worker_toggle_enabled(events, sender),
        Command::SaveAccount {
            account,
            password,
            isp_index,
        } => worker_save_account(account, password, isp_index, events, sender),
        Command::SaveConfig {
            interval,
            retry_count,
            timeout,
            host,
            retry_interval,
            log_max,
            log_index,
        } => worker_save_config(
            interval,
            retry_count,
            timeout,
            host,
            retry_interval,
            log_max,
            log_index,
            events,
            sender,
        ),
        Command::ToggleAutostart => worker_toggle_autostart(events, sender),
        Command::RepairAutostart => worker_repair_autostart(events, sender),
        Command::Diagnostics => worker_diagnostics(st, events, sender),
        Command::ResetDiagNic => st.diag_nic = None,
        Command::DiagAuth => worker_diag_auth(st, events, sender),
        Command::Logout { disable_enabled } => worker_logout(disable_enabled, events, sender),
        Command::Uninstall => worker_uninstall(events, sender),
    }
}

/// 切换自动登录开关；开启时优先唤醒已有后台服务，否则启动新进程。
fn worker_toggle_enabled(events: &StdMutex<Vec<Event>>, sender: &nwg::NoticeSender) {
    let path = paths::config_path();
    let mut config = match Config::load(&path) {
        Some(c) => c,
        None => {
            push_event(
                events,
                sender,
                Event::Message {
                    is_error: true,
                    text: "配置文件不存在，请先配置登录账号。".to_string(),
                },
            );
            push_event(events, sender, Event::ShowAccount);
            return;
        }
    };

    if config.enabled {
        config.enabled = false;
        config.save(&path);
        shell::wake_daemon();
        logger::info("界面：已关闭自动登录");
    } else {
        config.enabled = true;
        config.save(&path);
        if !shell::wake_daemon() && !shell::start_daemon() {
            push_event(
                events,
                sender,
                Event::Message {
                    is_error: true,
                    text: "启动后台服务失败，请确认程序文件完整。".to_string(),
                },
            );
        } else {
            logger::info("界面：已开启自动登录");
        }
    }
}

/// 保存账号信息并在自动登录开启时确保后台服务可用。
fn worker_save_account(
    account: String,
    password: String,
    isp_index: i32,
    events: &StdMutex<Vec<Event>>,
    sender: &nwg::NoticeSender,
) {
    let path = paths::config_path();
    let mut config = Config::load(&path).unwrap_or_default();
    config.account = account;
    config.password = password;
    config.account_suffix = isp::suffix(isp_index).to_string();
    config.save(&path);

    if !shell::wake_daemon() && config.enabled {
        shell::start_daemon();
    }

    push_event(events, sender, Event::ShowMain);
    push_event(
        events,
        sender,
        Event::Message {
            is_error: false,
            text: "账号信息已保存。".to_string(),
        },
    );
}

/// 保存参数配置并在自动登录开启时确保后台服务可用。
fn worker_save_config(
    interval: i32,
    retry_count: i32,
    timeout: i32,
    host: String,
    retry_interval: i32,
    log_max: i32,
    log_index: usize,
    events: &StdMutex<Vec<Event>>,
    sender: &nwg::NoticeSender,
) {
    let path = paths::config_path();
    let mut config = match Config::load(&path) {
        Some(c) => c,
        None => {
            push_event(
                events,
                sender,
                Event::Message {
                    is_error: true,
                    text: "配置文件不存在，请先配置登录账号。".to_string(),
                },
            );
            return;
        }
    };

    config.probe_interval_sec = interval;
    config.retry_count = retry_count;
    config.probe_timeout_ms = timeout;
    config.probe_host = host;
    config.retry_interval_sec = retry_interval;
    config.log_max_lines = log_max;
    match log_index {
        0 => {
            config.log_enabled = false;
            config.log_level_text = "off".to_string();
        }
        2 => {
            config.log_enabled = true;
            config.log_level_text = "all".to_string();
        }
        _ => {
            config.log_enabled = true;
            config.log_level_text = "problem".to_string();
        }
    }
    config.save(&path);

    if !shell::wake_daemon() && config.enabled {
        shell::start_daemon();
    }

    push_event(events, sender, Event::ShowMain);
    push_event(
        events,
        sender,
        Event::Message {
            is_error: false,
            text: "配置已保存。".to_string(),
        },
    );
}

/// 切换开机自启：快捷方式有效则删除，否则在程序文件存在时重建。
fn worker_toggle_autostart(events: &StdMutex<Vec<Event>>, sender: &nwg::NoticeSender) {
    if installer::startup_shortcut_valid().is_ok() {
        if installer::remove_startup_shortcut() {
            push_event(
                events,
                sender,
                Event::Message {
                    is_error: false,
                    text: "已关闭开机自启动。".to_string(),
                },
            );
        } else {
            push_event(
                events,
                sender,
                Event::Message {
                    is_error: true,
                    text: text::AUTO_START_REMOVE_FAILED.to_string(),
                },
            );
        }
    } else if !paths::installed_exe().exists() {
        push_event(
            events,
            sender,
            Event::Message {
                is_error: true,
                text: "未找到安装目录内的程序文件，请先完成安装。".to_string(),
            },
        );
    } else {
        match installer::create_startup_shortcut() {
            Ok(()) => push_event(
                events,
                sender,
                Event::Message {
                    is_error: false,
                    text: text::AUTO_START_ON_DONE.to_string(),
                },
            ),
            Err(reason) => push_event(
                events,
                sender,
                Event::Message {
                    is_error: true,
                    text: format!(
                        "开启失败：{}\n若提示权限不足，请以管理员身份运行本程序后重试。",
                        reason
                    ),
                },
            ),
        }
    }
}

/// 以管理员权限重写开机自启快捷方式；等待提权进程返回后提示结果。
fn worker_repair_autostart(events: &StdMutex<Vec<Event>>, sender: &nwg::NoticeSender) {
    let (exit_code, started) = shell::run_elevated_self(paths::ARG_REPAIR_ELEVATED, 60000);
    let message = if started && exit_code == 0 {
        "开机自启已修复。".to_string()
    } else {
        "修复失败，请以管理员身份重新运行本程序后重试。".to_string()
    };
    push_event(
        events,
        sender,
        Event::Message {
            is_error: false,
            text: message,
        },
    );
}

/// 诊断任务：枚举网卡、检测随机硬件地址、探测外网与网关并选出目标网卡。
///
/// 结果写入 `st.diag_nic` 供后续认证请求复用；所有探测串行执行，最坏耗时
/// 约为两次 ping 超时加一次网卡遍历。
fn worker_diagnostics(
    st: &mut WorkerState,
    events: &StdMutex<Vec<Event>>,
    sender: &nwg::NoticeSender,
) {
    let config = match Config::load(&paths::config_path()) {
        Some(c) => c,
        None => {
            push_event(
                events,
                sender,
                Event::Message {
                    is_error: true,
                    text: "配置文件不存在，请先配置登录账号。".to_string(),
                },
            );
            return;
        }
    };

    let mut out = String::new();
    out.push_str("本机网卡：\r\n");
    let nics = net::candidate_nics();
    if nics.is_empty() {
        out.push_str("    未发现可用网卡\r\n");
    }
    for nic in &nics {
        out.push_str(&format!("    {}    {}    {}\r\n", nic.ip, nic.mac, nic.name));
    }
    out.push_str("\r\n");

    let mac_randomized = crate::wlan::mac_randomization_enabled();
    out.push_str(&format!(
        "随机硬件地址：{}\r\n",
        if mac_randomized {
            "已开启（建议关闭，可能导致认证掉线）"
        } else {
            "未开启或未检测到无线网卡"
        }
    ));
    if mac_randomized && !crate::wlan::detail().is_empty() {
        out.push_str(&format!("    检测依据：{}\r\n", crate::wlan::detail()));
    }
    out.push_str("\r\n");

    let probe = net::ping(&config.probe_host, config.probe_timeout_ms, None);
    out.push_str(&format!(
        "探测 {}：{}\r\n",
        config.probe_host,
        if probe.ok {
            format!("成功，耗时 {} 毫秒", probe.rtt_ms)
        } else {
            format!("失败，{}", probe.detail)
        }
    ));

    let gateway = net::ping(&config.gateway, config.gateway_timeout_ms, None);
    out.push_str(&format!(
        "探测 {}：{}\r\n",
        config.gateway,
        if gateway.ok {
            format!("成功，耗时 {} 毫秒", gateway.rtt_ms)
        } else {
            format!("失败，{}", gateway.detail)
        }
    ));

    let target = net::find_gateway_nic(&config.gateway, config.gateway_timeout_ms);
    match &target {
        Some(nic) => out.push_str(&format!("\r\n将使用网卡：{}    MAC {}\r\n", nic.ip, nic.mac)),
        None => out.push_str("\r\n未找到可访问网关的网卡。\r\n"),
    }

    st.diag_nic = target;
    push_event(events, sender, Event::DiagDone { text: out });
}

/// 发送一次认证请求；优先复用诊断结果中的网卡，未诊断时临时查找。
///
/// 诊断页输出由 UI 线程追加，本函数仅回传追加文本，避免跨线程访问控件。
fn worker_diag_auth(
    st: &mut WorkerState,
    events: &StdMutex<Vec<Event>>,
    sender: &nwg::NoticeSender,
) {
    let config = match Config::load(&paths::config_path()) {
        Some(c) => c,
        None => {
            push_event(
                events,
                sender,
                Event::Message {
                    is_error: true,
                    text: "配置文件不存在，请先配置登录账号。".to_string(),
                },
            );
            return;
        }
    };

    let nic = match st.diag_nic.clone() {
        Some(n) => Some(n),
        None => net::find_gateway_nic(&config.gateway, config.gateway_timeout_ms),
    };
    let nic = match nic {
        Some(n) => n,
        None => {
            push_event(
                events,
                sender,
                Event::Message {
                    is_error: true,
                    text: "未找到可访问网关的网卡，请先点击“开始诊断”。".to_string(),
                },
            );
            return;
        }
    };

    let auth = net::login(&config, &nic);
    push_event(
        events,
        sender,
        Event::AuthText {
            text: format!(
                "\r\n认证结果：{}\r\n原始返回：{}\r\n",
                if auth.ok { "成功" } else { "失败" },
                auth.raw
            ),
        },
    );
}

/// 注销校园网登录；可选同时关闭自动登录。网卡优先取最佳接口，其次回退到状态文件记录。
fn worker_logout(disable_enabled: bool, events: &StdMutex<Vec<Event>>, sender: &nwg::NoticeSender) {
    let path = paths::config_path();
    let mut config = match Config::load(&path) {
        Some(c) if !c.account.is_empty() && !c.password.is_empty() => c,
        _ => {
            push_event(
                events,
                sender,
                Event::Message {
                    is_error: true,
                    text: text::LOGOUT_NEEDS_ACCOUNT.to_string(),
                },
            );
            return;
        }
    };

    if disable_enabled {
        config.enabled = false;
        config.save(&path);
        shell::wake_daemon();
        logger::warn("注销前已关闭自动登录");
    }

    let mut nic = net::find_gateway_nic(&config.gateway, config.gateway_timeout_ms);
    if nic.is_none() {
        let saved = RuntimeState::load(&paths::state_path());
        if !saved.nic_ip.is_empty() && !saved.nic_mac.is_empty() {
            nic = Some(net::NicInfo {
                name: String::new(),
                ip: saved.nic_ip,
                mac: saved.nic_mac,
                index: 0,
            });
        }
    }
    let nic = match nic {
        Some(n) => n,
        None => {
            logger::warn("注销失败：未能确定可用网卡");
            push_event(
                events,
                sender,
                Event::Message {
                    is_error: true,
                    text: text::LOGOUT_NIC_FAILED.to_string(),
                },
            );
            return;
        }
    };

    let outcome = net::logout(&config, &nic);

    let state_path = paths::state_path();
    let mut state = RuntimeState::load(&state_path);
    state.last_auth_time = crate::winutil::now_string();
    state.last_auth_result = if outcome.ok {
        "已注销".to_string()
    } else {
        "注销失败".to_string()
    };
    state.last_probe_ok = false;
    state.save(&state_path);

    if outcome.ok {
        logger::warn("已提交注销请求，服务端确认下线");
        push_event(
            events,
            sender,
            Event::Message {
                is_error: false,
                text: text::LOGOUT_DONE.to_string(),
            },
        );
    } else {
        let mut preview = outcome.raw.replace('\r', " ").replace('\n', " ");
        if preview.chars().count() > 200 {
            preview = format!("{}...", preview.chars().take(200).collect::<String>());
        }
        logger::warn(&format!("注销未成功：{}", preview));
        push_event(
            events,
            sender,
            Event::Message {
                is_error: true,
                text: format!("注销未成功，服务端返回：{}", preview),
            },
        );
    }
}

/// 执行卸载并回报结果；调用方位于安装目录内时卸载完成后通知 UI 退出。
fn worker_uninstall(events: &StdMutex<Vec<Event>>, sender: &nwg::NoticeSender) {
    let running_inside = paths::is_under(&paths::self_exe(), &paths::install_dir());
    let pid = unsafe { GetCurrentProcessId() };
    let (exit_code, started) = installer::run_elevated_uninstall(pid);
    if !started {
        push_event(
            events,
            sender,
            Event::Message {
                is_error: true,
                text: "无法启动卸载程序（可能取消了管理员授权），卸载未执行。".to_string(),
            },
        );
        return;
    }
    if exit_code != 0 {
        let residue = installer::collect_uninstall_residue();
        let extra = if residue.is_empty() {
            String::new()
        } else {
            format!("\n未清除的项：{}", residue)
        };
        push_event(
            events,
            sender,
            Event::Message {
                is_error: true,
                text: format!("卸载失败，退出码 {}。{}", exit_code, extra),
            },
        );
        return;
    }

    if running_inside {
        push_event(
            events,
            sender,
            Event::Message {
                is_error: false,
                text: "已卸载，本窗口关闭后将自动清理程序目录。".to_string(),
            },
        );
        push_event(events, sender, Event::ExitApp);
        return;
    }

    let removed = installer::wait_directory_removed(
        &paths::install_dir(),
        paths::DIRECTORY_REMOVE_WAIT_MS,
    );
    let residue = installer::collect_uninstall_residue();
    if removed && residue.is_empty() {
        push_event(
            events,
            sender,
            Event::Message {
                is_error: false,
                text: "已卸载，程序目录、快捷方式与注册表信息已全部清除。".to_string(),
            },
        );
    } else {
        push_event(
            events,
            sender,
            Event::Message {
                is_error: false,
                text: format!("卸载已执行，但仍有残留，请手动处理：{}", residue),
            },
        );
    }
}
