use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use native_windows_gui as nwg;
use windows::core::{w, BOOL, PCSTR, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, RECT};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreatePen, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect,
    GetStockObject, RoundRect, SelectObject, SetBkColor, SetBkMode, SetTextColor, DT_CENTER,
    DT_END_ELLIPSIS, DT_SINGLELINE, DT_VCENTER, HBRUSH, HDC, HGDIOBJ, HOLLOW_BRUSH, PAINTSTRUCT,
    PS_SOLID, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::UI::Controls::SetWindowTheme;
use windows::Win32::UI::Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetClientRect, GetWindow, GetWindowLongW, GetWindowTextLengthW, GetWindowTextW,
    SendMessageW, GWL_STYLE, GW_CHILD, GW_HWNDNEXT, WS_DISABLED, WS_VSCROLL,
};

pub(super) type Rgb = (u8, u8, u8);

pub(super) const RGB_BG: Rgb = (27, 28, 31);
pub(super) const RGB_CARD: Rgb = (38, 40, 44);
const RGB_CARD_BORDER: Rgb = (58, 61, 68);
pub(super) const RGB_TEXT: Rgb = (232, 234, 237);
pub(super) const RGB_SUB: Rgb = (154, 160, 166);
pub(super) const RGB_GREEN: Rgb = (129, 201, 149);
pub(super) const RGB_ORANGE: Rgb = (245, 183, 79);
pub(super) const RGB_RED: Rgb = (242, 139, 130);
pub(super) const RGB_GRAY: Rgb = (154, 160, 166);
const RGB_INPUT_BG: Rgb = (30, 32, 36);
const RGB_INPUT_TEXT: Rgb = (232, 234, 237);

const RGB_PRIMARY: Rgb = (26, 115, 232);
const RGB_PRIMARY_HOVER: Rgb = (45, 130, 245);
const RGB_PRIMARY_PRESS: Rgb = (21, 92, 190);
const RGB_PRIMARY_TEXT: Rgb = (255, 255, 255);
const RGB_SECONDARY: Rgb = (52, 56, 63);
const RGB_SECONDARY_HOVER: Rgb = (66, 71, 80);
const RGB_SECONDARY_PRESS: Rgb = (80, 86, 96);
const RGB_SECONDARY_TEXT: Rgb = (232, 234, 237);
const RGB_DANGER_HOVER: Rgb = (70, 50, 52);
const RGB_DANGER_PRESS: Rgb = (86, 56, 58);
const RGB_DANGER_TEXT: Rgb = (242, 139, 130);

/// 自绘与子类化所用消息号（局部定义以避免与 windows crate 常量命名冲突）。
const WM_PAINT: u32 = 0x000F;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_SETFOCUS: u32 = 0x0007;
const WM_KILLFOCUS: u32 = 0x0008;
const WM_GETFONT: u32 = 0x0031;
const WM_CTLCOLOREDIT: u32 = 0x0133;
const WM_CTLCOLORLISTBOX: u32 = 0x0134;
const WM_CTLCOLORSTATIC: u32 = 0x0138;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_MOUSELEAVE: u32 = 0x02A3;

pub(super) fn colorref(rgb: Rgb) -> COLORREF {
    COLORREF(rgb.0 as u32 | ((rgb.1 as u32) << 8) | ((rgb.2 as u32) << 16))
}

/// 常驻 GDI 资源集合：页面底色、卡片底色与描边、输入框底色。
///
/// 句柄以 `isize` 保存并传给跨线程无关的窗口过程闭包；进程退出前不显式释放。
#[derive(Default)]
pub(super) struct ThemeResources {
    pub(super) bg_brush: isize,
    pub(super) card_brush: isize,
    pub(super) border_pen: isize,
    pub(super) input_brush: isize,
}

impl ThemeResources {
    /// 创建全部 GDI 资源；创建失败时对应句柄为 0，绘制函数按无效果处理。
    pub(super) fn new() -> ThemeResources {
        let mut res = ThemeResources::default();
        unsafe {
            res.bg_brush = CreateSolidBrush(colorref(RGB_BG)).0 as isize;
            res.card_brush = CreateSolidBrush(colorref(RGB_CARD)).0 as isize;
            res.border_pen = CreatePen(PS_SOLID, 1, colorref(RGB_CARD_BORDER)).0 as isize;
            res.input_brush = CreateSolidBrush(colorref(RGB_INPUT_BG)).0 as isize;
        }
        res
    }
}

#[derive(Clone, Copy)]
pub(super) struct LabelStyle {
    pub(super) text: u32,
    pub(super) bg: u32,
}

/// 标签句柄到前景色/背景色的映射；`WM_CTLCOLORSTATIC` 回调时查询。
pub(super) type ColorMap = Rc<RefCell<HashMap<usize, LabelStyle>>>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ButtonKind {
    Primary,
    Secondary,
    Danger,
}

#[derive(Default)]
pub(super) struct ButtonVisual {
    hover: Cell<bool>,
    pressed: Cell<bool>,
    focused: Cell<bool>,
}

/// 记录标签初始前景/背景色，供页面容器的 `WM_CTLCOLORSTATIC` 处理使用。
pub(super) fn record_label(colors: &ColorMap, ctrl: &nwg::Label, text_rgb: Rgb, bg_rgb: Rgb) {
    if let Some(h) = ctrl.handle.hwnd().map(|h| h as usize) {
        colors.borrow_mut().insert(
            h,
            LabelStyle {
                text: colorref(text_rgb).0,
                bg: colorref(bg_rgb).0,
            },
        );
    }
}

/// 更新标签前景色；下一次 `WM_CTLCOLORSTATIC` 生效。
pub(super) fn set_label_color(ui_colors: &ColorMap, ctrl: &nwg::Label, rgb: Rgb) {
    if let Some(h) = ctrl.handle.hwnd().map(|h| h as usize) {
        if let Some(style) = ui_colors.borrow_mut().get_mut(&h) {
            style.text = colorref(rgb).0;
        }
    }
}

unsafe fn proc_address<T: Copy>(
    module: windows::Win32::Foundation::HMODULE,
    ordinal: usize,
) -> Option<T> {
    let p = GetProcAddress(module, PCSTR(ordinal as *const u8))?;
    Some(std::mem::transmute_copy(&p))
}

/// 启用进程级深色外观（uxtheme 序号 135/136），须在创建控件前调用；接口缺失时无效果。
pub(super) fn enable_dark_app_mode() {
    unsafe {
        let Ok(uxtheme) = LoadLibraryW(w!("uxtheme.dll")) else {
            return;
        };
        let set_mode: Option<unsafe extern "system" fn(i32) -> i32> = proc_address(uxtheme, 135);
        if let Some(f) = set_mode {
            f(2); // PreferredAppMode::ForceDark
        }
        let flush: Option<unsafe extern "system" fn()> = proc_address(uxtheme, 136);
        if let Some(f) = flush {
            f();
        }
    }
}

/// 允许指定窗口使用深色主题（uxtheme 序号 133）。
fn allow_dark_mode_for_window(hwnd: HWND) {
    unsafe {
        let Ok(uxtheme) = GetModuleHandleW(w!("uxtheme.dll")) else {
            return;
        };
        let allow: Option<unsafe extern "system" fn(HWND, BOOL) -> BOOL> = proc_address(uxtheme, 133);
        if let Some(f) = allow {
            let _ = f(hwnd, BOOL(1));
        }
    }
}

/// 为编辑框、下拉框与滚动条套用深色主题。
///
/// 多行编辑框的滚动条由控件内部绘制，只有 Explorer 主题能使其变暗；
/// 单行编辑框与下拉框使用 CFD 主题。递归遍历全部子窗口，复杂度 O(控件数)。
///
/// # Safety
/// `parent` 必须为有效窗口句柄。
pub(super) unsafe fn theme_dark_controls(parent: HWND) {
    allow_dark_mode_for_window(parent);
    let mut child = GetWindow(parent, GW_CHILD).unwrap_or_default();
    while !child.is_invalid() {
        let mut name = [0u16; 64];
        let n = GetClassNameW(child, &mut name);
        let class = String::from_utf16_lossy(&name[..n.max(0) as usize]);
        if class.eq_ignore_ascii_case("ComboBox") {
            let _ = SetWindowTheme(child, w!("DarkMode_CFD"), PCWSTR::null());
        } else if class.eq_ignore_ascii_case("Edit") {
            let style = GetWindowLongW(child, GWL_STYLE) as u32;
            let theme = if style & WS_VSCROLL.0 != 0 {
                w!("DarkMode_Explorer")
            } else {
                w!("DarkMode_CFD")
            };
            let _ = SetWindowTheme(child, theme, PCWSTR::null());
        } else if class.eq_ignore_ascii_case("ScrollBar") {
            let _ = SetWindowTheme(child, w!("DarkMode_Explorer"), PCWSTR::null());
        }
        theme_dark_controls(child);
        child = GetWindow(child, GW_HWNDNEXT).unwrap_or_default();
    }
}

/// 设置深色标题栏（Windows 10 2004 及以上；低版本调用被忽略）。
pub(super) fn set_dark_title_bar(hwnd: HWND) {
    unsafe {
        let enabled = BOOL(1);
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &enabled as *const BOOL as *const core::ffi::c_void,
            std::mem::size_of::<BOOL>() as u32,
        );
    }
}

/// 按钮在常态、悬停、按下与文字四种状态下的颜色。
fn button_colors(kind: ButtonKind) -> (Rgb, Rgb, Rgb, Rgb) {
    match kind {
        ButtonKind::Primary => (
            RGB_PRIMARY,
            RGB_PRIMARY_HOVER,
            RGB_PRIMARY_PRESS,
            RGB_PRIMARY_TEXT,
        ),
        ButtonKind::Secondary => (
            RGB_SECONDARY,
            RGB_SECONDARY_HOVER,
            RGB_SECONDARY_PRESS,
            RGB_SECONDARY_TEXT,
        ),
        ButtonKind::Danger => (
            RGB_SECONDARY,
            RGB_DANGER_HOVER,
            RGB_DANGER_PRESS,
            RGB_DANGER_TEXT,
        ),
    }
}

/// 自绘圆角按钮：按交互状态选色并居中绘制文字。
///
/// 先以所在区域底色填满客户区，保证圆角外缘不残留旧像素；
/// 每次重绘创建并销毁临时画刷与画笔，复杂度 O(1)。
///
/// # Safety
/// `hwnd` 必须是有效的按钮窗口且处于 `WM_PAINT` 处理中。
pub(super) unsafe fn paint_button(
    hwnd: HWND,
    kind: ButtonKind,
    bg_rgb: Rgb,
    vis: &ButtonVisual,
    scale: f64,
) {
    let mut ps = PAINTSTRUCT::default();
    let hdc = BeginPaint(hwnd, &mut ps);
    let mut rc = RECT::default();
    if GetClientRect(hwnd, &mut rc).is_err() {
        let _ = EndPaint(hwnd, &ps);
        return;
    }

    let bg = CreateSolidBrush(colorref(bg_rgb));
    FillRect(hdc, &rc, bg);
    let _ = DeleteObject(HGDIOBJ(bg.0));

    let enabled = (GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_DISABLED.0) == 0;
    let (base, hover, press, text_rgb) = button_colors(kind);
    let (fill_rgb, text_rgb) = if !enabled {
        (RGB_SECONDARY, RGB_GRAY)
    } else if vis.pressed.get() {
        (press, text_rgb)
    } else if vis.hover.get() {
        (hover, text_rgb)
    } else {
        (base, text_rgb)
    };

    let radius = ((8.0 * scale).round() as i32 * 2).max(2);
    let brush = CreateSolidBrush(colorref(fill_rgb));
    let pen = CreatePen(PS_SOLID, 1, colorref(fill_rgb));
    let old_brush = SelectObject(hdc, HGDIOBJ(brush.0));
    let old_pen = SelectObject(hdc, HGDIOBJ(pen.0));
    let _ = RoundRect(hdc, rc.left, rc.top, rc.right, rc.bottom, radius, radius);
    SelectObject(hdc, old_pen);
    SelectObject(hdc, old_brush);
    let _ = DeleteObject(HGDIOBJ(brush.0));
    let _ = DeleteObject(HGDIOBJ(pen.0));

    if vis.focused.get() && enabled {
        let ring_rgb = match kind {
            ButtonKind::Primary => (255, 255, 255),
            _ => RGB_SUB,
        };
        let ring_width = (2.0 * scale).round().max(1.0) as i32;
        let ring_pen = CreatePen(PS_SOLID, ring_width, colorref(ring_rgb));
        let hollow = HGDIOBJ(GetStockObject(HOLLOW_BRUSH).0);
        let old_b = SelectObject(hdc, hollow);
        let old_p = SelectObject(hdc, HGDIOBJ(ring_pen.0));
        let inset = ring_width.max(2);
        let inner_radius = (radius - inset * 2).max(2);
        let _ = RoundRect(
            hdc,
            rc.left + inset,
            rc.top + inset,
            rc.right - inset,
            rc.bottom - inset,
            inner_radius,
            inner_radius,
        );
        SelectObject(hdc, old_p);
        SelectObject(hdc, old_b);
        let _ = DeleteObject(HGDIOBJ(ring_pen.0));
    }

    let len = GetWindowTextLengthW(hwnd);
    if len > 0 {
        let mut buf = vec![0u16; len as usize + 1];
        let n = GetWindowTextW(hwnd, &mut buf);
        if n > 0 {
            let font = SendMessageW(hwnd, WM_GETFONT, None, None).0 as *mut core::ffi::c_void;
            let old_font = if !font.is_null() {
                SelectObject(hdc, HGDIOBJ(font))
            } else {
                HGDIOBJ::default()
            };
            SetBkMode(hdc, TRANSPARENT);
            SetTextColor(hdc, colorref(text_rgb));
            let mut trc = rc;
            trc.left += (8.0 * scale) as i32;
            trc.right -= (8.0 * scale) as i32;
            let _ = DrawTextW(
                hdc,
                &mut buf[..n as usize],
                &mut trc,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            if !old_font.is_invalid() {
                SelectObject(hdc, old_font);
            }
        }
    }
    let _ = EndPaint(hwnd, &ps);
}

/// 子类化按钮：接管绘制并跟踪悬停、按下与焦点状态。
///
/// `WM_LBUTTONDOWN/UP` 返回 `None` 以保留按钮自身的点击与 `BN_CLICKED` 语义。
/// 子类化 ID 使用 0x20100；NWG 内部使用的 ID 均不大于 0xFFFF，二者不冲突。
pub(super) fn bind_button_style(btn: &nwg::Button, kind: ButtonKind, bg_rgb: Rgb, scale: f64) {
    let vis = Rc::new(ButtonVisual::default());
    let vis2 = vis.clone();
    let _ = nwg::bind_raw_event_handler(&btn.handle, 0x20100, move |hwnd, msg, _w, _l| {
        let hwnd_w = HWND(hwnd as *mut core::ffi::c_void);
        match msg {
            WM_PAINT => {
                unsafe { paint_button(hwnd_w, kind, bg_rgb, &vis2, scale) };
                Some(0)
            }
            WM_ERASEBKGND => Some(1),
            WM_MOUSEMOVE => {
                if !vis2.hover.get() {
                    vis2.hover.set(true);
                    unsafe {
                        let mut tme = TRACKMOUSEEVENT {
                            cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: hwnd_w,
                            dwHoverTime: 0,
                        };
                        let _ = TrackMouseEvent(&mut tme);
                        let _ = windows::Win32::Graphics::Gdi::InvalidateRect(Some(hwnd_w), None, false);
                    }
                }
                None
            }
            WM_MOUSELEAVE => {
                vis2.hover.set(false);
                vis2.pressed.set(false);
                unsafe {
                    let _ = windows::Win32::Graphics::Gdi::InvalidateRect(Some(hwnd_w), None, false);
                }
                None
            }
            WM_LBUTTONDOWN => {
                vis2.pressed.set(true);
                unsafe {
                    let _ = windows::Win32::Graphics::Gdi::InvalidateRect(Some(hwnd_w), None, false);
                }
                None
            }
            WM_LBUTTONUP => {
                vis2.pressed.set(false);
                unsafe {
                    let _ = windows::Win32::Graphics::Gdi::InvalidateRect(Some(hwnd_w), None, false);
                }
                None
            }
            WM_SETFOCUS => {
                vis2.focused.set(true);
                unsafe {
                    let _ = windows::Win32::Graphics::Gdi::InvalidateRect(Some(hwnd_w), None, false);
                }
                None
            }
            WM_KILLFOCUS => {
                vis2.focused.set(false);
                vis2.pressed.set(false);
                unsafe {
                    let _ = windows::Win32::Graphics::Gdi::InvalidateRect(Some(hwnd_w), None, false);
                }
                None
            }
            _ => None,
        }
    });
}

/// 为页面容器接管背景绘制、静态标签颜色与输入控件颜色。
///
/// `cards` 中每个矩形为逻辑像素的 `[left, top, right, bottom]`，按缩放因子换算后
/// 以圆角矩形绘制并描边；标签颜色从 `colors` 查询，未登记的标签回退到页面默认配色。
/// 子类化 ID 为 0x20000。
pub(super) fn bind_page_theme(
    page: &nwg::Frame,
    colors: &ColorMap,
    cards: Vec<[i32; 4]>,
    resources: &ThemeResources,
    scale: f64,
    text_rgb: Rgb,
    bg_rgb: Rgb,
) {
    let colors = colors.clone();
    let text_default = colorref(text_rgb).0;
    let bg_default = colorref(bg_rgb).0;
    let card_bg = colorref(RGB_CARD).0;
    let bg_brush = resources.bg_brush;
    let card_brush = resources.card_brush;
    let border_pen = resources.border_pen;
    let input_brush = resources.input_brush;
    let _ = nwg::bind_raw_event_handler(&page.handle, 0x20000, move |hwnd, msg, w, l| unsafe {
        if msg == WM_ERASEBKGND {
            let hdc = HDC(w as *mut core::ffi::c_void);
            let mut rc = RECT::default();
            if GetClientRect(HWND(hwnd as *mut core::ffi::c_void), &mut rc).is_ok() {
                let _ = FillRect(hdc, &rc, HBRUSH(bg_brush as *mut core::ffi::c_void));
                let radius = ((10.0 * scale).round() as i32 * 2).max(2);
                for card in &cards {
                    let r = RECT {
                        left: (card[0] as f64 * scale).round() as i32,
                        top: (card[1] as f64 * scale).round() as i32,
                        right: (card[2] as f64 * scale).round() as i32,
                        bottom: (card[3] as f64 * scale).round() as i32,
                    };
                    let old_brush = SelectObject(hdc, HGDIOBJ(card_brush as *mut core::ffi::c_void));
                    let old_pen = SelectObject(hdc, HGDIOBJ(border_pen as *mut core::ffi::c_void));
                    let _ = RoundRect(hdc, r.left, r.top, r.right, r.bottom, radius, radius);
                    SelectObject(hdc, old_pen);
                    SelectObject(hdc, old_brush);
                }
            }
            return Some(1);
        }
        if msg == WM_CTLCOLORSTATIC {
            let hdc = HDC(w as *mut core::ffi::c_void);
            let child = l as usize;
            let style = colors.borrow().get(&child).copied().unwrap_or(LabelStyle {
                text: text_default,
                bg: bg_default,
            });
            let _ = SetTextColor(hdc, COLORREF(style.text));
            let _ = SetBkColor(hdc, COLORREF(style.bg));
            let _ = SetBkMode(hdc, TRANSPARENT);
            let brush = if style.bg == card_bg { card_brush } else { bg_brush };
            return Some(brush);
        }
        if msg == WM_CTLCOLOREDIT || msg == WM_CTLCOLORLISTBOX {
            let hdc = HDC(w as *mut core::ffi::c_void);
            let _ = SetTextColor(hdc, colorref(RGB_INPUT_TEXT));
            let _ = SetBkColor(hdc, colorref(RGB_INPUT_BG));
            return Some(input_brush);
        }
        None
    });
}
