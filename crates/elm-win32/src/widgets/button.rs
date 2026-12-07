use crate::widget::Widget;
use crate::widgets::create_child;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

pub(crate) fn create_button_hwnd(parent: HWND, text: &str, bs_style: u32) -> Result<HWND> {
    create_child(parent, w!("BUTTON"), text, WS_TABSTOP.0 | bs_style, 100, 30)
}

pub(crate) fn update_button_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (old_text, new_text) = match (old, new) {
        (Widget::Button { text: old_t, .. }, Widget::Button { text: new_t, .. }) => (old_t, new_t),
        _ => return,
    };
    if old_text != new_text {
        let _ = unsafe { SetWindowTextW(hwnd, &HSTRING::from(new_text)) };
    }
}
