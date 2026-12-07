use crate::widget::Widget;
use crate::widgets::create_child;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Controls::{UDM_SETPOS32, UDM_SETRANGE32, UPDOWN_CLASSW};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

fn set_range(hwnd: HWND, min: i32, max: i32) {
    unsafe {
        SendMessageW(
            hwnd,
            UDM_SETRANGE32,
            Some(WPARAM(min as usize)),
            Some(LPARAM(max as isize)),
        );
    }
}

fn set_position(hwnd: HWND, position: i32) {
    unsafe {
        SendMessageW(
            hwnd,
            UDM_SETPOS32,
            Some(WPARAM(0)),
            Some(LPARAM(position as isize)),
        );
    }
}

pub(crate) fn create_updown_hwnd(
    parent: HWND,
    min: i32,
    max: i32,
    position: i32,
    updown_style: u32,
) -> Result<HWND> {
    let hwnd = create_child(
        parent,
        UPDOWN_CLASSW,
        "",
        WS_TABSTOP.0 | updown_style,
        20,
        40,
    )?;

    set_range(hwnd, min, max);
    set_position(hwnd, position);
    Ok(hwnd)
}

pub(crate) fn update_updown_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (
        Widget::UpDown {
            min: old_min,
            max: old_max,
            position: old_pos,
            ..
        },
        Widget::UpDown {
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
