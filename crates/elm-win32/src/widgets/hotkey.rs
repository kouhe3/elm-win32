use crate::style::KeyCombination;
use crate::widget::Widget;
use crate::widgets::create_child;
use windows::Win32::Foundation::{HWND, WPARAM};
use windows::Win32::UI::Controls::{HKM_GETHOTKEY, HKM_SETHOTKEY, HOTKEY_CLASSW};
use windows::Win32::UI::WindowsAndMessaging::{SendMessageW, WS_TABSTOP};
use windows::core::*;

pub(crate) fn create_hotkey_hwnd(parent: HWND, hotkey: Option<KeyCombination>) -> Result<HWND> {
    let hwnd = create_child(parent, HOTKEY_CLASSW, "", WS_TABSTOP.0, 120, 26)?;
    if let Some(hotkey) = hotkey {
        set_hotkey(hwnd, hotkey);
    }
    Ok(hwnd)
}

fn set_hotkey(hwnd: HWND, hotkey: KeyCombination) {
    unsafe {
        SendMessageW(
            hwnd,
            HKM_SETHOTKEY,
            Some(WPARAM(hotkey.to_word() as usize)),
            None,
        );
    }
}

pub(crate) fn get_hotkey(hwnd: HWND) -> KeyCombination {
    let word = unsafe { SendMessageW(hwnd, HKM_GETHOTKEY, None, None) }.0 as u16;
    KeyCombination::from_word(word)
}

pub(crate) fn update_hotkey_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (old_key, new_key) = match (old, new) {
        (Widget::HotKey { hotkey: old, .. }, Widget::HotKey { hotkey: new, .. }) => (*old, *new),
        _ => return,
    };
    if old_key != new_key
        && let Some(key) = new_key
    {
        set_hotkey(hwnd, key);
    }
}
