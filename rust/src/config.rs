use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::paths;

#[derive(Clone, Debug)]
pub struct Config {
    pub account: String,
    pub password: String,
    pub probe_host: String,
    pub probe_interval_sec: i32,
    pub probe_timeout_ms: i32,
    pub gateway: String,
    pub gateway_timeout_ms: i32,
    pub retry_count: i32,
    pub retry_interval_sec: i32,
    pub auth_retry_delay_ms: i32,
    pub portal_port: i32,
    pub portal_path: String,
    pub callback: String,
    pub login_method: i32,
    pub wlan_ac_ip: String,
    pub wlan_ac_name: String,
    pub js_version: String,
    pub portal_v: String,
    pub account_suffix: String,
    pub logout_path: String,
    pub logout_callback: String,
    pub ac_logout: i32,
    pub register_mode: i32,
    pub vlan_id: i32,
    pub enabled: bool,
    pub log_enabled: bool,
    pub log_level_text: String,
    pub log_max_lines: i32,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            account: String::new(),
            password: String::new(),
            probe_host: "223.6.6.6".to_string(),
            probe_interval_sec: 10,
            probe_timeout_ms: 3000,
            gateway: "192.168.110.1".to_string(),
            gateway_timeout_ms: 3000,
            retry_count: 3,
            retry_interval_sec: 60,
            auth_retry_delay_ms: 0,
            portal_port: 801,
            portal_path: "/eportal/portal/login".to_string(),
            callback: "dr1003".to_string(),
            login_method: 1,
            wlan_ac_ip: "192.168.110.2".to_string(),
            wlan_ac_name: "ME60".to_string(),
            js_version: "4.1.3".to_string(),
            portal_v: "4484".to_string(),
            account_suffix: String::new(),
            logout_path: "/eportal/portal/logout".to_string(),
            logout_callback: "dr1002".to_string(),
            ac_logout: 0,
            register_mode: 0,
            vlan_id: 1,
            enabled: true,
            log_enabled: true,
            log_level_text: "problem".to_string(),
            log_max_lines: paths::LOG_MAX_LINES,
        }
    }
}

impl Config {
    /// 读取配置文件；文件不存在、不可读或非 JSON 对象时返回 `None`。
    /// 复杂度 O(文件大小)。
    pub fn load(path: &Path) -> Option<Config> {
        if !path.exists() {
            return None;
        }
        let text = fs::read_to_string(path).ok()?;
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
        let root: Value = serde_json::from_str(text).ok()?;
        let data = root.as_object()?;

        let mut config = Config::default();
        config.account = get_string(data, "account", &config.account);
        config.password = get_string(data, "password", &config.password);
        config.probe_host = get_string(data, "probe_host", &config.probe_host);
        config.probe_interval_sec = get_int(data, "probe_interval_sec", config.probe_interval_sec);
        config.probe_timeout_ms = get_int(data, "probe_timeout_ms", config.probe_timeout_ms);
        config.gateway = get_string(data, "gateway", &config.gateway);
        config.gateway_timeout_ms = get_int(data, "gateway_timeout_ms", config.gateway_timeout_ms);
        config.retry_count = get_int(data, "retry_count", config.retry_count);
        config.retry_interval_sec = get_int(data, "retry_interval_sec", config.retry_interval_sec);
        config.auth_retry_delay_ms =
            get_int(data, "auth_retry_delay_ms", config.auth_retry_delay_ms);
        config.portal_port = get_int(data, "portal_port", config.portal_port);
        config.portal_path = get_string(data, "portal_path", &config.portal_path);
        config.callback = get_string(data, "callback", &config.callback);
        config.login_method = get_int(data, "login_method", config.login_method);
        config.wlan_ac_ip = get_string(data, "wlan_ac_ip", &config.wlan_ac_ip);
        config.wlan_ac_name = get_string(data, "wlan_ac_name", &config.wlan_ac_name);
        config.js_version = get_string(data, "js_version", &config.js_version);
        config.portal_v = get_string(data, "portal_v", &config.portal_v);
        config.logout_path = get_string(data, "logout_path", &config.logout_path);
        config.logout_callback = get_string(data, "logout_callback", &config.logout_callback);
        config.ac_logout = get_int(data, "ac_logout", config.ac_logout);
        config.register_mode = get_int(data, "register_mode", config.register_mode);
        config.vlan_id = get_int(data, "vlan_id", config.vlan_id);
        config.account_suffix = get_string(data, "account_suffix", &config.account_suffix);
        config.enabled = get_bool(data, "enabled", config.enabled);
        config.log_enabled = get_bool(data, "log_enabled", config.log_enabled);
        config.log_level_text = get_string(data, "log_level", &config.log_level_text);
        config.log_max_lines = get_int(data, "log_max_lines", config.log_max_lines);
        Some(config)
    }

    /// 保存配置为 UTF-8 BOM JSON；先写临时文件再原子替换目标文件。
    /// 父目录不存在时自动创建；所有 I/O 错误均被忽略，失败时保留原文件。
    pub fn save(&self, path: &Path) {
        if let Some(dir) = path.parent() {
            if !dir.as_os_str().is_empty() {
                let _ = fs::create_dir_all(dir);
            }
        }

        let mut builder = String::new();
        builder.push_str("{\n");
        append_string(&mut builder, "account", &self.account, true);
        append_string(&mut builder, "password", &self.password, true);
        append_string(&mut builder, "probe_host", &self.probe_host, true);
        append_number(&mut builder, "probe_interval_sec", self.probe_interval_sec, true);
        append_number(&mut builder, "probe_timeout_ms", self.probe_timeout_ms, true);
        append_string(&mut builder, "gateway", &self.gateway, true);
        append_number(&mut builder, "gateway_timeout_ms", self.gateway_timeout_ms, true);
        append_number(&mut builder, "retry_count", self.retry_count, true);
        append_number(&mut builder, "retry_interval_sec", self.retry_interval_sec, true);
        append_number(&mut builder, "auth_retry_delay_ms", self.auth_retry_delay_ms, true);
        append_number(&mut builder, "portal_port", self.portal_port, true);
        append_string(&mut builder, "portal_path", &self.portal_path, true);
        append_string(&mut builder, "callback", &self.callback, true);
        append_number(&mut builder, "login_method", self.login_method, true);
        append_string(&mut builder, "wlan_ac_ip", &self.wlan_ac_ip, true);
        append_string(&mut builder, "wlan_ac_name", &self.wlan_ac_name, true);
        append_string(&mut builder, "js_version", &self.js_version, true);
        append_string(&mut builder, "portal_v", &self.portal_v, true);
        append_string(&mut builder, "account_suffix", &self.account_suffix, true);
        append_string(&mut builder, "logout_path", &self.logout_path, true);
        append_string(&mut builder, "logout_callback", &self.logout_callback, true);
        append_number(&mut builder, "ac_logout", self.ac_logout, true);
        append_number(&mut builder, "register_mode", self.register_mode, true);
        append_number(&mut builder, "vlan_id", self.vlan_id, true);
        append_bool(&mut builder, "enabled", self.enabled, true);
        append_bool(&mut builder, "log_enabled", self.log_enabled, true);
        append_string(&mut builder, "log_level", &self.log_level_text, true);
        append_number(&mut builder, "log_max_lines", self.log_max_lines, false);
        builder.push_str("}\n");

        let mut bytes = Vec::with_capacity(builder.len() + 3);
        bytes.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
        bytes.extend_from_slice(builder.as_bytes());

        let temp_path = format!("{}.tmp", path.to_string_lossy());
        if fs::write(&temp_path, &bytes).is_ok() {
            if fs::rename(&temp_path, path).is_err() {
                let _ = fs::remove_file(&temp_path);
            }
        }
    }
}

/// 追加 JSON 字符串字段，转义规则与 `escape` 一致。
fn append_string(builder: &mut String, key: &str, value: &str, trailing_comma: bool) {
    builder.push_str("  \"");
    builder.push_str(key);
    builder.push_str("\": \"");
    builder.push_str(&escape(value));
    builder.push('"');
    builder.push_str(if trailing_comma { ",\n" } else { "\n" });
}

/// 追加 JSON 数值字段。
fn append_number(builder: &mut String, key: &str, value: i32, trailing_comma: bool) {
    builder.push_str("  \"");
    builder.push_str(key);
    builder.push_str("\": ");
    builder.push_str(&value.to_string());
    builder.push_str(if trailing_comma { ",\n" } else { "\n" });
}

/// 追加 JSON 布尔字段。
fn append_bool(builder: &mut String, key: &str, value: bool, trailing_comma: bool) {
    builder.push_str("  \"");
    builder.push_str(key);
    builder.push_str("\": ");
    builder.push_str(if value { "true" } else { "false" });
    builder.push_str(if trailing_comma { ",\n" } else { "\n" });
}

/// JSON 字符串转义，复杂度 O(n)。
fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 8);
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\r' => out.push_str("\\r"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

/// 按字符串读取字段，数字与布尔值转为文本形式，其余类型回退默认值。
fn get_string(data: &serde_json::Map<String, Value>, key: &str, fallback: &str) -> String {
    match data.get(key) {
        None | Some(Value::Null) => fallback.to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => (if *b { "true" } else { "false" }).to_string(),
        Some(other) => other.to_string(),
    }
}

/// 按整数读取字段，接受数值、数字字符串与小数截断，越界回退默认值。
fn get_int(data: &serde_json::Map<String, Value>, key: &str, fallback: i32) -> i32 {
    match data.get(key) {
        None | Some(Value::Null) => fallback,
        Some(Value::Number(n)) => {
            if let Some(v) = n.as_i64() {
                if v >= i32::MIN as i64 && v <= i32::MAX as i64 {
                    return v as i32;
                }
                return fallback;
            }
            if let Some(v) = n.as_f64() {
                return v as i32;
            }
            fallback
        }
        Some(Value::String(s)) => s.trim().parse::<i32>().unwrap_or(fallback),
        Some(Value::Bool(_)) => fallback,
        _ => fallback,
    }
}

/// 按布尔读取字段，接受 `true/false/1/0` 的文本与数值形式。
fn get_bool(data: &serde_json::Map<String, Value>, key: &str, fallback: bool) -> bool {
    match data.get(key) {
        None | Some(Value::Null) => fallback,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => match n.to_string().to_lowercase().as_str() {
            "true" | "1" => true,
            "false" | "0" => false,
            _ => fallback,
        },
        Some(Value::String(s)) => match s.trim().to_lowercase().as_str() {
            "true" | "1" => true,
            "false" | "0" => false,
            _ => fallback,
        },
        _ => fallback,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_roundtrip() {
        let dir = std::env::temp_dir().join("guishi_rust_test_cfg");
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("test-config.json");
        let mut config = Config::default();
        config.account = "20230001".to_string();
        config.password = "P@ss word\"quote".to_string();
        config.probe_interval_sec = 15;
        config.retry_count = 2;
        config.log_level_text = "all".to_string();
        config.save(&path);

        let loaded = Config::load(&path).expect("load");
        assert_eq!(loaded.account, "20230001");
        assert_eq!(loaded.password, "P@ss word\"quote");
        assert_eq!(loaded.probe_interval_sec, 15);
        assert_eq!(loaded.retry_count, 2);
        assert_eq!(loaded.log_level_text, "all");
        assert_eq!(loaded.gateway, "192.168.110.1");
        assert!(loaded.enabled);
        assert_eq!(loaded.log_max_lines, paths::LOG_MAX_LINES);
        let _ = fs::remove_file(&path);
    }
}
