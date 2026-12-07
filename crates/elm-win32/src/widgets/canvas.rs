use crate::style::{Color, Rect};
use crate::widget::Widget;
use std::fmt;
use std::rc::Rc;
use std::sync::Once;
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, COLOR_WINDOW, DC_BRUSH, EndPaint, FillRect, GetStockObject, GetSysColorBrush,
    HBRUSH, HDC, InvalidateRect, PAINTSTRUCT, SetDCBrushColor,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, Result, w};

const CLASS: PCWSTR = w!("ElmCanvas");
const LOGICAL_DPI: f32 = 96.0;

/// Drawing operations for one paint of a [`Canvas`](crate::Canvas).
/// Coordinates are local to the canvas in 96-dpi logical pixels.
pub struct CanvasContext {
    dc: HDC,
    scale: f32,
    size: (f32, f32),
}

impl CanvasContext {
    /// The full client area's logical `(width, height)`, even on a partial repaint.
    pub fn size(&self) -> (f32, f32) {
        self.size
    }

    /// Fill a rectangle with a solid color. Win32 clips it to the paint region.
    pub fn fill_rect(&self, rect: Rect, color: Color) {
        let rect = device_rect(rect, self.scale);
        unsafe {
            let _ = SetDCBrushColor(self.dc, COLORREF(color.to_colorref()));
            let _ = FillRect(self.dc, &rect, HBRUSH(GetStockObject(DC_BRUSH).0));
        }
    }
}

fn device_rect(rect: Rect, scale: f32) -> RECT {
    RECT {
        left: (rect.x * scale).round() as i32,
        top: (rect.y * scale).round() as i32,
        right: ((rect.x + rect.w) * scale).round() as i32,
        bottom: ((rect.y + rect.h) * scale).round() as i32,
    }
}

/// Shared paint callback carried by the public [`Widget::Canvas`] variant.
#[derive(Clone)]
pub struct CanvasDraw(Rc<dyn Fn(&CanvasContext)>);

impl CanvasDraw {
    /// Capture owned drawing data in a callback that runs on the UI thread.
    pub fn new(draw: impl Fn(&CanvasContext) + 'static) -> Self {
        Self(Rc::new(draw))
    }
}

impl fmt::Debug for CanvasDraw {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CanvasDraw")
    }
}

pub(crate) fn create_canvas_hwnd(parent: HWND, draw: &CanvasDraw) -> Result<HWND> {
    static REGISTER: Once = Once::new();
    REGISTER.call_once(|| unsafe {
        let class = WNDCLASSW {
            lpfnWndProc: Some(canvas_wndproc),
            hInstance: HINSTANCE(GetModuleHandleW(None).expect("GetModuleHandleW failed").0),
            lpszClassName: CLASS,
            ..Default::default()
        };
        assert_ne!(
            RegisterClassW(&class),
            0,
            "RegisterClassW failed for Canvas"
        );
    });
    let hwnd = super::create_child(parent, CLASS, "", WS_CLIPSIBLINGS.0, 0, 0)?;
    let draw = Box::into_raw(Box::new(draw.clone()));
    unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, draw as isize) };
    Ok(hwnd)
}

pub(crate) fn update_canvas_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (Widget::Canvas { draw: old, .. }, Widget::Canvas { draw: new, .. }) = (old, new) else {
        unreachable!();
    };
    if !Rc::ptr_eq(&old.0, &new.0) {
        unsafe {
            let state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut CanvasDraw;
            let old = state.replace(new.clone());
            let _ = InvalidateRect(Some(hwnd), None, false);
            drop(old);
        }
    }
}

unsafe extern "system" fn canvas_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match msg {
            WM_PAINT => {
                let mut paint = PAINTSTRUCT::default();
                let dc = BeginPaint(hwnd, &mut paint);
                let mut client = RECT::default();
                if !dc.is_invalid() && GetClientRect(hwnd, &mut client).is_ok() {
                    let _ = FillRect(dc, &client, GetSysColorBrush(COLOR_WINDOW));
                    let state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const CanvasDraw;
                    if let Some(draw) = state.as_ref().cloned() {
                        let scale = GetDpiForWindow(hwnd) as f32 / LOGICAL_DPI;
                        (draw.0)(&CanvasContext {
                            dc,
                            scale,
                            size: (client.right as f32 / scale, client.bottom as f32 / scale),
                        });
                    }
                }
                let _ = EndPaint(hwnd, &paint);
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_SIZE | WM_DPICHANGED_AFTERPARENT => {
                let _ = InvalidateRect(Some(hwnd), None, false);
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_NCDESTROY => {
                let state = SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) as *mut CanvasDraw;
                if !state.is_null() {
                    drop(Box::from_raw(state));
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canvas_rectangles_share_device_edges_at_fractional_dpi() {
        let first = device_rect(
            Rect {
                x: 1.0,
                y: 2.0,
                w: 2.0,
                h: 3.0,
            },
            1.5,
        );
        let adjacent = device_rect(
            Rect {
                x: 3.0,
                y: 2.0,
                w: 2.0,
                h: 3.0,
            },
            1.5,
        );
        assert_eq!(
            (first.left, first.top, first.right, first.bottom),
            (2, 3, 5, 8)
        );
        assert_eq!(first.right, adjacent.left);
        assert_eq!(adjacent.right, 8);
    }
}
