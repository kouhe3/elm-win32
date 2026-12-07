use crate::widget::Widget;
use crate::widgets::create_child;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

const GROUPBOX_STYLE: u32 = 0x0007; // BS_GROUPBOX

pub(crate) fn create_groupbox_hwnd(parent: HWND, text: &str) -> Result<HWND> {
    create_child(parent, w!("BUTTON"), text, GROUPBOX_STYLE, 100, 80)
}

pub(crate) fn update_groupbox_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (old_text, new_text) = match (old, new) {
        (Widget::GroupBox { text: ot, .. }, Widget::GroupBox { text: nt, .. }) => (ot, nt),
        _ => return,
    };
    if old_text != new_text {
        let _ = unsafe { SetWindowTextW(hwnd, &HSTRING::from(new_text)) };
    }
}
