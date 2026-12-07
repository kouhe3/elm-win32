pub mod button;
pub mod checkbox;
pub mod combobox;
pub mod comboex;
pub mod container;
pub mod datetime;
pub mod edit;
pub mod groupbox;
pub mod header;
pub mod image;
pub mod label;
pub mod listbox;
pub mod listview;
pub mod progress;
pub mod radiobutton;
pub mod richedit;
pub mod scrollbar;
pub mod statusbar;
pub mod tabcontrol;
pub mod toolbar;
pub mod trackbar;
pub mod treeview;
pub mod updown;

use crate::widget::Widget;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOW, ShowWindow};

pub(crate) fn create_hwnd<Msg>(
    parent: HWND,
    widget: &Widget<Msg>,
) -> Result<HWND, Box<dyn std::error::Error>> {
    let content = widget.without_key();
    let hwnd = match content {
        Widget::Button {
            text, button_style, ..
        } => button::create_button_hwnd(parent, text, *button_style)?,
        Widget::Label { text, .. } => label::create_label_hwnd(parent, text)?,
        Widget::TextEdit {
            text, edit_style, ..
        } => edit::create_edit_hwnd(parent, text, *edit_style)?,
        Widget::ListBox {
            items, selected, ..
        } => listbox::create_listbox_hwnd(parent, items, *selected)?,
        Widget::ComboBox {
            items,
            combo_style,
            selected,
            ..
        } => combobox::create_combobox_hwnd(parent, items, *combo_style, *selected)?,
        Widget::ComboBoxEx {
            items, selected, ..
        } => comboex::create_comboex_hwnd(parent, items, *selected)?,
        Widget::DateTime { format, value, .. } => {
            datetime::create_datetime_hwnd(parent, *format, *value)?
        }
        Widget::CheckBox {
            text,
            check_state,
            checkbox_style,
            ..
        } => checkbox::create_checkbox_hwnd(parent, text, *check_state, *checkbox_style)?,
        Widget::RadioButton {
            text,
            checked,
            group,
            ..
        } => radiobutton::create_radiobutton_hwnd(parent, text, *checked, *group)?,
        Widget::GroupBox { text, .. } => groupbox::create_groupbox_hwnd(parent, text)?,
        Widget::Header {
            columns,
            header_style,
            ..
        } => header::create_header_hwnd(parent, columns, *header_style)?,
        Widget::TabControl {
            tabs,
            selected,
            tab_style,
            ..
        } => tabcontrol::create_tabcontrol_hwnd(parent, tabs, *selected, *tab_style)?,
        Widget::Toolbar {
            buttons,
            toolbar_style,
            ..
        } => toolbar::create_toolbar_hwnd(parent, buttons, *toolbar_style)?,
        Widget::Trackbar {
            min,
            max,
            position,
            page_size,
            selection,
            trackbar_style,
            ..
        } => trackbar::create_trackbar_hwnd(
            parent,
            *min,
            *max,
            *position,
            *page_size,
            *selection,
            *trackbar_style,
        )?,
        Widget::ProgressBar {
            min,
            max,
            position,
            state,
            progress_style,
            ..
        } => {
            progress::create_progress_hwnd(parent, *min, *max, *position, *state, *progress_style)?
        }
        Widget::StatusBar {
            text, status_style, ..
        } => statusbar::create_statusbar_hwnd(parent, text, *status_style)?,
        Widget::ScrollBar {
            vertical,
            min,
            max,
            position,
            scroll_style,
            ..
        } => scrollbar::create_scrollbar_hwnd(
            parent,
            *vertical,
            *min,
            *max,
            *position,
            *scroll_style,
        )?,
        Widget::UpDown {
            min,
            max,
            position,
            updown_style,
            ..
        } => updown::create_updown_hwnd(parent, *min, *max, *position, *updown_style)?,
        Widget::ListView {
            columns,
            rows,
            selected,
            listview_style,
            ..
        } => listview::create_listview_hwnd(parent, columns, rows, *selected, *listview_style)?,
        Widget::TreeView {
            nodes,
            selected,
            treeview_style,
            ..
        } => treeview::create_treeview_hwnd(parent, nodes, *selected, *treeview_style)?,
        Widget::RichEdit { text, readonly, .. } => {
            richedit::create_richedit_hwnd(parent, text, *readonly)?
        }
        Widget::Image {
            path, image_style, ..
        } => image::create_image_hwnd(parent, path, *image_style)?,
        Widget::Column { .. } | Widget::Row { .. } => {
            return Err("containers have no HWND".into());
        }
        Widget::None | Widget::Keyed { .. } => return Err("Widget has no HWND".into()),
    };

    if !content.is_enabled() {
        unsafe {
            let _ = EnableWindow(hwnd, false);
        }
    }
    if !content.is_visible() {
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }

    Ok(hwnd)
}

pub(crate) fn update_hwnd<Msg>(hwnd: HWND, old: &Widget<Msg>, new: &Widget<Msg>) {
    let old = old.without_key();
    let new = new.without_key();
    if old.is_enabled() != new.is_enabled() {
        unsafe {
            let _ = EnableWindow(hwnd, new.is_enabled());
        }
    }
    if old.is_visible() != new.is_visible() {
        unsafe {
            let _ = ShowWindow(hwnd, if new.is_visible() { SW_SHOW } else { SW_HIDE });
        }
    }
    match (old, new) {
        (Widget::Button { .. }, Widget::Button { .. }) => {
            button::update_button_hwnd(hwnd, old, new);
        }
        (Widget::Label { .. }, Widget::Label { .. }) => {
            label::update_label_hwnd(hwnd, old, new);
        }
        (Widget::TextEdit { .. }, Widget::TextEdit { .. }) => {
            edit::update_edit_hwnd(hwnd, old, new);
        }
        (Widget::ListBox { .. }, Widget::ListBox { .. }) => {
            listbox::update_listbox_hwnd(hwnd, old, new);
        }
        (Widget::ComboBox { .. }, Widget::ComboBox { .. }) => {
            combobox::update_combobox_hwnd(hwnd, old, new);
        }
        (Widget::ComboBoxEx { .. }, Widget::ComboBoxEx { .. }) => {
            comboex::update_comboex_hwnd(hwnd, old, new);
        }
        (Widget::DateTime { .. }, Widget::DateTime { .. }) => {
            datetime::update_datetime_hwnd(hwnd, old, new);
        }
        (Widget::CheckBox { .. }, Widget::CheckBox { .. }) => {
            checkbox::update_checkbox_hwnd(hwnd, old, new);
        }
        (Widget::RadioButton { .. }, Widget::RadioButton { .. }) => {
            radiobutton::update_radiobutton_hwnd(hwnd, old, new);
        }
        (Widget::GroupBox { .. }, Widget::GroupBox { .. }) => {
            groupbox::update_groupbox_hwnd(hwnd, old, new);
        }
        (Widget::Header { .. }, Widget::Header { .. }) => {
            header::update_header_hwnd(hwnd, old, new);
        }
        (Widget::TabControl { .. }, Widget::TabControl { .. }) => {
            tabcontrol::update_tabcontrol_hwnd(hwnd, old, new);
        }
        (Widget::Toolbar { .. }, Widget::Toolbar { .. }) => {
            toolbar::update_toolbar_hwnd(hwnd, old, new);
        }
        (Widget::Trackbar { .. }, Widget::Trackbar { .. }) => {
            trackbar::update_trackbar_hwnd(hwnd, old, new);
        }
        (Widget::ProgressBar { .. }, Widget::ProgressBar { .. }) => {
            progress::update_progress_hwnd(hwnd, old, new);
        }
        (Widget::StatusBar { .. }, Widget::StatusBar { .. }) => {
            statusbar::update_statusbar_hwnd(hwnd, old, new);
        }
        (Widget::ScrollBar { .. }, Widget::ScrollBar { .. }) => {
            scrollbar::update_scrollbar_hwnd(hwnd, old, new);
        }
        (Widget::UpDown { .. }, Widget::UpDown { .. }) => {
            updown::update_updown_hwnd(hwnd, old, new);
        }
        (Widget::ListView { .. }, Widget::ListView { .. }) => {
            listview::update_listview_hwnd(hwnd, old, new);
        }
        (Widget::TreeView { .. }, Widget::TreeView { .. }) => {
            treeview::update_treeview_hwnd(hwnd, old, new);
        }
        (Widget::RichEdit { .. }, Widget::RichEdit { .. }) => {
            richedit::update_richedit_hwnd(hwnd, old, new);
        }
        (Widget::Image { .. }, Widget::Image { .. }) => {
            image::update_image_hwnd(hwnd, old, new);
        }
        _ => {}
    }
}
