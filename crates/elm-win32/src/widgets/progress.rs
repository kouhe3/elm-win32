use crate::widget::Widget;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::PROGRESS_CLASSW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

// PBM_* messages are WM_USER + n; the windows crate does not export them.
const PBM_SETRANGE: u32 = 0x0401;
const PBM_SETPOS: u32 = 0x0402;
const PBM_SETSTATE: u32 = 0x0410;

const fn makelong(lo: i32, hi: i32) -> isize {
    ((lo as u16 as usize) | ((hi as u16 as usize) << 16)) as isize
}

fn set_range(hwnd: HWND, min: i32, max: i32) {
    unsafe {
        SendMessageW(
            hwnd,
            PBM_SETRANGE,
            Some(WPARAM(0)),
            Some(LPARAM(makelong(min, max))),
        );
    }
}

fn set_position(hwnd: HWND, position: i32) {
    unsafe {
        SendMessageW(
            hwnd,
            PBM_SETPOS,
            Some(WPARAM(position as usize)),
            Some(LPARAM(0)),
        );
    }
}

fn set_state(hwnd: HWND, state: u32) {
    unsafe {
        SendMessageW(
            hwnd,
            PBM_SETSTATE,
            Some(WPARAM(state as usize)),
            Some(LPARAM(0)),
        );
    }
}

pub(crate) fn create_progress_hwnd(
    parent: HWND,
    min: i32,
    max: i32,
    position: i32,
    state: u32,
    progress_style: u32,
) -> Result<HWND> {
    let hinstance = unsafe { HINSTANCE(GetModuleHandleW(None)?.0) };
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            PROGRESS_CLASSW,
            w!(""),
            WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | progress_style),
            0,
            0,
            200,
            20,
            Some(parent),
            None,
            Some(hinstance),
            None,
        )?
    };

    set_range(hwnd, min, max);
    set_position(hwnd, position);
    set_state(hwnd, state);

    Ok(hwnd)
}

pub(crate) fn update_progress_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (
        Widget::ProgressBar {
            min: old_min,
            max: old_max,
            position: old_pos,
            state: old_state,
            ..
        },
        Widget::ProgressBar {
            min: new_min,
            max: new_max,
            position: new_pos,
            state: new_state,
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
    if old_state != new_state {
        set_state(hwnd, *new_state);
    }
}
