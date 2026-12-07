use crate::widget::Widget;
use crate::widgets::create_child;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

pub(crate) fn create_edit_hwnd(parent: HWND, text: &str, edit_style: u32) -> Result<HWND> {
    let mut style = WS_TABSTOP.0 | WS_BORDER.0 | edit_style;
    if edit_style & 0x0004 != 0 {
        style |= WS_VSCROLL.0 | ES_WANTRETURN as u32 | ES_AUTOVSCROLL as u32;
    }
    create_child(parent, w!("EDIT"), text, style, 100, 24)
}

pub(crate) fn get_edit_text(hwnd: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(hwnd) as usize;
        if len == 0 {
            return String::new();
        }
        let mut buf = vec![0u16; len + 1];
        GetWindowTextW(hwnd, &mut buf);
        String::from_utf16_lossy(&buf[..len])
    }
}

pub(crate) fn update_edit_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (old_text, new_text) = match (old, new) {
        (Widget::TextEdit { text: old_t, .. }, Widget::TextEdit { text: new_t, .. }) => {
            (old_t, new_t)
        }
        _ => return,
    };
    if old_text != new_text && get_edit_text(hwnd) != *new_text {
        let _ = unsafe { SetWindowTextW(hwnd, &HSTRING::from(new_text)) };
    }
}
