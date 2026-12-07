use crate::widget::Widget;
use crate::widgets::edit;
use std::sync::LazyLock;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, LoadLibraryW};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

const MSFTEDIT_CLASS: PCWSTR = w!("RICHEDIT50W");
const EM_SETREADONLY: u32 = 0x00CF;
const EM_SETEVENTMASK: u32 = 0x0445;
const ENM_CHANGE: isize = 0x0001;

fn ensure_loaded() -> bool {
    static LOADED: LazyLock<bool> =
        LazyLock::new(|| unsafe { LoadLibraryW(w!("Msftedit.dll")).is_ok() });
    *LOADED
}

pub(crate) fn create_richedit_hwnd(parent: HWND, text: &str, readonly: bool) -> Result<HWND> {
    if !ensure_loaded() {
        return Err(Error::new(
            windows::Win32::Foundation::E_FAIL,
            "failed to load Msftedit.dll",
        ));
    }

    let hinstance = unsafe { HINSTANCE(GetModuleHandleW(None)?.0) };
    let text_h = HSTRING::from(text);
    let mut style = WS_CHILD.0
        | WS_VISIBLE.0
        | WS_TABSTOP.0
        | WS_BORDER.0
        | 0x0004 // ES_MULTILINE
        | 0x1000 // ES_WANTRETURN
        | WS_VSCROLL.0
        | 0x0040; // ES_AUTOVSCROLL
    if readonly {
        style |= 0x0800; // ES_READONLY
    }

    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            MSFTEDIT_CLASS,
            &text_h,
            WINDOW_STYLE(style),
            0,
            0,
            240,
            80,
            Some(parent),
            None,
            Some(hinstance),
            None,
        )
    }?;

    unsafe {
        SendMessageW(
            hwnd,
            EM_SETEVENTMASK,
            Some(WPARAM(0)),
            Some(LPARAM(ENM_CHANGE)),
        );
    }
    Ok(hwnd)
}

pub(crate) fn update_richedit_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (
        Widget::RichEdit {
            text: old_text,
            readonly: old_readonly,
            ..
        },
        Widget::RichEdit {
            text: new_text,
            readonly: new_readonly,
            ..
        },
    ) = (old, new)
    else {
        return;
    };

    if old_text != new_text && edit::get_edit_text(hwnd) != *new_text {
        let _ = unsafe { SetWindowTextW(hwnd, &HSTRING::from(new_text)) };
    }
    if old_readonly != new_readonly {
        unsafe {
            SendMessageW(
                hwnd,
                EM_SETREADONLY,
                Some(WPARAM(*new_readonly as usize)),
                Some(LPARAM(0)),
            );
        }
    }
}
