use crate::widget::Widget;
use crate::widgets::create_child;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::HBITMAP;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

const SS_BITMAP: u32 = 0x000E;
const STM_SETIMAGE: u32 = 0x0172;
const LR_LOADFROMFILE: u32 = 0x0010;
const LR_SHARED: u32 = 0x8000;

fn load_bitmap(path: &str) -> Option<HBITMAP> {
    let name = HSTRING::from(path);
    let handle = unsafe {
        LoadImageW(
            None,
            PCWSTR(name.as_ptr()),
            IMAGE_BITMAP,
            0,
            0,
            IMAGE_FLAGS(LR_LOADFROMFILE | LR_SHARED),
        )
    }
    .ok()?;
    Some(HBITMAP(handle.0))
}

fn set_image(hwnd: HWND, path: &str) {
    if let Some(bitmap) = load_bitmap(path) {
        unsafe {
            SendMessageW(
                hwnd,
                STM_SETIMAGE,
                Some(WPARAM(0)), // IMAGE_BITMAP
                Some(LPARAM(bitmap.0 as isize)),
            );
        }
    }
}

pub(crate) fn create_image_hwnd(parent: HWND, path: &str, image_style: u32) -> Result<HWND> {
    let hwnd = create_child(parent, w!("STATIC"), "", SS_BITMAP | image_style, 120, 120)?;

    set_image(hwnd, path);
    Ok(hwnd)
}

pub(crate) fn update_image_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (Widget::Image { path: old_path, .. }, Widget::Image { path: new_path, .. }) = (old, new)
    else {
        return;
    };
    if old_path != new_path {
        set_image(hwnd, new_path);
    }
}
