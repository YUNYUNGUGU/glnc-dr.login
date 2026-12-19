use std::fs;
use std::path::Path;

use serde_json::Value;

#[derive(Clone, Debug, Default)]
pub struct RuntimeState {
    pub last_probe_ok: bool,
    pub last_probe_time: String,
    pub last_probe_detail: String,
    pub last_auth_time: String,
    pub last_auth_result: String,
    pub nic_ip: String,
    pub nic_mac: String,
    pub daemon_started: String,
}

impl RuntimeState {
    /// 读取运行状态；文件缺失或损坏时返回空状态。
    pub fn load(path: &Path) -> RuntimeState {
        let mut state = RuntimeState::default();
        let text = match fs::read_to_string(path) {
            Ok(t) => t,
            Err(_) => return state,
        };
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
        let root: Value = match serde_json::from_str(text) {
            Ok(v) => v,
            Err(_) => return state,
        };
        let data = match root.as_object() {
            Some(d) => d,
            None => return state,
        };
        state.last_probe_ok = read_bool(data, "last_probe_ok");
        state.last_probe_time = read_string(data, "last_probe_time");
        state.last_probe_detail = read_string(data, "last_probe_detail");
        state.last_auth_time = read_string(data, "last_auth_time");
        state.last_auth_result = read_string(data, "last_auth_result");
        state.nic_ip = read_string(data, "nic_ip");
        state.nic_mac = read_string(data, "nic_mac");
        state.daemon_started = read_string(data, "daemon_started");
        state
    }

    /// 保存运行状态；先写临时文件再原子替换，写失败时保留旧内容。
    pub fn save(&self, path: &Path) {
        let mut builder = String::new();
        builder.push_str("{\n");
        builder.push_str("  \"last_probe_ok\": ");
        builder.push_str(if self.last_probe_ok { "true" } else { "false" });
        builder.push_str(",\n");
        builder.push_str("  \"last_probe_time\": \"");
        builder.push_str(&escape(&self.last_probe_time));
        builder.push_str("\",\n");
        builder.push_str("  \"last_probe_detail\": \"");
        builder.push_str(&escape(&self.last_probe_detail));
        builder.push_str("\",\n");
        builder.push_str("  \"last_auth_time\": \"");
        builder.push_str(&escape(&self.last_auth_time));
        builder.push_str("\",\n");
        builder.push_str("  \"last_auth_result\": \"");
        builder.push_str(&escape(&self.last_auth_result));
        builder.push_str("\",\n");
        builder.push_str("  \"nic_ip\": \"");
        builder.push_str(&escape(&self.nic_ip));
        builder.push_str("\",\n");
        builder.push_str("  \"nic_mac\": \"");
        builder.push_str(&escape(&self.nic_mac));
        builder.push_str("\",\n");
        builder.push_str("  \"daemon_started\": \"");
        builder.push_str(&escape(&self.daemon_started));
        builder.push_str("\"\n");
        builder.push_str("}\n");

        let mut bytes = Vec::with_capacity(builder.len() + 3);
        bytes.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
        bytes.extend_from_slice(builder.as_bytes());

        let temp_path = format!("{}.tmp", path.to_string_lossy());
        if fs::write(&temp_path, &bytes).is_ok() && fs::rename(&temp_path, path).is_err() {
            let _ = fs::remove_file(&temp_path);
        }
    }
}

/// 状态字段的字符串转义：换行折叠为空格以保持单行显示。
fn escape(value: &str) -> String {
    if value.is_empty() {
        return String::new();
    }
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\r', " ")
        .replace('\n', " ")
}

/// 按字符串读取字段，缺失或空值返回空串。
fn read_string(data: &serde_json::Map<String, Value>, key: &str) -> String {
    match data.get(key) {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => (if *b { "true" } else { "false" }).to_string(),
        Some(other) => other.to_string(),
    }
}

/// 按布尔读取字段，接受布尔、非零数值与 `"true"` 文本。
fn read_bool(data: &serde_json::Map<String, Value>, key: &str) -> bool {
    match data.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => s.eq_ignore_ascii_case("true"),
        Some(Value::Number(n)) => n.as_i64().map(|v| v != 0).unwrap_or(false),
        _ => false,
    }
}
