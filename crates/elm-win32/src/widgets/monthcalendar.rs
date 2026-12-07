use crate::widget::Widget;
use crate::widgets::create_child;
use windows::Win32::Foundation::{HWND, LPARAM, SYSTEMTIME, WPARAM};
use windows::Win32::UI::Controls::{MCM_GETCURSEL, MCM_SETCURSEL, MONTHCAL_CLASSW};
use windows::Win32::UI::WindowsAndMessaging::SendMessageW;
use windows::core::*;

pub(crate) fn create_monthcalendar_hwnd(
    parent: HWND,
    value: Option<(u16, u16, u16)>,
) -> Result<HWND> {
    let hwnd = create_child(parent, MONTHCAL_CLASSW, "", 0, 220, 180)?;
    if let Some(value) = value {
        set_date(hwnd, value);
    }
    Ok(hwnd)
}

fn set_date(hwnd: HWND, (year, month, day): (u16, u16, u16)) {
    let time = SYSTEMTIME {
        wYear: year,
        wMonth: month,
        wDay: day,
        ..Default::default()
    };
    unsafe {
        SendMessageW(
            hwnd,
            MCM_SETCURSEL,
            Some(WPARAM(0)),
            Some(LPARAM(std::ptr::from_ref(&time) as isize)),
        );
    }
}

pub(crate) fn get_date(hwnd: HWND) -> (u16, u16, u16) {
    let mut time = SYSTEMTIME::default();
    unsafe {
        SendMessageW(
            hwnd,
            MCM_GETCURSEL,
            Some(WPARAM(0)),
            Some(LPARAM(std::ptr::from_mut(&mut time) as isize)),
        );
    }
    (time.wYear, time.wMonth, time.wDay)
}

pub(crate) fn update_monthcalendar_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (old_value, new_value) = match (old, new) {
        (Widget::MonthCalendar { value: old, .. }, Widget::MonthCalendar { value: new, .. }) => {
            (*old, *new)
        }
        _ => return,
    };
    if old_value != new_value
        && let Some(value) = new_value
    {
        set_date(hwnd, value);
    }
}
