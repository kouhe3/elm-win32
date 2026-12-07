use crate::widget::Widget;
use crate::widgets::create_child;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

const LVS_EX_GRIDLINES: u32 = 0x0000_0001;
const LVS_EX_FULLROWSELECT: u32 = 0x0000_0020;

fn wide(text: &str) -> Vec<u16> {
    let mut buffer: Vec<u16> = text.encode_utf16().collect();
    buffer.push(0);
    buffer
}

fn insert_column(hwnd: HWND, index: usize, text: &str, width: f32) {
    let mut buffer = wide(text);
    let column = LVCOLUMNW {
        mask: LVCF_WIDTH | LVCF_TEXT | LVCF_SUBITEM,
        cx: width as i32,
        pszText: PWSTR(buffer.as_mut_ptr()),
        cchTextMax: (buffer.len() - 1) as i32,
        iSubItem: index as i32,
        ..Default::default()
    };
    unsafe {
        SendMessageW(
            hwnd,
            LVM_INSERTCOLUMNW,
            Some(WPARAM(index)),
            Some(LPARAM(std::ptr::from_ref(&column) as isize)),
        );
    }
}

fn insert_row(hwnd: HWND, index: usize, row: &[String]) {
    let Some(first) = row.first() else {
        return;
    };
    let mut buffer = wide(first);
    let item = LVITEMW {
        mask: LVIF_TEXT,
        iItem: index as i32,
        iSubItem: 0,
        pszText: PWSTR(buffer.as_mut_ptr()),
        cchTextMax: (buffer.len() - 1) as i32,
        ..Default::default()
    };
    unsafe {
        SendMessageW(
            hwnd,
            LVM_INSERTITEMW,
            Some(WPARAM(0)),
            Some(LPARAM(std::ptr::from_ref(&item) as isize)),
        );
    }

    for (sub_item, text) in row.iter().enumerate().skip(1) {
        let mut buffer = wide(text);
        let item = LVITEMW {
            mask: LVIF_TEXT,
            iItem: index as i32,
            iSubItem: sub_item as i32,
            pszText: PWSTR(buffer.as_mut_ptr()),
            cchTextMax: (buffer.len() - 1) as i32,
            ..Default::default()
        };
        unsafe {
            SendMessageW(
                hwnd,
                LVM_SETITEMTEXTW,
                Some(WPARAM(index)),
                Some(LPARAM(std::ptr::from_ref(&item) as isize)),
            );
        }
    }
}

fn set_selection(hwnd: HWND, selected: Option<usize>) {
    let mut clear = LVITEMW {
        stateMask: LIST_VIEW_ITEM_STATE_FLAGS(LVIS_SELECTED.0 | LVIS_FOCUSED.0),
        state: LIST_VIEW_ITEM_STATE_FLAGS(0),
        ..Default::default()
    };
    unsafe {
        SendMessageW(
            hwnd,
            LVM_SETITEMSTATE,
            Some(WPARAM(usize::MAX)),
            Some(LPARAM(std::ptr::from_mut(&mut clear) as isize)),
        );
    }

    if let Some(index) = selected {
        let mut set = LVITEMW {
            stateMask: LIST_VIEW_ITEM_STATE_FLAGS(LVIS_SELECTED.0 | LVIS_FOCUSED.0),
            state: LIST_VIEW_ITEM_STATE_FLAGS(LVIS_SELECTED.0 | LVIS_FOCUSED.0),
            ..Default::default()
        };
        unsafe {
            SendMessageW(
                hwnd,
                LVM_SETITEMSTATE,
                Some(WPARAM(index)),
                Some(LPARAM(std::ptr::from_mut(&mut set) as isize)),
            );
            SendMessageW(
                hwnd,
                LVM_ENSUREVISIBLE,
                Some(WPARAM(index)),
                Some(LPARAM(0)),
            );
        }
    }
}

pub(crate) fn create_listview_hwnd(
    parent: HWND,
    columns: &[(String, f32)],
    rows: &[Vec<String>],
    selected: Option<usize>,
    listview_style: u32,
) -> Result<HWND> {
    let hwnd = create_child(
        parent,
        WC_LISTVIEWW,
        "",
        WS_TABSTOP.0 | LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS | listview_style,
        400,
        200,
    )?;

    unsafe {
        SendMessageW(
            hwnd,
            LVM_SETEXTENDEDLISTVIEWSTYLE,
            Some(WPARAM(0)),
            Some(LPARAM((LVS_EX_FULLROWSELECT | LVS_EX_GRIDLINES) as isize)),
        );
    }

    for (index, (text, width)) in columns.iter().enumerate() {
        insert_column(hwnd, index, text, *width);
    }
    for (index, row) in rows.iter().enumerate() {
        insert_row(hwnd, index, row);
    }
    if selected.is_some() {
        set_selection(hwnd, selected);
    }

    Ok(hwnd)
}

pub(crate) fn update_listview_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (
        Widget::ListView {
            columns: old_columns,
            rows: old_rows,
            selected: old_selected,
            ..
        },
        Widget::ListView {
            columns: new_columns,
            rows: new_rows,
            selected: new_selected,
            ..
        },
    ) = (old, new)
    else {
        return;
    };

    if old_columns != new_columns {
        for _ in 0..old_columns.len() {
            unsafe {
                let _ = SendMessageW(hwnd, LVM_DELETECOLUMN, Some(WPARAM(0)), Some(LPARAM(0)));
            }
        }
        for (index, (text, width)) in new_columns.iter().enumerate() {
            insert_column(hwnd, index, text, *width);
        }
    }

    if old_rows != new_rows {
        unsafe {
            let _ = SendMessageW(hwnd, LVM_DELETEALLITEMS, Some(WPARAM(0)), Some(LPARAM(0)));
        }
        for (index, row) in new_rows.iter().enumerate() {
            insert_row(hwnd, index, row);
        }
    }

    if old_columns != new_columns || old_rows != new_rows || old_selected != new_selected {
        set_selection(hwnd, *new_selected);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ListView;
    use crate::widgets::{create_hwnd, update_hwnd};

    fn selected_row(hwnd: HWND) -> isize {
        unsafe {
            SendMessageW(
                hwnd,
                LVM_GETNEXTITEM,
                Some(WPARAM(usize::MAX)),
                Some(LPARAM(LVNI_SELECTED as isize)),
            )
            .0
        }
    }

    #[test]
    fn listview_selection_follows_the_model_across_row_replacement() {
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
        .expect("create hidden list view test host");

        let columns = [("Name", 80.0)];
        let initial: Widget<()> = ListView::new(&columns)
            .rows(&[&["A"], &["B"]])
            .selected(1)
            .into();
        let hwnd = create_hwnd(parent, &initial);
        let initial_row = selected_row(hwnd);

        let rows: [&[&str]; 3] = [&["X"], &["Y"], &["Z"]];
        let replaced: Widget<()> = ListView::new(&columns).rows(&rows).selected(2).into();
        update_hwnd(hwnd, &initial, &replaced);
        let replaced_row = selected_row(hwnd);

        let moved: Widget<()> = ListView::new(&columns).rows(&rows).selected(0).into();
        update_hwnd(hwnd, &replaced, &moved);
        let moved_row = selected_row(hwnd);

        let cleared: Widget<()> = ListView::new(&columns).rows(&rows).into();
        update_hwnd(hwnd, &moved, &cleared);
        let cleared_row = selected_row(hwnd);

        unsafe { DestroyWindow(parent) }.expect("destroy list view test host and its child");
        assert_eq!(initial_row, 1, "initial row selection");
        assert_eq!(replaced_row, 2, "selection after replacing rows");
        assert_eq!(moved_row, 0, "selection-only update");
        assert_eq!(cleared_row, -1, "no native selection");
    }
}
