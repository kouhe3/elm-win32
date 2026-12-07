use crate::widget::{TreeNode, Widget};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

fn wide(text: &str) -> Vec<u16> {
    let mut buffer: Vec<u16> = text.encode_utf16().collect();
    buffer.push(0);
    buffer
}

fn insert_node(hwnd: HWND, parent: HTREEITEM, node: &TreeNode, index: &mut usize) {
    let mut buffer = wide(&node.text);
    let this_index = *index;
    *index += 1;

    let mut insert = TVINSERTSTRUCTW {
        hParent: parent,
        hInsertAfter: TVI_LAST,
        ..Default::default()
    };
    insert.Anonymous.item = TVITEMW {
        mask: TVIF_TEXT | TVIF_PARAM,
        pszText: PWSTR(buffer.as_mut_ptr()),
        cchTextMax: (buffer.len() - 1) as i32,
        lParam: LPARAM(this_index as isize),
        ..Default::default()
    };

    let hitem = unsafe {
        SendMessageW(
            hwnd,
            TVM_INSERTITEMW,
            Some(WPARAM(0)),
            Some(LPARAM(std::ptr::from_mut(&mut insert) as isize)),
        )
    };
    let hitem = HTREEITEM(hitem.0);

    for child in &node.children {
        insert_node(hwnd, hitem, child, index);
    }
}

fn item_at(hwnd: HWND, index: usize) -> Option<HTREEITEM> {
    let mut remaining = index;
    let mut root = unsafe {
        SendMessageW(
            hwnd,
            TVM_GETNEXTITEM,
            Some(WPARAM(TVGN_ROOT as usize)),
            Some(LPARAM(0)),
        )
    };
    while root.0 != 0 {
        if let Some(found) = walk_item(hwnd, root, &mut remaining) {
            return Some(found);
        }
        root = unsafe {
            SendMessageW(
                hwnd,
                TVM_GETNEXTITEM,
                Some(WPARAM(TVGN_NEXT as usize)),
                Some(LPARAM(root.0)),
            )
        };
    }
    None
}

fn walk_item(hwnd: HWND, item: LRESULT, remaining: &mut usize) -> Option<HTREEITEM> {
    if *remaining == 0 {
        return Some(HTREEITEM(item.0));
    }
    *remaining -= 1;

    let mut child = unsafe {
        SendMessageW(
            hwnd,
            TVM_GETNEXTITEM,
            Some(WPARAM(TVGN_CHILD as usize)),
            Some(LPARAM(item.0)),
        )
    };
    while child.0 != 0 {
        if let Some(found) = walk_item(hwnd, child, remaining) {
            return Some(found);
        }
        child = unsafe {
            SendMessageW(
                hwnd,
                TVM_GETNEXTITEM,
                Some(WPARAM(TVGN_NEXT as usize)),
                Some(LPARAM(child.0)),
            )
        };
    }
    None
}

fn select_index(hwnd: HWND, index: usize) {
    if let Some(item) = item_at(hwnd, index) {
        unsafe {
            SendMessageW(
                hwnd,
                TVM_SELECTITEM,
                Some(WPARAM(TVGN_CARET as usize)),
                Some(LPARAM(item.0)),
            );
        }
    }
}

pub(crate) fn create_treeview_hwnd(
    parent: HWND,
    nodes: &[TreeNode],
    selected: Option<usize>,
    treeview_style: u32,
) -> Result<HWND> {
    let hinstance = unsafe { HINSTANCE(GetModuleHandleW(None)?.0) };
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            WC_TREEVIEWW,
            w!(""),
            WINDOW_STYLE(
                WS_CHILD.0
                    | WS_VISIBLE.0
                    | WS_TABSTOP.0
                    | TVS_HASBUTTONS
                    | TVS_HASLINES
                    | TVS_LINESATROOT
                    | TVS_SHOWSELALWAYS
                    | treeview_style,
            ),
            0,
            0,
            240,
            200,
            Some(parent),
            None,
            Some(hinstance),
            None,
        )?
    };

    let mut index = 0usize;
    for node in nodes {
        insert_node(hwnd, TVI_ROOT, node, &mut index);
    }
    if let Some(index) = selected {
        select_index(hwnd, index);
    }

    Ok(hwnd)
}

pub(crate) fn selected_index(hwnd: HWND, hitem: HTREEITEM) -> Option<usize> {
    let mut item = TVITEMW {
        mask: TVIF_PARAM,
        hItem: hitem,
        ..Default::default()
    };
    let ret = unsafe {
        SendMessageW(
            hwnd,
            TVM_GETITEMW,
            Some(WPARAM(0)),
            Some(LPARAM(std::ptr::from_mut(&mut item) as isize)),
        )
    };
    if ret.0 != 0 {
        Some(item.lParam.0 as usize)
    } else {
        None
    }
}

pub(crate) fn update_treeview_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let (
        Widget::TreeView {
            nodes: old_nodes,
            selected: old_selected,
            ..
        },
        Widget::TreeView {
            nodes: new_nodes,
            selected: new_selected,
            ..
        },
    ) = (old, new)
    else {
        return;
    };

    if old_nodes != new_nodes {
        unsafe {
            let _ = SendMessageW(
                hwnd,
                TVM_DELETEITEM,
                Some(WPARAM(0)),
                Some(LPARAM(TVI_ROOT.0)),
            );
        }
        let mut index = 0usize;
        for node in new_nodes {
            insert_node(hwnd, TVI_ROOT, node, &mut index);
        }
    }

    if (old_nodes != new_nodes || old_selected != new_selected)
        && let Some(index) = new_selected
    {
        select_index(hwnd, *index);
    }
}
