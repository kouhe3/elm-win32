use crate::widget::Widget;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

const LBS_NOTIFY: u32 = 1;
const LISTBOX_STYLE: u32 =
    WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | WS_BORDER.0 | WS_VSCROLL.0 | LBS_NOTIFY;

fn add_items(hwnd: HWND, items: &[String]) {
    for item in items {
        let text = HSTRING::from(item.as_str());
        unsafe {
            SendMessageW(
                hwnd,
                LB_ADDSTRING,
                Some(WPARAM(0)),
                Some(LPARAM(text.as_ptr() as isize)),
            );
        }
    }
}

pub(crate) fn create_listbox_hwnd(
    parent: HWND,
    items: &[String],
    selected: Option<usize>,
) -> Result<HWND> {
    let hinstance = unsafe { HINSTANCE(GetModuleHandleW(None)?.0) };
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("LISTBOX"),
            w!(""),
            WINDOW_STYLE(LISTBOX_STYLE),
            0,
            0,
            100,
            100,
            Some(parent),
            None,
            Some(hinstance),
            None,
        )?
    };

    add_items(hwnd, items);
    if let Some(idx) = selected {
        unsafe {
            SendMessageW(hwnd, LB_SETCURSEL, Some(WPARAM(idx)), Some(LPARAM(0)));
        }
    }

    Ok(hwnd)
}

pub(crate) fn get_selected_index(hwnd: HWND) -> usize {
    let ret = unsafe { SendMessageW(hwnd, LB_GETCURSEL, Some(WPARAM(0)), Some(LPARAM(0))) };
    if ret.0 >= 0 { ret.0 as usize } else { 0 }
}

fn apply_selection(hwnd: HWND, selected: Option<usize>) {
    let idx = selected.map(|i| i as isize).unwrap_or(-1);
    unsafe {
        SendMessageW(
            hwnd,
            LB_SETCURSEL,
            Some(WPARAM(idx as usize)),
            Some(LPARAM(0)),
        );
    }
}

pub(crate) fn update_listbox_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (old_items, old_selected, new_items, new_selected) = match (old, new) {
        (
            Widget::ListBox {
                items: a,
                selected: os,
                ..
            },
            Widget::ListBox {
                items: b,
                selected: ns,
                ..
            },
        ) => (a, *os, b, *ns),
        _ => return,
    };
    if old_items != new_items {
        unsafe {
            let _ = SendMessageW(hwnd, LB_RESETCONTENT, Some(WPARAM(0)), Some(LPARAM(0)));
        }
        add_items(hwnd, new_items);
        apply_selection(hwnd, new_selected);
    } else if old_selected != new_selected {
        apply_selection(hwnd, new_selected);
    }
}
