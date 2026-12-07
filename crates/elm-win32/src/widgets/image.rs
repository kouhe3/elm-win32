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
    // A clear or failed load must clear the control too; keeping the previous
    // bitmap would let the native state drift from the declarative path.
    let bitmap = if path.is_empty() {
        None
    } else {
        load_bitmap(path)
    };
    let bitmap = bitmap.map_or(0, |bitmap| bitmap.0 as isize);
    unsafe {
        SendMessageW(
            hwnd,
            STM_SETIMAGE,
            Some(WPARAM(0)), // IMAGE_BITMAP
            Some(LPARAM(bitmap)),
        );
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Image;
    use crate::widgets::{create_hwnd, update_hwnd};
    use std::path::PathBuf;

    const STM_GETIMAGE: u32 = 0x0173;

    /// Write a 2x2 24-bit BMP, the only format `LoadImage` accepts here.
    fn sample_bmp() -> PathBuf {
        let path = std::env::temp_dir().join(format!("elm-win32-image-{}.bmp", std::process::id()));
        let row_bytes = 8u32;
        let pixel_bytes = row_bytes * 2;
        let file_size = 14 + 40 + pixel_bytes;
        let mut data = Vec::with_capacity(file_size as usize);
        data.extend_from_slice(b"BM");
        data.extend_from_slice(&file_size.to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&54u32.to_le_bytes());
        data.extend_from_slice(&40u32.to_le_bytes());
        data.extend_from_slice(&2i32.to_le_bytes());
        data.extend_from_slice(&2i32.to_le_bytes());
        data.extend_from_slice(&1u16.to_le_bytes());
        data.extend_from_slice(&24u16.to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&pixel_bytes.to_le_bytes());
        data.extend_from_slice(&2835u32.to_le_bytes());
        data.extend_from_slice(&2835u32.to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes());
        // Two rows of white pixels, each padded to the 4-byte row boundary.
        for _ in 0..2 {
            data.extend_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0]);
        }
        std::fs::write(&path, data).expect("write sample bitmap");
        path
    }

    #[test]
    fn image_clears_the_previous_bitmap_when_the_path_is_cleared() {
        let path = sample_bmp();
        let parent = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("STATIC"),
                w!(""),
                WS_POPUP,
                0,
                0,
                100,
                100,
                None,
                None,
                None,
                None,
            )
        }
        .expect("create hidden image test host");

        let shown: Widget<()> = Image::from_file(path.to_string_lossy()).into();
        let hidden: Widget<()> = Image::from_file("").into();
        let hwnd = create_hwnd(parent, &shown);
        let loaded = unsafe { SendMessageW(hwnd, STM_GETIMAGE, None, None) }.0;

        update_hwnd(hwnd, &shown, &hidden);
        let cleared = unsafe { SendMessageW(hwnd, STM_GETIMAGE, None, None) }.0;

        unsafe { DestroyWindow(parent) }.expect("destroy image test host and its child");
        let _ = std::fs::remove_file(&path);
        assert_ne!(loaded, 0, "bitmap loaded from the file");
        assert_eq!(cleared, 0, "empty path clears the bitmap");
    }
}
