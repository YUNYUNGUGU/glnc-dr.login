use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpStream, ToSocketAddrs};
use std::time::Duration;

use windows::Win32::NetworkManagement::IpHelper::{
    GetAdaptersAddresses, GetBestInterface, GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER,
    GAA_FLAG_SKIP_MULTICAST, IP_ADAPTER_ADDRESSES_LH,
};
use windows::Win32::Networking::WinSock::{AF_INET, SOCKADDR_IN};

use crate::config::Config;
use crate::paths;
use crate::shell;
use crate::winutil::{contains_ignore_case, from_wide_ptr};

#[derive(Clone, Debug)]
pub struct PingOutcome {
    pub ok: bool,
    pub rtt_ms: i32,
    pub detail: String,
}

impl Default for PingOutcome {
    fn default() -> Self {
        PingOutcome {
            ok: false,
            rtt_ms: -1,
            detail: String::new(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct NicInfo {
    pub name: String,
    pub ip: String,
    pub mac: String,
    pub index: u32,
}

#[derive(Clone, Debug, Default)]
pub struct AuthOutcome {
    pub ok: bool,
    pub raw: String,
}

/// 使用系统 ping 探测主机，可指定源地址；返回是否成功、往返毫秒数与失败原因。
pub fn ping(host: &str, timeout_ms: i32, source_ip: Option<&str>) -> PingOutcome {
    let mut outcome = PingOutcome::default();
    if host.is_empty() {
        outcome.detail = "目标地址为空".to_string();
        return outcome;
    }

    let mut arguments = format!("-n 1 -w {}", timeout_ms);
    if let Some(ip) = source_ip {
        if !ip.is_empty() {
            arguments.push_str(&format!(" -S {}", ip));
        }
    }
    arguments.push(' ');
    arguments.push_str(host);

    let (executed, output, _code) = shell::run("ping.exe", &arguments, (timeout_ms + 5000) as u64);
    if !executed {
        outcome.detail = "无法执行 ping 命令".to_string();
        return outcome;
    }

    outcome.ok = has_ttl(&output);
    if outcome.ok {
        if let Some(rtt) = parse_ms(&output) {
            outcome.rtt_ms = rtt;
        }
        outcome.detail = "成功".to_string();
    } else {
        outcome.detail = summarize_ping_failure(&output).to_string();
    }
    outcome
}

/// 输出中是否存在形如 `TTL=` 或 `TTL ` 后跟数字的片段。
fn has_ttl(output: &str) -> bool {
    let lower = output.to_lowercase();
    let bytes = lower.as_bytes();
    let mut i = 0;
    while let Some(pos) = lower[i..].find("ttl") {
        let mut j = i + pos + 3;
        while j < bytes.len() && (bytes[j] == b'=' || bytes[j] == b' ' || bytes[j] == b'\t') {
            j += 1;
        }
        if j < bytes.len() && bytes[j].is_ascii_digit() {
            return true;
        }
        i = i + pos + 3;
    }
    false
}

/// 从输出中解析第一个 `<数字>ms` 作为往返时间。
fn parse_ms(output: &str) -> Option<i32> {
    let bytes = output.as_bytes();
    let mut i = 0;
    while let Some(pos) = output[i..].find("ms") {
        let pos = i + pos;
        let mut j = pos;
        while j > 0 && (bytes[j - 1] == b' ' || bytes[j - 1] == b'\t') {
            j -= 1;
        }
        let end_digits = j;
        while j > 0 && bytes[j - 1].is_ascii_digit() {
            j -= 1;
        }
        if j < end_digits {
            if let Ok(value) = output[j..end_digits].parse::<i32>() {
                return Some(value);
            }
        }
        i = pos + 2;
    }
    None
}

/// 将 ping 失败输出归类为固定的中文原因。
fn summarize_ping_failure(output: &str) -> &'static str {
    if output.is_empty() {
        return "无响应";
    }
    if output.contains("无法访问目标主机") {
        return "无法访问目标主机";
    }
    if output.contains("请求超时") {
        return "请求超时";
    }
    if output.contains("一般故障") {
        return "一般故障";
    }
    if output.contains("传输失败") {
        return "传输失败";
    }
    if output.contains("找不到主机") {
        return "无法解析主机名";
    }
    "无响应"
}

/// 枚举处于连接状态的物理 IPv4 网卡；跳过回环、隧道与 169.254 链路本地地址。
pub fn candidate_nics() -> Vec<NicInfo> {
    let mut result: Vec<NicInfo> = Vec::new();
    unsafe {
        let flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER;
        let mut size: u32 = 16384;
        let mut buf: Vec<u8> = Vec::new();
        loop {
            buf.resize(size as usize, 0);
            let res = GetAdaptersAddresses(
                AF_INET.0 as u32,
                flags,
                None,
                Some(buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH),
                &mut size,
            );
            if res == 0 {
                break;
            }
            // ERROR_BUFFER_OVERFLOW：按系统返回的所需大小重新分配
            if res == 111 && size > 0 {
                continue;
            }
            return result;
        }

        let mut adapter = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
        while !adapter.is_null() {
            let a = &*adapter;
            let if_type = a.IfType;
            let oper_status = a.OperStatus.0;
            if if_type == 24 || oper_status != 1 {
                adapter = a.Next;
                continue;
            }

            let mac_len = (a.PhysicalAddressLength as usize).min(8);
            let mut mac = String::new();
            for i in 0..mac_len {
                mac.push_str(&format!("{:02x}", a.PhysicalAddress[i]));
            }
            let name = from_wide_ptr(a.FriendlyName.0);
            let if_index = a.Anonymous1.Anonymous.IfIndex;

            let mut unicast = a.FirstUnicastAddress;
            while !unicast.is_null() {
                let u = &*unicast;
                let sa = u.Address.lpSockaddr;
                if !sa.is_null()
                    && (u.Address.iSockaddrLength as usize) >= std::mem::size_of::<SOCKADDR_IN>()
                {
                    let sin = &*(sa as *const SOCKADDR_IN);
                    if sin.sin_family == AF_INET {
                        let octets = sin.sin_addr.S_un.S_addr.to_ne_bytes();
                        let ip = format!("{}.{}.{}.{}", octets[0], octets[1], octets[2], octets[3]);
                        if !ip.starts_with("169.254.") && !name.is_empty() {
                            result.push(NicInfo {
                                name: name.clone(),
                                ip,
                                mac: mac.clone(),
                                index: if_index,
                            });
                        }
                    }
                }
                unicast = u.Next;
            }
            adapter = a.Next;
        }
    }
    result
}

/// 查询到达目标地址的最佳接口索引；解析失败或无路由时返回 0。
fn best_interface_index(gateway: &str) -> u32 {
    let ip: Ipv4Addr = match gateway.parse() {
        Ok(v) => v,
        Err(_) => return 0,
    };
    unsafe {
        let mut index: u32 = 0;
        let dest = u32::from_ne_bytes(ip.octets());
        if GetBestInterface(dest, &mut index) != 0 {
            return 0;
        }
        index
    }
}

/// 查找能够到达网关的网卡。
///
/// 最佳接口优先，其余按枚举顺序逐个以源地址 ping 网关验证；
/// 跳过无 MAC 的网卡（无法构造认证请求）。最坏复杂度 O(网卡数 × ping 超时)。
pub fn find_gateway_nic(gateway: &str, timeout_ms: i32) -> Option<NicInfo> {
    let candidates = candidate_nics();
    if candidates.is_empty() {
        return None;
    }

    let best_index = best_interface_index(gateway);
    let mut ordered: Vec<NicInfo> = Vec::new();
    for nic in &candidates {
        if nic.index == best_index {
            ordered.push(nic.clone());
        }
    }
    for nic in &candidates {
        if nic.index != best_index {
            ordered.push(nic.clone());
        }
    }

    for nic in ordered {
        if nic.mac.is_empty() {
            continue;
        }
        let outcome = ping(gateway, timeout_ms, Some(&nic.ip));
        if outcome.ok {
            return Some(nic);
        }
    }
    None
}

/// 提交认证请求并按返回正文判定是否成功。
pub fn login(config: &Config, nic: &NicInfo) -> AuthOutcome {
    let mut outcome = send_portal_request(&build_login_url(config, nic), config);
    outcome.ok = is_auth_success(&outcome.raw);
    outcome
}

/// 提交注销请求并按返回正文判定是否成功。
pub fn logout(config: &Config, nic: &NicInfo) -> AuthOutcome {
    let mut outcome = send_portal_request(&build_logout_url(config, nic), config);
    outcome.ok = is_logout_success(&outcome.raw);
    outcome
}

/// 等价于 .NET `Uri.EscapeDataString` 的转义：仅保留 RFC 3986 非保留字符。
pub fn escape_data(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for &b in value.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

/// 构造登录地址；空 `portal_path` 回退到默认路径。
pub fn build_login_url(config: &Config, nic: &NicInfo) -> String {
    let mut url = String::new();
    url.push_str(&format!("http://{}:{}", config.gateway, config.portal_port));
    url.push_str(if config.portal_path.is_empty() {
        "/eportal/portal/login"
    } else {
        &config.portal_path
    });
    url.push_str("?callback=");
    url.push_str(&escape_data(&config.callback));
    url.push_str(&format!("&login_method={}", config.login_method));
    url.push_str("&user_account=");
    url.push_str(&escape_data(&format!("{}{}", config.account, config.account_suffix)));
    url.push_str("&user_password=");
    url.push_str(&escape_data(&config.password));
    url.push_str("&wlan_user_ip=");
    url.push_str(&escape_data(&nic.ip));
    url.push_str("&wlan_user_ipv6=");
    url.push_str("&wlan_user_mac=");
    url.push_str(&escape_data(&nic.mac));
    url.push_str("&wlan_ac_ip=");
    url.push_str(&escape_data(&config.wlan_ac_ip));
    url.push_str("&wlan_ac_name=");
    url.push_str(&escape_data(&config.wlan_ac_name));
    url.push_str("&jsVersion=");
    url.push_str(&escape_data(&config.js_version));
    url.push_str("&terminal_type=1&lang=zh-cn&v=");
    url.push_str(&escape_data(&config.portal_v));
    url
}

/// 构造注销地址；空 `logout_path` 回退到默认路径。
pub fn build_logout_url(config: &Config, nic: &NicInfo) -> String {
    let mut url = String::new();
    url.push_str(&format!("http://{}:{}", config.gateway, config.portal_port));
    url.push_str(if config.logout_path.is_empty() {
        "/eportal/portal/logout"
    } else {
        &config.logout_path
    });
    url.push_str("?callback=");
    url.push_str(&escape_data(&config.logout_callback));
    url.push_str(&format!("&login_method={}", config.login_method));
    url.push_str("&user_account=");
    url.push_str(&escape_data(&format!("{}{}", config.account, config.account_suffix)));
    url.push_str("&user_password=");
    url.push_str(&escape_data(&config.password));
    url.push_str(&format!("&ac_logout={}", config.ac_logout));
    url.push_str(&format!("&register_mode={}", config.register_mode));
    url.push_str("&wlan_user_ip=");
    url.push_str(&escape_data(&nic.ip));
    url.push_str("&wlan_user_ipv6=");
    url.push_str(&format!("&wlan_vlan_id={}", config.vlan_id));
    url.push_str("&wlan_user_mac=");
    url.push_str(&escape_data(&nic.mac));
    url.push_str("&wlan_ac_ip=");
    url.push_str(&escape_data(&config.wlan_ac_ip));
    url.push_str("&wlan_ac_name=");
    url.push_str(&escape_data(&config.wlan_ac_name));
    url.push_str("&jsVersion=");
    url.push_str(&escape_data(&config.js_version));
    url.push_str("&v=");
    url.push_str(&escape_data(&config.portal_v));
    url.push_str("&lang=zh");
    url
}

/// 门户请求超时：探测超时在允许区间内时复用，否则回退到固定 HTTP 超时。
pub fn request_timeout_ms(config: &Config) -> u32 {
    if config.probe_timeout_ms >= paths::TIMEOUT_MIN_MS
        && config.probe_timeout_ms <= paths::TIMEOUT_MAX_MS
    {
        return config.probe_timeout_ms as u32;
    }
    paths::HTTP_TIMEOUT_MS
}

/// 发送 GET 请求并读取响应正文；连接/读写超时均为 `request_timeout_ms`。
fn send_portal_request(url: &str, config: &Config) -> AuthOutcome {
    let mut outcome = AuthOutcome {
        ok: false,
        raw: String::new(),
    };

    let rest = match url.strip_prefix("http://") {
        Some(r) => r,
        None => {
            outcome.raw = "请求失败：地址格式无效".to_string();
            return outcome;
        }
    };
    let (host_port, path_query) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    let (host, port) = match host_port.rfind(':') {
        Some(idx) => (
            &host_port[..idx],
            host_port[idx + 1..].parse::<u16>().unwrap_or(80),
        ),
        None => (host_port, 80),
    };

    let timeout = Duration::from_millis(request_timeout_ms(config) as u64);

    let addr = match (host, port).to_socket_addrs().ok().and_then(|mut it| it.next()) {
        Some(a) => a,
        None => {
            outcome.raw = format!("请求失败：无法解析主机 {}", host);
            return outcome;
        }
    };

    let mut stream = match TcpStream::connect_timeout(&addr, timeout) {
        Ok(s) => s,
        Err(e) => {
            outcome.raw = format!("请求失败：{}", e);
            return outcome;
        }
    };
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));

    let request = format!(
        "GET {} HTTP/1.1\r\nHost: {}\r\nUser-Agent: Mozilla/5.0\r\nReferer: http://{}/eportal/\r\nAccept: */*\r\nConnection: close\r\n\r\n",
        path_query, host_port, host_port
    );
    if let Err(e) = stream.write_all(request.as_bytes()) {
        outcome.raw = format!("请求失败：{}", e);
        return outcome;
    }

    let mut response: Vec<u8> = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => response.extend_from_slice(&buf[..n]),
            Err(e) => {
                // 已有部分响应时按截断处理，交给调用方判定
                if response.is_empty() {
                    outcome.raw = format!("请求失败：{}", e);
                    return outcome;
                }
                break;
            }
        }
    }

    let split = find_bytes(&response, b"\r\n\r\n");
    let (header_bytes, body_bytes) = match split {
        Some(idx) => (&response[..idx], &response[idx + 4..]),
        None => (&response[..], &[][..]),
    };
    let header_text = String::from_utf8_lossy(header_bytes).to_string();

    let mut chunked = false;
    let mut content_length: Option<usize> = None;
    for (i, line) in header_text.split("\r\n").enumerate() {
        if i == 0 {
            continue;
        }
        if let Some((name, value)) = line.split_once(':') {
            let name_lower = name.trim().to_ascii_lowercase();
            let value = value.trim();
            if name_lower == "transfer-encoding" && value.to_ascii_lowercase().contains("chunked") {
                chunked = true;
            } else if name_lower == "content-length" {
                content_length = value.parse::<usize>().ok();
            }
        }
    }

    let body: Vec<u8> = if chunked {
        dechunk(body_bytes)
    } else if let Some(len) = content_length {
        let take = len.min(body_bytes.len());
        body_bytes[..take].to_vec()
    } else {
        body_bytes.to_vec()
    };

    outcome.raw = String::from_utf8_lossy(&body).to_string();
    outcome
}

/// 字节子串查找，复杂度 O(n·m)。
fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// 解码 HTTP chunked 正文；遇到非法块长度或结束块即停止。
fn dechunk(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < data.len() {
        let line_end = match find_bytes(&data[pos..], b"\r\n") {
            Some(i) => pos + i,
            None => break,
        };
        let size_text = String::from_utf8_lossy(&data[pos..line_end]);
        let size_text = size_text.split(';').next().unwrap_or("").trim();
        let size = match usize::from_str_radix(size_text, 16) {
            Ok(s) => s,
            Err(_) => break,
        };
        if size == 0 {
            break;
        }
        let start = line_end + 2;
        let end = (start + size).min(data.len());
        out.extend_from_slice(&data[start..end]);
        pos = (end + 2).min(data.len());
    }
    out
}

/// 正文中是否存在 `"result" : 1` 形式的 JSON 字段（容忍任意空白）。
fn has_result_1(raw: &str) -> bool {
    let bytes = raw.as_bytes();
    let mut i = 0;
    while let Some(pos) = raw[i..].find("\"result\"") {
        let mut j = i + pos + 8;
        while j < bytes.len() && bytes[j].is_ascii_whitespace() {
            j += 1;
        }
        if j < bytes.len() && bytes[j] == b':' {
            j += 1;
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'1' {
                return true;
            }
        }
        i = i + pos + 8;
    }
    false
}

/// 判定注销是否成功：`result=1`、`success`、注销/未登录类提示均视为成功。
pub fn is_logout_success(raw: &str) -> bool {
    if raw.is_empty() {
        return false;
    }
    if has_result_1(raw) || contains_ignore_case(raw, "result=1") {
        return true;
    }
    if contains_ignore_case(raw, "success") || contains_ignore_case(raw, "not login") {
        return true;
    }
    raw.contains("注销成功")
        || raw.contains("已注销")
        || raw.contains("未登录")
        || raw.contains("尚未登录")
}

/// 判定认证是否成功：`result=1`、`success`、认证成功/已在线/重复登录均视为成功。
pub fn is_auth_success(raw: &str) -> bool {
    if raw.is_empty() {
        return false;
    }
    if has_result_1(raw) || contains_ignore_case(raw, "result=1") {
        return true;
    }
    if contains_ignore_case(raw, "success") {
        return true;
    }
    raw.contains("认证成功") || raw.contains("已经在线") || raw.contains("已在线") || raw.contains("重复登录")
}

/// 校验探测地址：IPv4 点分十进制或至少两段、末段为字母的合法域名；
/// 形似 IPv4 的非法输入（如 999.1.1.1）按域名规则同样拒绝。
pub fn is_valid_host(value: &str) -> bool {
    if value.is_empty() || value.len() > 253 {
        return false;
    }
    if value.parse::<Ipv4Addr>().is_ok() {
        return true;
    }
    let labels: Vec<&str> = value.split('.').collect();
    if labels.len() < 2 {
        return false;
    }
    for label in &labels {
        if label.is_empty() || label.len() > 63 {
            return false;
        }
        let bytes = label.as_bytes();
        if !bytes.iter().all(|b| b.is_ascii_alphanumeric() || *b == b'-') {
            return false;
        }
        if bytes[0] == b'-' || bytes[bytes.len() - 1] == b'-' {
            return false;
        }
    }
    let tld = labels[labels.len() - 1];
    tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_config() -> Config {
        let mut c = Config::default();
        c.account = "20230001".to_string();
        c.password = "P@ss".to_string();
        c
    }

    fn sample_nic() -> NicInfo {
        NicInfo {
            name: "WLAN".to_string(),
            ip: "10.155.1.20".to_string(),
            mac: "64bc58858a5e".to_string(),
            index: 1,
        }
    }

    #[test]
    fn logout_url_matches_reference() {
        let config = sample_config();
        let nic = sample_nic();
        let logout_url = build_logout_url(&config, &nic);
        assert!(logout_url.contains("/eportal/portal/logout"));
        assert!(logout_url.contains("callback=dr1002"));
        assert!(logout_url.contains("ac_logout=0") && logout_url.contains("register_mode=0") && logout_url.contains("wlan_vlan_id=1"));
        assert!(logout_url.contains("wlan_user_ip=10.155.1.20") && logout_url.contains("wlan_user_mac=64bc58858a5e"));
        assert!(logout_url.ends_with("&lang=zh"));
        assert!(logout_url.contains("user_password=P%40ss&ac_logout=0&register_mode=0&wlan_user_ip="));

        let login_url = build_login_url(&config, &nic);
        assert!(login_url.contains("/portal/login"));
        assert!(login_url.contains("callback=dr1003"));
        assert!(!login_url.contains("ac_logout"));
        assert!(login_url.contains("user_account=20230001&"));
        assert!(login_url.contains("user_password=P%40ss&"));
    }

    #[test]
    fn auth_judgement() {
        assert!(is_logout_success("{\"result\":1,\"msg\":null}"));
        assert!(is_logout_success("{\"result\":5,\"msg\":\"user not login\"}"));
        assert!(!is_logout_success("{\"result\":3,\"msg\":\"error\"}"));
        assert!(is_auth_success("{\"result\":1,\"msg\":\"认证成功\"}"));
        assert!(!is_auth_success("{\"result\":0,\"msg\":\"密码错误\"}"));
    }

    #[test]
    fn host_validation() {
        assert!(is_valid_host("223.6.6.6"));
        assert!(is_valid_host("www.baidu.com"));
        assert!(!is_valid_host("999.1.1.1"));
        assert!(!is_valid_host("abc"));
    }

    #[test]
    fn timeout_config() {
        let c = Config::default();
        assert_eq!(request_timeout_ms(&c), 3000);
        let mut c2 = Config::default();
        c2.probe_timeout_ms = 999999;
        assert_eq!(request_timeout_ms(&c2), paths::HTTP_TIMEOUT_MS);
    }

    #[test]
    fn isp_suffix_in_login_url() {
        let mut config = sample_config();
        config.account_suffix = crate::isp::suffix(2).to_string();
        let url = build_login_url(&config, &sample_nic());
        assert!(url.contains("user_account=20230001%40telecom&"));
    }

    #[test]
    fn ping_loopback_and_enumerate_nics() {
        let local = ping("127.0.0.1", 3000, None);
        assert!(local.ok, "ping loopback failed: {}", local.detail);
        assert!(local.rtt_ms >= 0);
        let nics = candidate_nics();
        for n in &nics {
            println!("nic: {} {} {} idx={}", n.ip, n.mac, n.name, n.index);
        }
    }
}
