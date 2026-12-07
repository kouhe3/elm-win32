//! Declarative application menu bar.
//!
//! [`Program::menu`](crate::Program::menu) returns one [`Menu`] per render;
//! the runtime rebuilds the native `HMENU`, routes item ids to messages, and
//! installs it with `SetMenu`.

use std::collections::HashMap;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

/// One entry of a [`Menu`].
#[derive(Debug, Clone)]
pub enum MenuItem<Msg> {
    /// A clickable item. `msg: None` shows the label without an action.
    Item {
        /// Item label; use `&` before a character for an Alt mnemonic.
        label: String,
        /// Message produced when the item is chosen.
        msg: Option<Msg>,
    },
    /// A horizontal separator line.
    Separator,
    /// A nested submenu.
    Submenu {
        /// Submenu label; use `&` before a character for an Alt mnemonic.
        label: String,
        /// Entries inside the submenu.
        items: Vec<MenuItem<Msg>>,
    },
}

/// Application menu bar returned by
/// [`Program::menu`](crate::Program::menu).
#[derive(Debug, Clone)]
pub struct Menu<Msg> {
    pub(crate) items: Vec<MenuItem<Msg>>,
}

impl<Msg> Menu<Msg> {
    /// An empty menu.
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// Append a clickable item.
    pub fn item(mut self, label: &str, msg: Msg) -> Self {
        self.items.push(MenuItem::Item {
            label: label.to_string(),
            msg: Some(msg),
        });
        self
    }

    /// Append a separator.
    pub fn separator(mut self) -> Self {
        self.items.push(MenuItem::Separator);
        self
    }

    /// Append a submenu.
    pub fn submenu(mut self, label: &str, menu: Menu<Msg>) -> Self {
        self.items.push(MenuItem::Submenu {
            label: label.to_string(),
            items: menu.items,
        });
        self
    }

    /// Whether the menu has no entries.
    pub(crate) fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl<Msg> Default for Menu<Msg> {
    fn default() -> Self {
        Self::new()
    }
}

/// Build the native menu handle and its id-to-message table.
pub(crate) fn build_menu<Msg: Clone>(menu: &Menu<Msg>) -> (HMENU, HashMap<u16, Msg>) {
    let mut actions = HashMap::new();
    let mut next_id = 1u16;
    let hmenu = build_items(&menu.items, &mut next_id, &mut actions);
    (hmenu, actions)
}

fn build_items<Msg: Clone>(
    items: &[MenuItem<Msg>],
    next_id: &mut u16,
    actions: &mut HashMap<u16, Msg>,
) -> HMENU {
    let hmenu = unsafe { CreateMenu().expect("CreateMenu failed") };
    for item in items {
        match item {
            MenuItem::Separator => unsafe {
                let _ = AppendMenuW(hmenu, MF_SEPARATOR, 0, PCWSTR::null());
            },
            MenuItem::Item { label, msg } => {
                let id = *next_id;
                *next_id = next_id.wrapping_add(1);
                let label = HSTRING::from(label.as_str());
                unsafe {
                    let _ = AppendMenuW(hmenu, MF_STRING, id as usize, PCWSTR(label.as_ptr()));
                }
                if let Some(msg) = msg {
                    actions.insert(id, msg.clone());
                }
            }
            MenuItem::Submenu { label, items } => {
                let submenu = build_items(items, next_id, actions);
                let label = HSTRING::from(label.as_str());
                unsafe {
                    let _ =
                        AppendMenuW(hmenu, MF_POPUP, submenu.0 as usize, PCWSTR(label.as_ptr()));
                }
            }
        }
    }
    hmenu
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_ids_follow_preorder_and_skip_separators() {
        let menu: Menu<u32> = Menu::new()
            .item("A", 10)
            .submenu("Sub", Menu::new().item("B", 20))
            .separator()
            .item("C", 30);
        let (hmenu, actions) = build_menu(&menu);
        assert_eq!(actions.len(), 3);
        assert_eq!(actions[&1], 10);
        assert_eq!(actions[&2], 20);
        assert_eq!(actions[&3], 30);
        unsafe {
            let _ = DestroyMenu(hmenu);
        }
    }
}
