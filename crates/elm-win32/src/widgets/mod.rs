pub mod button;
pub(crate) mod canvas;
pub mod checkbox;
pub mod combobox;
pub mod comboex;
pub mod datetime;
pub mod edit;
pub mod groupbox;
pub mod header;
pub mod hotkey;
pub mod image;
pub mod ipaddress;
pub mod label;
pub mod listbox;
pub mod listview;
pub mod monthcalendar;
pub mod progress;
pub mod radiobutton;
pub mod richedit;
pub mod scrollbar;
pub mod scrollview;
pub mod statusbar;
pub mod syslink;
pub mod tabcontrol;
pub mod toolbar;
pub mod trackbar;
pub mod treeview;
pub mod updown;

use crate::widget::Widget;
use windows::Win32::Foundation::{HINSTANCE, HWND};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, SW_HIDE, SW_SHOW, ShowWindow, WINDOW_EX_STYLE, WINDOW_STYLE, WS_CHILD,
    WS_VISIBLE,
};
use windows::core::{HSTRING, PCWSTR};

/// Create one child control. `style` carries the control-specific flags;
/// `WS_CHILD | WS_VISIBLE` are added here so every native control starts in
/// the same state. The initial size is a placeholder — the layout engine
/// assigns the real rectangle after creation.
pub(crate) fn create_child(
    parent: HWND,
    class: PCWSTR,
    text: &str,
    style: u32,
    width: i32,
    height: i32,
) -> windows::core::Result<HWND> {
    create_child_ex(
        parent,
        WINDOW_EX_STYLE::default(),
        class,
        text,
        style,
        width,
        height,
    )
}

/// Like [`create_child`], with an explicit extended window style.
pub(crate) fn create_child_ex(
    parent: HWND,
    ex_style: WINDOW_EX_STYLE,
    class: PCWSTR,
    text: &str,
    style: u32,
    width: i32,
    height: i32,
) -> windows::core::Result<HWND> {
    let hinstance = HINSTANCE(unsafe { GetModuleHandleW(None)?.0 });
    let text = HSTRING::from(text);
    unsafe {
        CreateWindowExW(
            ex_style,
            class,
            &text,
            WINDOW_STYLE(style | WS_CHILD.0 | WS_VISIBLE.0),
            0,
            0,
            width,
            height,
            Some(parent),
            None,
            Some(hinstance),
            None,
        )
    }
}

/// Create the native control behind `widget`.
///
/// Creation failures are fatal in this framework: the reconciler runs inside
/// `WM_*` handlers, where a missing control has no recovery path, so the
/// error is reported as one panic at this single boundary.
pub(crate) fn create_hwnd<Msg>(parent: HWND, widget: &Widget<Msg>) -> HWND {
    create_hwnd_inner(parent, widget)
        .unwrap_or_else(|error| panic!("failed to create native control: {error}"))
}

fn create_hwnd_inner<Msg>(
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
        Widget::Canvas { draw, .. } => canvas::create_canvas_hwnd(parent, draw)?,
        Widget::MonthCalendar { value, .. } => {
            monthcalendar::create_monthcalendar_hwnd(parent, *value)?
        }
        Widget::HotKey { hotkey, .. } => hotkey::create_hotkey_hwnd(parent, *hotkey)?,
        Widget::IpAddress { value, bounds, .. } => {
            ipaddress::create_ipaddress_hwnd(parent, *value, bounds.w)?
        }
        Widget::SysLink { text, .. } => syslink::create_syslink_hwnd(parent, text)?,
        Widget::ScrollView { .. } => scrollview::create_scrollview_hwnd(parent)?,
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

/// Dispatch an in-place update to the control module that owns the variant.
macro_rules! update_controls {
    ($hwnd:ident, $old:ident, $new:ident; $($variant:ident => $module:ident :: $update:ident),* $(,)?) => {
        match ($old, $new) {
            $(
                (Widget::$variant { .. }, Widget::$variant { .. }) => {
                    $module::$update($hwnd, $old, $new);
                }
            )*
            _ => {}
        }
    };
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
    update_controls!(
        hwnd,
        old,
        new;
        Button => button::update_button_hwnd,
        Label => label::update_label_hwnd,
        TextEdit => edit::update_edit_hwnd,
        ListBox => listbox::update_listbox_hwnd,
        ComboBox => combobox::update_combobox_hwnd,
        ComboBoxEx => comboex::update_comboex_hwnd,
        DateTime => datetime::update_datetime_hwnd,
        CheckBox => checkbox::update_checkbox_hwnd,
        RadioButton => radiobutton::update_radiobutton_hwnd,
        GroupBox => groupbox::update_groupbox_hwnd,
        Header => header::update_header_hwnd,
        TabControl => tabcontrol::update_tabcontrol_hwnd,
        Toolbar => toolbar::update_toolbar_hwnd,
        Trackbar => trackbar::update_trackbar_hwnd,
        ProgressBar => progress::update_progress_hwnd,
        StatusBar => statusbar::update_statusbar_hwnd,
        ScrollBar => scrollbar::update_scrollbar_hwnd,
        UpDown => updown::update_updown_hwnd,
        ListView => listview::update_listview_hwnd,
        TreeView => treeview::update_treeview_hwnd,
        RichEdit => richedit::update_richedit_hwnd,
        Image => image::update_image_hwnd,
        Canvas => canvas::update_canvas_hwnd,
        MonthCalendar => monthcalendar::update_monthcalendar_hwnd,
        HotKey => hotkey::update_hotkey_hwnd,
        IpAddress => ipaddress::update_ipaddress_hwnd,
        SysLink => syslink::update_syslink_hwnd,
        ScrollView => scrollview::update_scrollview_hwnd,
    );
}
