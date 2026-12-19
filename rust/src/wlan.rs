use std::sync::{LazyLock, Mutex};

use crate::shell;

struct WlanState {
    checked: bool,
    enabled: bool,
    detail: String,
}

static STATE: LazyLock<Mutex<WlanState>> = LazyLock::new(|| {
    Mutex::new(WlanState {
        checked: false,
        enabled: false,
        detail: String::new(),
    })
});

/// 系统是否启用随机硬件地址；无无线网卡或无法执行命令时返回 `false`。
pub fn mac_randomization_enabled() -> bool {
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if state.checked {
        return state.enabled;
    }
    state.checked = true;

    let (executed, output, _code) = shell::run("netsh.exe", "wlan show settings", 8000);
    if !executed {
        state.detail = "无法执行 netsh wlan show settings".to_string();
        return false;
    }
    let (enabled, detail) = parse_mac_randomization(&output);
    state.enabled = enabled;
    state.detail = detail;
    enabled
}

/// 返回检测依据（命中的 netsh 输出行）。
pub fn detail() -> String {
    let state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    state.detail.clone()
}

/// 解析 netsh 输出中的 MAC 随机化状态，返回 (是否开启, 命中行)。
///
/// 同时兼容中英文输出；“disabled/禁用/关闭”优先于“enabled/启用”判定。
pub fn parse_mac_randomization(output: &str) -> (bool, String) {
    if output.is_empty() {
        return (false, String::new());
    }

    let mut enabled = false;
    let mut detail = String::new();
    for raw_line in output.split(['\r', '\n']).filter(|l| !l.is_empty()) {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let mentions_random = line.to_lowercase().contains("random") || line.contains("随机");
        if !mentions_random {
            continue;
        }
        let lower = line.to_lowercase();
        if lower.contains("disabled")
            || lower.contains("禁用")
            || lower.contains("未启用")
            || lower.contains("关闭")
        {
            continue;
        }
        if lower.contains("enabled")
            || lower.contains("启用")
            || lower.contains("开启")
            || line.ends_with('开')
        {
            enabled = true;
            detail = line.to_string();
        }
    }
    (enabled, detail)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mac_randomization_parsing() {
        let disabled_english = "    Auto configuration logic is enabled on interface \"WLAN\"\r\n    MAC randomization disabled on interface WLAN\r\n";
        let enabled_english = "    MAC randomization enabled on interface WLAN\r\n";
        let enabled_chinese = "    MAC 随机化已在接口 WLAN 上启用\r\n";
        let disabled_chinese = "    MAC 随机化已在接口 WLAN 上禁用\r\n";
        let no_wireless = "There is no wireless interface on the system.\r\n";

        assert!(!parse_mac_randomization(disabled_english).0);
        assert!(parse_mac_randomization(enabled_english).0);
        assert!(parse_mac_randomization(enabled_chinese).0);
        assert!(!parse_mac_randomization(disabled_chinese).0);
        assert!(!parse_mac_randomization(no_wireless).0);
    }
}
