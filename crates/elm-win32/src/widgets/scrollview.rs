use crate::widget::Widget;
use crate::widgets::create_child_ex;
use std::sync::Once;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetStockObject, HBRUSH, HDC, OPAQUE, SetBkColor, SetBkMode, WHITE_BRUSH,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::NMHDR;
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, GWLP_USERDATA, GetParent, GetWindowLongPtrW, RegisterClassW, WM_COMMAND,
    WM_CTLCOLOREDIT, WM_CTLCOLORSTATIC, WM_HSCROLL, WM_MOUSEWHEEL, WM_NOTIFY, WM_VSCROLL,
    WNDCLASSW, WS_CLIPCHILDREN, WS_EX_CONTROLPARENT, WS_VSCROLL,
};
use windows::core::*;

const SCROLLVIEW_CLASS: PCWSTR = w!("ElmScrollView");

/// The scroll viewport is a real child window: native child clipping and the
/// `WS_EX_CONTROLPARENT` tab traversal come for free, and its `WS_VSCROLL`
/// bar is driven by the runtime.
pub(crate) fn create_scrollview_hwnd(parent: HWND) -> Result<HWND> {
    ensure_class_registered();
    create_child_ex(
        parent,
        WS_EX_CONTROLPARENT,
        SCROLLVIEW_CLASS,
        "",
        WS_VSCROLL.0 | WS_CLIPCHILDREN.0,
        300,
        200,
    )
}

pub(crate) fn update_scrollview_hwnd<Msg>(_hwnd: HWND, _old: &Widget<Msg>, _new: &Widget<Msg>) {}

fn ensure_class_registered() {
    static REGISTER: Once = Once::new();
    REGISTER.call_once(|| {
        let hinstance =
            HINSTANCE(unsafe { GetModuleHandleW(None).expect("GetModuleHandleW failed").0 });
        let brush = unsafe { HBRUSH(GetStockObject(WHITE_BRUSH).0) };
        let class = WNDCLASSW {
            style: Default::default(),
            lpfnWndProc: Some(scrollview_wndproc),
            hInstance: hinstance,
            hbrBackground: brush,
            lpszClassName: SCROLLVIEW_CLASS,
            ..Default::default()
        };
        unsafe {
            RegisterClassW(&class);
        }
    });
}

/// Standard scrollbars post `WM_VSCROLL` to the window that owns them, so the
/// host forwards those messages (and wheel input bubbling up from children)
/// to the runtime stored on the root window.
unsafe extern "system" fn scrollview_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match msg {
            WM_VSCROLL | WM_HSCROLL => {
                if let Some(handle) = runtime_handle(hwnd) {
                    let code = (wparam.0 & 0xFFFF) as i32;
                    (handle.on_scroll)(handle.data, hwnd, code);
                }
                LRESULT(0)
            }
            WM_COMMAND => {
                if let Some(handle) = runtime_handle(hwnd) {
                    let child = HWND(lparam.0 as *mut _);
                    let code = (wparam.0 as u32 >> 16) & 0xFFFF;
                    let ctrl_id = (wparam.0 as u32) & 0xFFFF;
                    (handle.on_command)(handle.data, child, code, ctrl_id);
                }
                LRESULT(0)
            }
            WM_NOTIFY => {
                if let Some(handle) = runtime_handle(hwnd) {
                    let header = &*(lparam.0 as *const NMHDR);
                    (handle.on_notify)(handle.data, header.hwndFrom, header.code, lparam);
                }
                LRESULT(0)
            }
            WM_CTLCOLOREDIT => match runtime_handle(hwnd) {
                Some(handle) => {
                    (handle.on_ctlcolor_edit)(handle.data, HWND(lparam.0 as *mut _), wparam)
                }
                None => LRESULT(0),
            },
            WM_CTLCOLORSTATIC => {
                let hdc = HDC(wparam.0 as *mut _);
                let _ = SetBkColor(hdc, windows::Win32::Foundation::COLORREF(0x00FFFFFF));
                let _ = SetBkMode(hdc, OPAQUE);
                LRESULT(GetStockObject(WHITE_BRUSH).0 as isize)
            }
            WM_MOUSEWHEEL => {
                if let Some(handle) = runtime_handle(hwnd) {
                    let delta = (((wparam.0 >> 16) & 0xFFFF) as u16 as i16) as i32;
                    (handle.on_wheel)(handle.data, delta);
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

unsafe fn runtime_handle(hwnd: HWND) -> Option<&'static crate::runtime::RuntimeHandle> {
    unsafe {
        let mut current = hwnd;
        loop {
            let parent = GetParent(current).unwrap_or_default();
            if parent.is_invalid() || parent.0 == current.0 {
                return None;
            }
            let ptr =
                GetWindowLongPtrW(parent, GWLP_USERDATA) as *const crate::runtime::RuntimeHandle;
            if !ptr.is_null() {
                return Some(&*ptr);
            }
            current = parent;
        }
    }
}
