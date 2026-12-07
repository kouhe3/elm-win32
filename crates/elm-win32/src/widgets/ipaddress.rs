use crate::widget::Widget;
use crate::widgets::create_child;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Controls::{IPM_GETADDRESS, IPM_SETADDRESS, WC_IPADDRESS};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::SendMessageW;
use windows::core::*;

pub(crate) fn create_ipaddress_hwnd(
    parent: HWND,
    value: [u8; 4],
    logical_width: f32,
) -> Result<HWND> {
    // SysIPAddress32 splits its client width into four fixed fields at
    // creation time and never re-lays them out, so the creation size has to
    // match the final layout size (converted to device pixels here).
    let dpi = unsafe { GetDpiForWindow(parent) } as f32 / 96.0;
    let width = (logical_width.max(130.0) * dpi) as i32;
    let hwnd = create_child(parent, WC_IPADDRESS, "", 0, width, (26.0 * dpi) as i32)?;
    set_address(hwnd, value);
    Ok(hwnd)
}

fn set_address(hwnd: HWND, [a, b, c, d]: [u8; 4]) {
    let packed = (u32::from(a) << 24) | (u32::from(b) << 16) | (u32::from(c) << 8) | u32::from(d);
    unsafe {
        SendMessageW(
            hwnd,
            IPM_SETADDRESS,
            Some(WPARAM(0)),
            Some(LPARAM(packed as isize)),
        );
    }
}

pub(crate) fn get_address(hwnd: HWND) -> [u8; 4] {
    let mut packed: u32 = 0;
    unsafe {
        SendMessageW(
            hwnd,
            IPM_GETADDRESS,
            Some(WPARAM(0)),
            Some(LPARAM(std::ptr::from_mut(&mut packed) as isize)),
        );
    }
    packed.to_be_bytes()
}

pub(crate) fn update_ipaddress_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (old_value, new_value) = match (old, new) {
        (Widget::IpAddress { value: old, .. }, Widget::IpAddress { value: new, .. }) => {
            (*old, *new)
        }
        _ => return,
    };
    if old_value != new_value {
        set_address(hwnd, new_value);
    }
}
