use std::fs;
use std::sync::{LazyLock, Mutex};

use crate::paths;
use crate::winutil::now_string;

pub const FILE_HEADER: &str = "# 桂林师院校园网自动登录 运行日志";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LogLevel {
    Off = 0,
    Problem = 1,
    All = 2,
}

struct LoggerState {
    level: LogLevel,
    max_lines: i32,
    /// 缓存的有效行数；-1 表示未知。
    line_count: i32,
    /// 缓存对应的文件长度；与当前文件长度不一致时缓存失效。
    file_length: i64,
}

static STATE: LazyLock<Mutex<LoggerState>> = LazyLock::new(|| {
    Mutex::new(LoggerState {
        level: LogLevel::Problem,
        max_lines: paths::LOG_MAX_LINES,
        line_count: -1,
        file_length: -1,
    })
});

/// 配置日志级别与滚动上限；上限超出允许区间时保持原值。
pub fn configure_with_max(enabled: bool, level_text: &str, max_lines: i32) {
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if (paths::LOG_MAX_LINES_MIN..=paths::LOG_MAX_LINES_MAX).contains(&max_lines) {
        state.max_lines = max_lines;
    }
    drop(state);
    configure(enabled, level_text);
}

/// 配置日志级别；`enabled=false` 时强制关闭。
pub fn configure(enabled: bool, level_text: &str) {
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if !enabled {
        state.level = LogLevel::Off;
        return;
    }
    state.level = parse_level(level_text);
}

/// 将配置文本映射为日志级别：`off` 关闭，`all` 调试，其余按仅问题处理。
pub fn parse_level(level_text: &str) -> LogLevel {
    if level_text.is_empty() {
        return LogLevel::Problem;
    }
    match level_text.trim().to_lowercase().as_str() {
        "off" => LogLevel::Off,
        "all" => LogLevel::All,
        _ => LogLevel::Problem,
    }
}

/// 写入 INFO 级别日志，仅 `All` 级别记录。
pub fn info(message: &str) {
    write("INFO", message);
}

/// 写入 WARN 级别日志，`Problem` 与 `All` 级别均记录。
pub fn warn(message: &str) {
    write("WARN", message);
}

/// 写入 ERROR 级别日志，`Problem` 与 `All` 级别均记录。
pub fn error(message: &str) {
    write("ERROR", message);
}

/// 返回缓存行数；文件长度变化或日志不存在时返回 -1（0 表示文件缺失）。
fn count_lines(state: &LoggerState) -> i32 {
    if state.line_count < 0 {
        return -1;
    }
    match fs::metadata(paths::log_path()) {
        Ok(meta) => {
            if meta.len() as i64 != state.file_length {
                return -1;
            }
            state.line_count
        }
        Err(_) => 0,
    }
}

/// 记录当前日志文件长度，供下次行数缓存校验。
fn remember_size(state: &mut LoggerState) {
    state.file_length = fs::metadata(paths::log_path())
        .map(|m| m.len() as i64)
        .unwrap_or(-1);
}

/// 按级别过滤后写入一行日志。
fn write(tag: &str, message: &str) {
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if state.level == LogLevel::Off {
        return;
    }
    if state.level == LogLevel::Problem && tag != "WARN" && tag != "ERROR" {
        return;
    }

    let _ = write_locked(&mut state, tag, message);
}

/// 追加或滚动重写日志文件。
///
/// 未达上限时追加，复杂度 O(1)；达到上限时整体重写并一次性裁掉
/// `LOG_KEEP_MARGIN_LINES` 余量，避免每行都触发全文件重写。
fn write_locked(state: &mut LoggerState, tag: &str, message: &str) -> std::io::Result<()> {
    let path = paths::log_path();
    if let Some(dir) = path.parent() {
        if !dir.as_os_str().is_empty() && !dir.exists() {
            fs::create_dir_all(dir)?;
        }
    }

    let line = format!("{} [{}] {}", now_string(), tag, message);
    let known_count = count_lines(state);

    if known_count >= 0 && known_count < state.max_lines {
        if known_count == 0 {
            let mut content = Vec::new();
            content.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
            content.extend_from_slice(FILE_HEADER.as_bytes());
            content.extend_from_slice(b"\r\n");
            content.extend_from_slice(line.as_bytes());
            content.extend_from_slice(b"\r\n");
            fs::write(&path, content)?;
            state.line_count = 2;
        } else {
            let mut file = fs::OpenOptions::new().append(true).create(true).open(&path)?;
            use std::io::Write;
            file.write_all(format!("{}\r\n", line).as_bytes())?;
            state.line_count = known_count + 1;
        }
        remember_size(state);
        return Ok(());
    }

    let mut lines: Vec<String> = Vec::new();
    if path.exists() {
        if let Ok(text) = fs::read_to_string(&path) {
            let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
            lines = text
                .lines()
                .map(|l| l.trim_end_matches('\r').to_string())
                .collect();
        }
    }
    if lines.is_empty() {
        lines.push(FILE_HEADER.to_string());
    }
    lines.push(line);

    let max_lines = state.max_lines.max(1) as usize;
    if lines.len() > max_lines {
        let keep_margin = paths::LOG_KEEP_MARGIN_LINES.max(0) as usize;
        let remove_count = lines.len().saturating_sub(max_lines.saturating_sub(keep_margin));
        if remove_count > 0 && 1 + remove_count <= lines.len() {
            lines.drain(1..1 + remove_count);
        }
    }

    let mut content = Vec::new();
    content.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    for l in &lines {
        content.extend_from_slice(l.as_bytes());
        content.extend_from_slice(b"\r\n");
    }
    fs::write(&path, content)?;
    state.line_count = lines.len() as i32;
    remember_size(state);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_levels() {
        assert_eq!(parse_level(""), LogLevel::Problem);
        assert_eq!(parse_level("off"), LogLevel::Off);
        assert_eq!(parse_level("ALL"), LogLevel::All);
        assert_eq!(parse_level("problem"), LogLevel::Problem);
        assert_eq!(parse_level("weird"), LogLevel::Problem);
    }
}
