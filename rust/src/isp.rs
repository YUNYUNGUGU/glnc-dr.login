const CAMPUS: i32 = 0;

const SUFFIXES: [&str; 5] = ["", "@cmcc", "@telecom", "@unicom", "@sarft"];

/// 返回序号对应的账号后缀；越界序号回退为空串。
pub fn suffix(index: i32) -> &'static str {
    if index < 0 || index as usize >= SUFFIXES.len() {
        return SUFFIXES[CAMPUS as usize];
    }
    SUFFIXES[index as usize]
}

/// 由已保存的后缀反查序号，忽略大小写与首尾空白；未匹配时返回校园网序号。
pub fn index_of_suffix(suffix_text: &str) -> i32 {
    if suffix_text.is_empty() {
        return CAMPUS;
    }
    let text = suffix_text.trim();
    for (i, item) in SUFFIXES.iter().enumerate() {
        if item.eq_ignore_ascii_case(text) {
            return i as i32;
        }
    }
    CAMPUS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mapping_matches_reference() {
        assert_eq!(suffix(0), "");
        assert_eq!(suffix(1), "@cmcc");
        assert_eq!(suffix(2), "@telecom");
        assert_eq!(suffix(3), "@unicom");
        assert_eq!(suffix(4), "@sarft");
        assert_eq!(index_of_suffix(""), CAMPUS);
        assert_eq!(index_of_suffix("@Telecom"), 2);
        assert_eq!(index_of_suffix("  @cmcc  "), 1);
        assert_eq!(index_of_suffix("@other"), CAMPUS);
        assert_eq!(suffix(9), "");
    }
}
