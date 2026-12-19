use windows::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, IDYES, MB_ICONERROR, MB_ICONINFORMATION, MB_ICONQUESTION, MB_OK, MB_TOPMOST,
    MB_YESNO, MESSAGEBOX_STYLE,
};

use crate::paths;
use crate::winutil::{pcwstr, to_wide};

/// 显示消息框并返回按钮结果。
fn show(text: &str, flags: MESSAGEBOX_STYLE) -> i32 {
    let text_w = to_wide(text);
    let title_w = to_wide(paths::DISPLAY_NAME);
    unsafe { MessageBoxW(None, pcwstr(&text_w), pcwstr(&title_w), flags).0 }
}

/// 信息提示框。
pub fn info(text: &str) {
    let _ = show(text, MB_OK | MB_ICONINFORMATION | MB_TOPMOST);
}

/// 错误提示框。
pub fn error(text: &str) {
    let _ = show(text, MB_OK | MB_ICONERROR | MB_TOPMOST);
}

/// 是否确认框，默认按钮为“是”；返回 `true` 表示用户确认。
pub fn confirm(text: &str) -> bool {
    show(text, MB_YESNO | MB_ICONQUESTION | MB_TOPMOST) == IDYES.0
}
