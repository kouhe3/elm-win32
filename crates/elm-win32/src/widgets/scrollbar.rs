use crate::widget::Widget;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

const SBM_SETPOS: u32 = 0x00E0;
const SBM_SETRANGE: u32 = 0x00E2;

fn set_range(hwnd: HWND, min: i32, max: i32) {
    unsafe {
        SendMessageW(
            hwnd,
            SBM_SETRANGE,
            Some(WPARAM(min as usize)),
            Some(LPARAM(max as isize)),
        );
    }
}

fn set_position(hwnd: HWND, position: i32) {
    unsafe {
        SendMessageW(
            hwnd,
            SBM_SETPOS,
            Some(WPARAM(position as usize)),
            Some(LPARAM(1)),
        );
    }
}

pub(crate) fn create_scrollbar_hwnd(
    parent: HWND,
    vertical: bool,
    min: i32,
    max: i32,
    position: i32,
    scroll_style: u32,
) -> Result<HWND> {
    let hinstance = unsafe { HINSTANCE(GetModuleHandleW(None)?.0) };
    let orientation = if vertical { SBS_VERT } else { SBS_HORZ } as u32;
    let (width, height) = if vertical { (17, 200) } else { (200, 17) };
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("SCROLLBAR"),
            w!(""),
            WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | orientation | scroll_style),
            0,
            0,
            width,
            height,
            Some(parent),
            None,
            Some(hinstance),
            None,
        )?
    };

    set_range(hwnd, min, max);
    set_position(hwnd, position);

    Ok(hwnd)
}

pub(crate) fn get_position(hwnd: HWND) -> i32 {
    unsafe { GetScrollPos(hwnd, SB_CTL) }
}

pub(crate) fn update_scrollbar_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (
        Widget::ScrollBar {
            min: old_min,
            max: old_max,
            position: old_pos,
            ..
        },
        Widget::ScrollBar {
            min: new_min,
            max: new_max,
            position: new_pos,
            ..
        },
    ) = (old, new)
    else {
        return;
    };

    if (old_min, old_max) != (new_min, new_max) {
        set_range(hwnd, *new_min, *new_max);
    }
    if old_pos != new_pos {
        set_position(hwnd, *new_pos);
    }
}
