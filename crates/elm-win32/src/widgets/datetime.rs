use crate::widget::Widget;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, SYSTEMTIME, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

pub(crate) fn create_datetime_hwnd(
    parent: HWND,
    format: u32,
    value: Option<(u16, u16, u16, u16, u16, u16)>,
) -> Result<HWND> {
    let hinstance = unsafe { HINSTANCE(GetModuleHandleW(None)?.0) };
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            DATETIMEPICK_CLASSW,
            w!(""),
            WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | format),
            0,
            0,
            200,
            24,
            Some(parent),
            None,
            Some(hinstance),
            None,
        )
    }?;
    if let Some(value) = value {
        set_systemtime(hwnd, value);
    }
    Ok(hwnd)
}

pub(crate) fn get_systemtime(hwnd: HWND) -> (u16, u16, u16, u16, u16, u16) {
    let mut st = windows::Win32::Foundation::SYSTEMTIME::default();
    unsafe {
        SendMessageW(
            hwnd,
            DTM_GETSYSTEMTIME,
            Some(WPARAM(0)),
            Some(LPARAM(std::ptr::from_mut(&mut st) as isize)),
        );
    }
    (
        st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond,
    )
}

fn set_systemtime(hwnd: HWND, value: (u16, u16, u16, u16, u16, u16)) {
    let (year, month, day, hour, minute, second) = value;
    let mut st = SYSTEMTIME {
        wYear: year,
        wMonth: month,
        wDay: day,
        wHour: hour,
        wMinute: minute,
        wSecond: second,
        ..Default::default()
    };
    unsafe {
        SendMessageW(
            hwnd,
            DTM_SETSYSTEMTIME,
            Some(WPARAM(0)), // GDT_VALID
            Some(LPARAM(std::ptr::from_mut(&mut st) as isize)),
        );
    }
}

pub(crate) fn update_datetime_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (old_value, new_value) = match (old, new) {
        (Widget::DateTime { value: a, .. }, Widget::DateTime { value: b, .. }) => (*a, *b),
        _ => return,
    };
    if old_value != new_value
        && let Some(value) = new_value
    {
        set_systemtime(hwnd, value);
    }
}
