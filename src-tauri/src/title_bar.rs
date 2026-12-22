//! Colors of the native Windows title bar. With glass on it shows the window material (Acrylic),
//! which runs on into the page; with glass off it takes the theme's solid toolbar color.

use tauri::WebviewWindow;

/// `#rrggbb` or `#rrggbbaa` (alpha ignored: title bars are opaque) to a Win32 `COLORREF` (`0x00bbggrr`).
#[cfg_attr(not(windows), allow(dead_code))]
fn colorref(hex: &str) -> Option<u32> {
    let digits = hex.strip_prefix('#')?;
    if !matches!(digits.len(), 6 | 8) || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let rgb = u32::from_str_radix(&digits[..6], 16).ok()?;
    Some((rgb & 0xff) << 16 | (rgb & 0xff00) | rgb >> 16)
}

/// `DWMWA_COLOR_DEFAULT`: the system draws the title bar, letting the window material through.
const SYSTEM_DEFAULT: u32 = 0xffff_ffff;

/// `COLORREF` for an optional color: none restores the system default, an invalid one is an error.
#[cfg_attr(not(windows), allow(dead_code))]
fn title_bar_color(hex: Option<&str>) -> Option<u32> {
    hex.map_or(Some(SYSTEM_DEFAULT), colorref)
}

/// Paints the calling window's title bar, or restores the system colors when they are omitted.
/// Does nothing outside Windows 11 or for invalid colors.
#[tauri::command]
pub fn set_title_bar_colors(window: WebviewWindow, background: Option<String>, text: Option<String>) {
    #[cfg(windows)]
    if let (Some(background), Some(text), Ok(hwnd)) =
        (title_bar_color(background.as_deref()), title_bar_color(text.as_deref()), window.hwnd())
    {
        use windows::Win32::Graphics::Dwm::{DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DwmSetWindowAttribute};
        for (attribute, color) in [(DWMWA_CAPTION_COLOR, background), (DWMWA_TEXT_COLOR, text)] {
            // SAFETY: `hwnd` is a live window of this process and `color` outlives the call, with its exact size.
            // Windows 10 rejects these attributes; the title bar then keeps its default colors.
            let _ = unsafe {
                DwmSetWindowAttribute(hwnd, attribute, (&raw const color).cast(), size_of::<u32>() as u32)
            };
        }
    }
    #[cfg(not(windows))]
    let _ = (window, background, text);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_become_colorrefs_in_bgr_order() {
        assert_eq!(colorref("#112233"), Some(0x0033_2211));
        assert_eq!(colorref("#fbf9f4cc"), Some(0x00f4_f9fb));
    }

    #[test]
    fn omitted_colors_restore_the_system_title_bar() {
        assert_eq!(title_bar_color(None), Some(0xffff_ffff));
        assert_eq!(title_bar_color(Some("#112233")), Some(0x0033_2211));
        assert_eq!(title_bar_color(Some("red")), None);
    }

    #[test]
    fn invalid_colors_are_rejected() {
        for value in ["", "112233", "#123", "#11223g", "#1122334", "#+12233", "#ñandú"] {
            assert_eq!(colorref(value), None, "{value}");
        }
    }
}
