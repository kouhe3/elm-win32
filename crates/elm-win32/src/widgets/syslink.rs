use crate::widget::Widget;
use crate::widgets::create_child;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Controls::WC_LINK;
use windows::Win32::UI::WindowsAndMessaging::SetWindowTextW;
use windows::core::*;

pub(crate) fn create_syslink_hwnd(parent: HWND, text: &str) -> Result<HWND> {
    create_child(parent, WC_LINK, text, 0, 240, 24)
}

pub(crate) fn update_syslink_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (old_text, new_text) = match (old, new) {
        (Widget::SysLink { text: old, .. }, Widget::SysLink { text: new, .. }) => (old, new),
        _ => return,
    };
    if old_text != new_text {
        let _ = unsafe { SetWindowTextW(hwnd, &HSTRING::from(new_text)) };
    }
}
