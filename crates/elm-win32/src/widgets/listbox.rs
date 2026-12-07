use crate::widget::Widget;
use crate::widgets::create_child;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

const LBS_NOTIFY: u32 = 1;
const LISTBOX_STYLE: u32 = WS_TABSTOP.0 | WS_BORDER.0 | WS_VSCROLL.0 | LBS_NOTIFY;

fn add_items(hwnd: HWND, items: &[String]) {
    for item in items {
        let text = HSTRING::from(item.as_str());
        unsafe {
            SendMessageW(
                hwnd,
                LB_ADDSTRING,
                Some(WPARAM(0)),
                Some(LPARAM(text.as_ptr() as isize)),
            );
        }
    }
}

pub(crate) fn create_listbox_hwnd(
    parent: HWND,
    items: &[String],
    selected: Option<usize>,
) -> Result<HWND> {
    let hwnd = create_child(parent, w!("LISTBOX"), "", LISTBOX_STYLE, 100, 100)?;

    add_items(hwnd, items);
    if let Some(idx) = selected {
        unsafe {
            SendMessageW(hwnd, LB_SETCURSEL, Some(WPARAM(idx)), Some(LPARAM(0)));
        }
    }

    Ok(hwnd)
}

pub(crate) fn get_selected_index(hwnd: HWND) -> usize {
    let ret = unsafe { SendMessageW(hwnd, LB_GETCURSEL, Some(WPARAM(0)), Some(LPARAM(0))) };
    if ret.0 >= 0 { ret.0 as usize } else { 0 }
}

fn apply_selection(hwnd: HWND, selected: Option<usize>) {
    let idx = selected.map(|i| i as isize).unwrap_or(-1);
    unsafe {
        SendMessageW(
            hwnd,
            LB_SETCURSEL,
            Some(WPARAM(idx as usize)),
            Some(LPARAM(0)),
        );
    }
}

pub(crate) fn update_listbox_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (old_items, old_selected, new_items, new_selected) = match (old, new) {
        (
            Widget::ListBox {
                items: a,
                selected: os,
                ..
            },
            Widget::ListBox {
                items: b,
                selected: ns,
                ..
            },
        ) => (a, *os, b, *ns),
        _ => return,
    };
    if old_items != new_items {
        unsafe {
            let _ = SendMessageW(hwnd, LB_RESETCONTENT, Some(WPARAM(0)), Some(LPARAM(0)));
        }
        add_items(hwnd, new_items);
        apply_selection(hwnd, new_selected);
    } else if old_selected != new_selected {
        apply_selection(hwnd, new_selected);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ListBox;
    use crate::widgets::{create_hwnd, update_hwnd};

    #[test]
    fn listbox_preserves_controlled_selection_on_item_replacement() {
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
        .expect("create hidden list box test host");

        let initial: Widget<()> = ListBox::new(&["A", "B"]).selected(1).into();
        let items = ["X", "Y", "Z"];
        let replaced = ListBox::new(&items).selected(1).into();
        let moved = ListBox::new(&items).selected(0).into();
        let cleared = ListBox::new(&items).into();
        let hwnd = create_hwnd(parent, &initial);
        let selection = || unsafe { SendMessageW(hwnd, LB_GETCURSEL, None, None).0 };
        let initial_selection = selection();

        update_hwnd(hwnd, &initial, &replaced);
        let replaced_selection = selection();
        let replacement_index = unsafe {
            SendMessageW(
                hwnd,
                LB_FINDSTRINGEXACT,
                Some(WPARAM(usize::MAX)),
                Some(LPARAM(w!("Y").as_ptr() as isize)),
            )
            .0
        };
        update_hwnd(hwnd, &replaced, &moved);
        let moved_selection = selection();
        update_hwnd(hwnd, &moved, &cleared);
        let cleared_selection = selection();

        unsafe { DestroyWindow(parent) }.expect("destroy list box test host and its child");
        assert_eq!(initial_selection, 1);
        assert_eq!(replacement_index, 1, "replacement item index");
        assert_eq!(replaced_selection, 1, "selection after rebuilding items");
        assert_eq!(moved_selection, 0, "selection-only update");
        assert_eq!(cleared_selection, -1, "no native selection");
    }
}
