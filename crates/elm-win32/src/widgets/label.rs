use crate::widget::Widget;
use crate::widgets::create_child;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::InvalidateRect;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

pub(crate) fn create_label_hwnd(parent: HWND, text: &str) -> Result<HWND> {
    create_child(parent, w!("STATIC"), text, 0, 100, 20)
}

pub(crate) fn update_label_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (old_text, new_text) = match (old, new) {
        (Widget::Label { text: old_t, .. }, Widget::Label { text: new_t, .. }) => (old_t, new_t),
        _ => return,
    };
    if old_text != new_text {
        let _ = unsafe { SetWindowTextW(hwnd, &HSTRING::from(new_text)) };
        let _ = unsafe { InvalidateRect(Some(hwnd), None, true) };
    }
}
