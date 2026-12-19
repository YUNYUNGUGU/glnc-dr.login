use windows::core::PCWSTR;
use windows::Win32::System::Registry::{RegQueryValueExW, HKEY, REG_VALUE_TYPE};

/// 转为以 NUL 结尾的 UTF-16 缓冲区。
pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// 从固定长度 UTF-16 缓冲区读取字符串，遇 NUL 截止。
pub fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

/// 从以 NUL 结尾的 UTF-16 指针读取字符串；空指针返回空串。
///
/// # Safety
/// 指针必须指向有效的 NUL 结尾 UTF-16 序列。
pub unsafe fn from_wide_ptr(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    while *p.add(len) != 0 {
        len += 1;
    }
    String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
}

/// 取缓冲区的 `PCWSTR`，要求缓冲区内容已经 NUL 结尾或在后续调用中附带长度。
pub fn pcwstr(buf: &[u16]) -> PCWSTR {
    PCWSTR(buf.as_ptr())
}

/// ASCII 快速路径后回退到 Unicode 小写比较。
pub fn eq_ignore_case(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b) || a.to_lowercase() == b.to_lowercase()
}

/// 忽略大小写的子串判断，用于解析系统命令输出。
pub fn contains_ignore_case(haystack: &str, needle: &str) -> bool {
    haystack.to_lowercase().contains(&needle.to_lowercase())
}

/// 读取已打开注册表项中的字符串值，按 UTF-16 解码，容忍末尾缺失 NUL。
///
/// # Safety
/// `key` 必须是有效的已打开注册表项句柄。
pub unsafe fn reg_query_string(key: HKEY, value_name: &str) -> Option<String> {
    let name_w = to_wide(value_name);
    let mut ty = REG_VALUE_TYPE::default();
    let mut size: u32 = 0;
    let res = RegQueryValueExW(
        key,
        PCWSTR(name_w.as_ptr()),
        None,
        Some(&mut ty),
        None,
        Some(&mut size),
    );
    if res.is_err() || size == 0 {
        return None;
    }
    let mut buf = vec![0u8; size as usize];
    let res = RegQueryValueExW(
        key,
        PCWSTR(name_w.as_ptr()),
        None,
        Some(&mut ty),
        Some(buf.as_mut_ptr()),
        Some(&mut size),
    );
    if res.is_err() {
        return None;
    }
    let u16_len = (size as usize) / 2;
    let words = std::slice::from_raw_parts(buf.as_ptr() as *const u16, u16_len);
    Some(from_wide(words))
}

/// 本地时间，格式 `yyyy-MM-dd HH:mm:ss`。
pub fn now_string() -> String {
    let st = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond
    )
}

/// 本地日期，格式 `yyyyMMdd`。
pub fn now_date_compact() -> String {
    let st = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    format!("{:04}{:02}{:02}", st.wYear, st.wMonth, st.wDay)
}
