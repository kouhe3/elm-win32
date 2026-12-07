use crate::widget::{TreeNode, Widget};
use crate::widgets::create_child;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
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

/// Clear the tree view selection. `TVM_SELECTITEM` with a null item removes
/// the caret, which is how a declarative `selected(None)` reaches the native
/// control instead of leaving the previous item highlighted.
fn clear_selection(hwnd: HWND) {
    unsafe {
        SendMessageW(
            hwnd,
            TVM_SELECTITEM,
            Some(WPARAM(TVGN_CARET as usize)),
            Some(LPARAM(0)),
        );
    }
}

pub(crate) fn create_treeview_hwnd(
    parent: HWND,
    nodes: &[TreeNode],
    selected: Option<usize>,
    treeview_style: u32,
) -> Result<HWND> {
    let hwnd = create_child(
        parent,
        WC_TREEVIEWW,
        "",
        WS_TABSTOP.0
            | TVS_HASBUTTONS
            | TVS_HASLINES
            | TVS_LINESATROOT
            | TVS_SHOWSELALWAYS
            | treeview_style,
        240,
        200,
    )?;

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

    if old_nodes != new_nodes || old_selected != new_selected {
        match new_selected {
            Some(index) => select_index(hwnd, *index),
            None => clear_selection(hwnd),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::{create_hwnd, update_hwnd};
    use crate::{TreeNode, TreeView};

    fn from_nodes(nodes: &[TreeNode], selected: Option<usize>) -> Widget<()> {
        let mut tree = TreeView::new();
        for node in nodes {
            tree = tree.push(node.clone());
        }
        if let Some(index) = selected {
            tree = tree.selected(index);
        }
        tree.into()
    }

    fn caret_index(hwnd: HWND) -> Option<usize> {
        let caret = unsafe {
            SendMessageW(
                hwnd,
                TVM_GETNEXTITEM,
                Some(WPARAM(TVGN_CARET as usize)),
                Some(LPARAM(0)),
            )
        };
        if caret.0 == 0 {
            None
        } else {
            selected_index(hwnd, HTREEITEM(caret.0))
        }
    }

    #[test]
    fn treeview_selection_follows_the_model_and_can_be_cleared() {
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
        .expect("create hidden tree view test host");

        let nodes = [
            TreeNode::new("A")
                .child(TreeNode::new("B"))
                .child(TreeNode::new("C")),
            TreeNode::new("D"),
        ];
        let initial = from_nodes(&nodes, Some(1));
        let hwnd = create_hwnd(parent, &initial);
        let initial_caret = caret_index(hwnd);

        // Same nodes, no selection: the old caret must be removed.
        let cleared = from_nodes(&nodes, None);
        update_hwnd(hwnd, &initial, &cleared);
        let cleared_caret = caret_index(hwnd);

        let moved = from_nodes(&nodes, Some(3));
        update_hwnd(hwnd, &cleared, &moved);
        let moved_caret = caret_index(hwnd);

        // Replacing the nodes (D = 0, A = 1, B = 2) re-applies the new index.
        let replaced_nodes = [
            TreeNode::new("D"),
            TreeNode::new("A").child(TreeNode::new("B")),
        ];
        let replaced = from_nodes(&replaced_nodes, Some(2));
        update_hwnd(hwnd, &moved, &replaced);
        let replaced_caret = caret_index(hwnd);

        unsafe { DestroyWindow(parent) }.expect("destroy tree view test host and its child");
        assert_eq!(initial_caret, Some(1), "initial preorder selection");
        assert_eq!(cleared_caret, None, "selected(None) clears the caret");
        assert_eq!(moved_caret, Some(3), "selection-only update");
        assert_eq!(replaced_caret, Some(2), "selection after replacing nodes");
    }
}
