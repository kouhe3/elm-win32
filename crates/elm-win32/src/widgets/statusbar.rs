use crate::widget::Widget;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{SB_SETTEXTW, STATUSCLASSNAMEW};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

fn set_text(hwnd: HWND, text: &str) {
    let text_h = HSTRING::from(text);
    unsafe {
        SendMessageW(
            hwnd,
            SB_SETTEXTW,
            Some(WPARAM(0)),
            Some(LPARAM(text_h.as_ptr() as isize)),
        );
    }
}

pub(crate) fn create_statusbar_hwnd(parent: HWND, text: &str, status_style: u32) -> Result<HWND> {
    let hinstance = unsafe { HINSTANCE(GetModuleHandleW(None)?.0) };
    let text_h = HSTRING::from(text);
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            STATUSCLASSNAMEW,
            &text_h,
            WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | status_style),
            0,
            0,
            300,
            24,
            Some(parent),
            None,
            Some(hinstance),
            None,
        )?
    };

    set_text(hwnd, text);
    Ok(hwnd)
}

pub(crate) fn update_statusbar_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (Widget::StatusBar { text: old_text, .. }, Widget::StatusBar { text: new_text, .. }) =
        (old, new)
    else {
        return;
    };
    if old_text != new_text {
        set_text(hwnd, new_text);
    }
}
