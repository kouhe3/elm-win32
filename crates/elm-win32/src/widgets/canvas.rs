use crate::style::{Color, Rect};
use crate::widget::Widget;
use std::fmt;
use std::rc::Rc;
use std::sync::Once;
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, COLOR_WINDOW, CreatePen, DC_BRUSH, DeleteObject, EndPaint, FillRect,
    GetStockObject, GetSysColorBrush, HBRUSH, HDC, HFONT, HGDIOBJ, InvalidateRect, PAINTSTRUCT,
    PS_SOLID, Polyline, SelectObject, SetBkMode, SetDCBrushColor, SetTextColor, TRANSPARENT,
    TextOutW,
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

    /// Draw a solid segment with a width in logical pixels. Nonpositive or
    /// nonfinite widths draw nothing; positive widths use at least one device pixel.
    pub fn stroke_line(&self, from: (f32, f32), to: (f32, f32), width: f32, color: Color) {
        if !width.is_finite() || width <= 0.0 {
            return;
        }
        let point = |(x, y)| POINT {
            x: device_pixel(x, self.scale),
            y: device_pixel(y, self.scale),
        };
        let width = device_pixel(width, self.scale).max(1);
        unsafe {
            let pen = CreatePen(PS_SOLID, width, COLORREF(color.to_colorref()));
            if !pen.is_invalid() {
                let pen = HGDIOBJ(pen.0);
                let previous = SelectObject(self.dc, pen);
                if !previous.is_invalid() {
                    let _ = Polyline(self.dc, &[point(from), point(to)]);
                    let _ = SelectObject(self.dc, previous);
                }
                let _ = DeleteObject(pen);
            }
        }
    }

    /// Draw a single line of Unicode text at its top-left position in the UI
    /// font. Text is clipped by the paint region and does not fill its background.
    pub fn draw_text(&self, position: (f32, f32), text: &str, color: Color) {
        if text.is_empty() {
            return;
        }
        let text: Vec<_> = text.encode_utf16().collect();
        unsafe {
            let _ = SetBkMode(self.dc, TRANSPARENT);
            let _ = SetTextColor(self.dc, COLORREF(color.to_colorref()));
            let _ = TextOutW(
                self.dc,
                device_pixel(position.0, self.scale),
                device_pixel(position.1, self.scale),
                &text,
            );
        }
    }
}

fn device_pixel(value: f32, scale: f32) -> i32 {
    (value * scale).round() as i32
}

fn device_rect(rect: Rect, scale: f32) -> RECT {
    RECT {
        left: device_pixel(rect.x, scale),
        top: device_pixel(rect.y, scale),
        right: device_pixel(rect.x + rect.w, scale),
        bottom: device_pixel(rect.y + rect.h, scale),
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

struct CanvasState {
    draw: CanvasDraw,
    // The runtime owns this font, just as it does for native controls.
    font: HFONT,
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
    let state = Box::into_raw(Box::new(CanvasState {
        draw: draw.clone(),
        font: HFONT::default(),
    }));
    unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, state as isize) };
    Ok(hwnd)
}

pub(crate) fn update_canvas_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (Widget::Canvas { draw: old, .. }, Widget::Canvas { draw: new, .. }) = (old, new) else {
        unreachable!();
    };
    if !Rc::ptr_eq(&old.0, &new.0) {
        unsafe {
            let state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut CanvasState;
            let old = std::mem::replace(&mut (*state).draw, new.clone());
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
                    let state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const CanvasState;
                    if let Some(state) = state.as_ref() {
                        let draw = state.draw.clone();
                        let font = state.font;
                        let previous = if font.is_invalid() {
                            HGDIOBJ::default()
                        } else {
                            SelectObject(dc, HGDIOBJ(font.0))
                        };
                        let scale = GetDpiForWindow(hwnd) as f32 / LOGICAL_DPI;
                        (draw.0)(&CanvasContext {
                            dc,
                            scale,
                            size: (client.right as f32 / scale, client.bottom as f32 / scale),
                        });
                        if !previous.is_invalid() {
                            let _ = SelectObject(dc, previous);
                        }
                    }
                }
                let _ = EndPaint(hwnd, &paint);
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_SETFONT => {
                let state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut CanvasState;
                if let Some(state) = state.as_mut() {
                    state.font = HFONT(wparam.0 as *mut _);
                    if lparam.0 & 0xffff != 0 {
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                }
                LRESULT(0)
            }
            WM_SIZE | WM_DPICHANGED_AFTERPARENT => {
                let _ = InvalidateRect(Some(hwnd), None, false);
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_NCDESTROY => {
                let state = SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) as *mut CanvasState;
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
