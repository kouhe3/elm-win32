use crate::layout::LayoutEngine;
use crate::menu::{Menu, build_menu};
use crate::reconciler::NodeTree;
use crate::style::{CheckBoxStyle, KeyCombination, Rect};
use crate::widget::{ToggleHandler, Widget};
use crate::widgets;
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Receiver, Sender};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateSolidBrush, DeleteObject, HBRUSH, HFONT, HGDIOBJ, SetBkColor, SetTextColor,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::BOOL;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct HwndKey(isize);

impl From<HWND> for HwndKey {
    fn from(h: HWND) -> Self {
        HwndKey(h.0 as isize)
    }
}

/// Private message a worker thread posts after queueing an `Effect::Perform`
/// result, so a blocked `GetMessageW` wakes up to drain the channel. It
/// carries no payload and falls through to `DefWindowProcW`.
const WM_APP_PERFORM: u32 = WM_APP + 1;

enum WidgetAction<Msg> {
    Click(Msg),
    Change(fn(String) -> Msg),
    SelectListBox(fn(usize) -> Msg),
    SelectComboBox(fn(usize) -> Msg),
    EditComboBox(fn(String) -> Msg),
    SelectComboBoxEx(fn(usize) -> Msg),
    DateTimeChange(fn(u16, u16, u16, u16, u16, u16) -> Msg),
    HeaderColumnClick(fn(usize) -> Msg),
    TabChange(fn(usize) -> Msg),
    ToolbarButtonClick(fn(usize) -> Msg),
    TrackbarMove(fn(i32) -> Msg),
    ScrollBarMove(fn(i32) -> Msg),
    UpDownChange(fn(i32) -> Msg),
    ListViewSelect(fn(usize) -> Msg),
    ListViewDoubleClick(fn(usize) -> Msg),
    ListViewColumnClick(fn(usize) -> Msg),
    TreeSelect(fn(usize) -> Msg),
    MonthCalendarSelect(fn(u16, u16, u16) -> Msg),
    HotKeyChange(fn(KeyCombination) -> Msg),
    IpAddressChange(fn([u8; 4]) -> Msg),
    SysLinkClick(fn(usize) -> Msg),
    Toggle {
        f: ToggleHandler<Msg>,
        auto: bool,
        three_state: bool,
    },
}

struct EditColors {
    text_color: COLORREF,
    bg_color: COLORREF,
    bg_brush: Option<isize>,
}

#[derive(Default)]
struct ScrollState {
    offset: f32,
    page: f32,
    max_offset: f32,
}

impl EditColors {
    fn release_brush(&mut self) {
        if let Some(brush) = self.bg_brush.take() {
            unsafe {
                let _ = DeleteObject(HGDIOBJ(HBRUSH(brush as *mut _).0));
            }
        }
    }
}

pub(crate) struct Runtime<Msg: Clone> {
    pub node_tree: NodeTree,
    pub root_hwnd: HWND,
    pub pending_msgs: Vec<Msg>,
    pub available_size: (f32, f32),
    pub dpi_factor: f32,
    pub needs_render: bool,
    prev_tree: Widget<Msg>,
    hwnd_to_action: HashMap<HwndKey, WidgetAction<Msg>>,
    hwnd_to_colors: HashMap<HwndKey, EditColors>,
    pub(crate) font: Option<HFONT>,
    pub(crate) prev_fg: HWND,
    pub(crate) close_msg: Option<Msg>,
    pub(crate) timer_msgs: HashMap<usize, Msg>,
    pub(crate) exit_code: i32,
    perform_tx: Sender<Msg>,
    perform_rx: Receiver<Msg>,
    menu: Option<HMENU>,
    menu_actions: HashMap<u16, Msg>,
    tooltip: Option<HWND>,
    tooltip_controls: HashSet<isize>,
    scrolls: HashMap<isize, ScrollState>,
    layout_engine: LayoutEngine,
}

impl<Msg: Clone + 'static> Runtime<Msg> {
    pub fn new(
        root_hwnd: HWND,
        available_size: (f32, f32),
        dpi_factor: f32,
        font: Option<HFONT>,
        prev_fg: HWND,
        close_msg: Option<Msg>,
    ) -> Self {
        let (perform_tx, perform_rx) = std::sync::mpsc::channel();
        Self {
            node_tree: NodeTree::new(),
            root_hwnd,
            pending_msgs: Vec::new(),
            available_size,
            dpi_factor,
            needs_render: false,
            prev_tree: Widget::None,
            hwnd_to_action: HashMap::new(),
            hwnd_to_colors: HashMap::new(),
            font,
            prev_fg,
            close_msg,
            timer_msgs: HashMap::new(),
            exit_code: 0,
            perform_tx,
            perform_rx,
            menu: None,
            menu_actions: HashMap::new(),
            tooltip: None,
            tooltip_controls: HashSet::new(),
            scrolls: HashMap::new(),
            layout_engine: LayoutEngine::new(),
        }
    }

    pub fn handle_timer(&mut self, id: usize) {
        if let Some(msg) = self.timer_msgs.remove(&id) {
            unsafe {
                let _ = KillTimer(Some(self.root_hwnd), id);
            }
            self.pending_msgs.push(msg);
        }
    }

    /// Run `work` on a worker thread and deliver its message to the loop.
    ///
    /// The worker sends the result through the channel first and only then
    /// posts `WM_APP_PERFORM`, so the wake-up can never arrive before the
    /// message it refers to.
    pub(crate) fn spawn_perform(&self, work: Box<dyn FnOnce() -> Msg + Send + 'static>)
    where
        Msg: Send + 'static,
    {
        let tx = self.perform_tx.clone();
        let raw_hwnd = self.root_hwnd.0 as isize;
        std::thread::Builder::new()
            .name("elm-win32-perform".into())
            .spawn(move || {
                let msg = work();
                if tx.send(msg).is_ok() {
                    let hwnd = HWND(raw_hwnd as *mut _);
                    let _ =
                        unsafe { PostMessageW(Some(hwnd), WM_APP_PERFORM, WPARAM(0), LPARAM(0)) };
                }
            })
            .expect("failed to spawn worker thread for Cmd::perform");
    }

    /// Move every message a worker thread has delivered into the queue the
    /// message loop drains.
    pub(crate) fn drain_perform_msgs(&mut self) {
        loop {
            match self.perform_rx.try_recv() {
                Ok(msg) => self.pending_msgs.push(msg),
                Err(_) => break,
            }
        }
    }

    pub fn request_close(&mut self) -> bool {
        match self.close_msg.clone() {
            Some(msg) => {
                self.pending_msgs.push(msg);
                true
            }
            None => false,
        }
    }

    pub fn render(&mut self, new_tree: &Widget<Msg>, menu: &Menu<Msg>) {
        self.rebuild_menu(menu);
        self.node_tree
            .reconcile(self.root_hwnd, Some(&self.prev_tree), new_tree, self.font);
        self.apply_layout(new_tree);
        self.build_action_map(new_tree);
        self.sync_tooltips(new_tree);
        self.prev_tree = new_tree.clone();
        self.needs_render = false;
    }

    fn rebuild_menu(&mut self, menu: &Menu<Msg>) {
        let old = self.menu.take();
        if menu.is_empty() {
            if old.is_some() {
                unsafe {
                    let _ = SetMenu(self.root_hwnd, None);
                }
                if let Some(old) = old {
                    unsafe {
                        let _ = DestroyMenu(old);
                    }
                }
                self.menu_actions.clear();
            }
            return;
        }

        let (hmenu, actions) = build_menu(menu);
        unsafe {
            let _ = SetMenu(self.root_hwnd, Some(hmenu));
        }
        if let Some(old) = old {
            unsafe {
                let _ = DestroyMenu(old);
            }
        }
        self.menu = Some(hmenu);
        self.menu_actions = actions;
    }

    fn apply_layout(&mut self, tree: &Widget<Msg>) {
        Self::layout_and_position(
            &mut self.layout_engine,
            &self.node_tree,
            self.available_size,
            self.dpi_factor,
            self.font,
            &mut self.scrolls,
            tree,
        );
    }

    /// Recompute and re-apply layout for the previous tree (resize, DPI change).
    fn reapply_prev_layout(&mut self) {
        Self::layout_and_position(
            &mut self.layout_engine,
            &self.node_tree,
            self.available_size,
            self.dpi_factor,
            self.font,
            &mut self.scrolls,
            &self.prev_tree,
        );
    }

    fn layout_and_position(
        layout_engine: &mut LayoutEngine,
        node_tree: &NodeTree,
        available_size: (f32, f32),
        dpi_factor: f32,
        font: Option<HFONT>,
        scrolls: &mut HashMap<isize, ScrollState>,
        tree: &Widget<Msg>,
    ) {
        let rects = layout_engine.compute(
            tree,
            available_size.0 / dpi_factor,
            available_size.1 / dpi_factor,
            font,
            dpi_factor,
        );
        let mut pos = 0usize;
        let mut seen = HashSet::new();
        Self::apply_bounds_recursive(
            tree,
            node_tree,
            dpi_factor,
            &rects,
            &mut pos,
            (0.0, 0.0),
            scrolls,
            &mut seen,
        );
        scrolls.retain(|key, _| seen.contains(key));
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_bounds_recursive(
        widget: &Widget<Msg>,
        node_tree: &crate::reconciler::NodeTree,
        dpi_factor: f32,
        rects: &[Rect],
        pos: &mut usize,
        translate: (f32, f32),
        scrolls: &mut HashMap<isize, ScrollState>,
        seen: &mut HashSet<isize>,
    ) {
        let widget = widget.without_key();
        let current_pos = *pos;
        *pos += 1;

        if let Widget::ScrollView { .. } = widget {
            let Some(node) = node_tree.get_by_position(current_pos) else {
                return;
            };
            let bounds = rects.get(current_pos).copied().unwrap_or(widget.bounds());
            Self::place(node.hwnd, bounds, translate, dpi_factor);

            let mut bottom = bounds.y + bounds.h;
            for rect in rects
                .iter()
                .take(current_pos + node.subtree_len)
                .skip(current_pos + 1)
            {
                bottom = bottom.max(rect.y + rect.h);
            }
            let key = node.hwnd.0 as isize;
            seen.insert(key);
            let state = scrolls.entry(key).or_default();
            state.page = bounds.h;
            state.max_offset = (bottom - bounds.y - bounds.h).max(0.0);
            state.offset = state.offset.clamp(0.0, state.max_offset);
            set_scroll_info(node.hwnd, state);

            let child_translate = (-bounds.x, -bounds.y - state.offset);
            for child in widget.children() {
                Self::apply_bounds_recursive(
                    child,
                    node_tree,
                    dpi_factor,
                    rects,
                    pos,
                    child_translate,
                    scrolls,
                    seen,
                );
            }
            return;
        }

        if !widget.is_container()
            && !matches!(widget, Widget::None)
            && let Some(node) = node_tree.get_by_position(current_pos)
        {
            let bounds = rects.get(current_pos).copied().unwrap_or(widget.bounds());
            Self::place(node.hwnd, bounds, translate, dpi_factor);
        }

        if widget.is_container() {
            for child in widget.children() {
                Self::apply_bounds_recursive(
                    child, node_tree, dpi_factor, rects, pos, translate, scrolls, seen,
                );
            }
        }
    }

    fn place(hwnd: HWND, bounds: Rect, translate: (f32, f32), dpi_factor: f32) {
        // Scale the edges, not the size: adjacent widgets then land on the
        // same device boundary at fractional DPI (125%) instead of leaving
        // a one-pixel gap or overlap.
        let left = ((bounds.x + translate.0) * dpi_factor) as i32;
        let top = ((bounds.y + translate.1) * dpi_factor) as i32;
        let right = ((bounds.x + bounds.w + translate.0) * dpi_factor) as i32;
        let bottom = ((bounds.y + bounds.h + translate.1) * dpi_factor) as i32;
        let _ = unsafe {
            SetWindowPos(
                hwnd,
                None,
                left,
                top,
                right - left,
                bottom - top,
                SWP_NOACTIVATE | SWP_NOZORDER,
            )
        };
    }

    fn build_action_map(&mut self, widget: &Widget<Msg>) {
        self.hwnd_to_action.clear();
        let mut old_colors = std::mem::take(&mut self.hwnd_to_colors);
        let mut pos = 0usize;
        self.build_action_map_recursive(widget, &mut pos, &mut old_colors);
        for colors in old_colors.values_mut() {
            colors.release_brush();
        }
    }

    fn build_action_map_recursive(
        &mut self,
        widget: &Widget<Msg>,
        pos: &mut usize,
        old_colors: &mut HashMap<HwndKey, EditColors>,
    ) {
        let current_pos = *pos;
        *pos += 1;
        let widget = widget.without_key();

        if let Some(node) = self.node_tree.get_by_position(current_pos) {
            let key = HwndKey::from(node.hwnd);

            if let Widget::Button {
                on_click: Some(msg),
                ..
            } = widget
            {
                self.hwnd_to_action
                    .insert(key, WidgetAction::Click(msg.clone()));
            }

            if let Widget::TextEdit {
                on_change: Some(f), ..
            } = widget
            {
                self.hwnd_to_action.insert(key, WidgetAction::Change(*f));
            }
            if let Widget::RichEdit {
                on_change: Some(f), ..
            } = widget
            {
                self.hwnd_to_action.insert(key, WidgetAction::Change(*f));
            }
            if let Widget::TextEdit {
                text_color: Some(text_color),
                bg_color: Some(bg_color),
                ..
            } = widget
            {
                let mut colors = old_colors.remove(&key).unwrap_or(EditColors {
                    text_color: COLORREF(*text_color),
                    bg_color: COLORREF(*bg_color),
                    bg_brush: None,
                });
                if colors.text_color != COLORREF(*text_color)
                    || colors.bg_color != COLORREF(*bg_color)
                {
                    colors.release_brush();
                    colors.text_color = COLORREF(*text_color);
                    colors.bg_color = COLORREF(*bg_color);
                }
                self.hwnd_to_colors.insert(key, colors);
            }

            if let Widget::ListBox {
                on_select: Some(f), ..
            } = widget
            {
                self.hwnd_to_action
                    .insert(key, WidgetAction::SelectListBox(*f));
            }

            if let Widget::ComboBox {
                on_select: Some(f), ..
            } = widget
            {
                self.hwnd_to_action
                    .insert(key, WidgetAction::SelectComboBox(*f));
            }

            if let Widget::ComboBox {
                on_edit_change: Some(f),
                ..
            } = widget
            {
                self.hwnd_to_action
                    .insert(key, WidgetAction::EditComboBox(*f));
            }

            if let Widget::ComboBoxEx {
                on_select: Some(f), ..
            } = widget
            {
                self.hwnd_to_action
                    .insert(key, WidgetAction::SelectComboBoxEx(*f));
            }

            if let Widget::DateTime {
                on_change: Some(f), ..
            } = widget
            {
                self.hwnd_to_action
                    .insert(key, WidgetAction::DateTimeChange(*f));
            }

            if let Widget::Header {
                on_column_click: Some(f),
                ..
            } = widget
            {
                self.hwnd_to_action
                    .insert(key, WidgetAction::HeaderColumnClick(*f));
            }

            if let Widget::TabControl {
                on_tab_change: Some(f),
                ..
            } = widget
            {
                self.hwnd_to_action.insert(key, WidgetAction::TabChange(*f));
            }

            if let Widget::Toolbar {
                on_button_click: Some(f),
                ..
            } = widget
            {
                self.hwnd_to_action
                    .insert(key, WidgetAction::ToolbarButtonClick(*f));
            }
            if let Widget::Trackbar {
                on_change: Some(f), ..
            } = widget
            {
                self.hwnd_to_action
                    .insert(key, WidgetAction::TrackbarMove(*f));
            }
            if let Widget::ScrollBar {
                on_change: Some(f), ..
            } = widget
            {
                self.hwnd_to_action
                    .insert(key, WidgetAction::ScrollBarMove(*f));
            }
            if let Widget::UpDown {
                on_change: Some(f), ..
            } = widget
            {
                self.hwnd_to_action
                    .insert(key, WidgetAction::UpDownChange(*f));
            }
            if let Widget::ListView {
                on_select: Some(f), ..
            } = widget
            {
                self.hwnd_to_action
                    .insert(key, WidgetAction::ListViewSelect(*f));
            }
            if let Widget::ListView {
                on_double_click: Some(f),
                ..
            } = widget
            {
                self.hwnd_to_action
                    .insert(key, WidgetAction::ListViewDoubleClick(*f));
            }
            if let Widget::ListView {
                on_column_click: Some(f),
                ..
            } = widget
            {
                self.hwnd_to_action
                    .insert(key, WidgetAction::ListViewColumnClick(*f));
            }
            if let Widget::TreeView {
                on_select: Some(f), ..
            } = widget
            {
                self.hwnd_to_action
                    .insert(key, WidgetAction::TreeSelect(*f));
            }
            if let Widget::MonthCalendar {
                on_select: Some(f), ..
            } = widget
            {
                self.hwnd_to_action
                    .insert(key, WidgetAction::MonthCalendarSelect(*f));
            }
            if let Widget::HotKey {
                on_change: Some(f), ..
            } = widget
            {
                self.hwnd_to_action
                    .insert(key, WidgetAction::HotKeyChange(*f));
            }
            if let Widget::IpAddress {
                on_change: Some(f), ..
            } = widget
            {
                self.hwnd_to_action
                    .insert(key, WidgetAction::IpAddressChange(*f));
            }
            if let Widget::SysLink {
                on_link_click: Some(f),
                ..
            } = widget
            {
                self.hwnd_to_action
                    .insert(key, WidgetAction::SysLinkClick(*f));
            }

            if let Widget::CheckBox {
                on_toggle: Some(f),
                checkbox_style,
                ..
            } = widget
            {
                let auto = matches!(
                    *checkbox_style,
                    s if s == CheckBoxStyle::Auto.win32_style()
                        || s == CheckBoxStyle::Auto3State.win32_style()
                );
                let three_state = matches!(
                    *checkbox_style,
                    s if s == CheckBoxStyle::ThreeState.win32_style()
                        || s == CheckBoxStyle::Auto3State.win32_style()
                );
                self.hwnd_to_action.insert(
                    key,
                    WidgetAction::Toggle {
                        f: f.clone(),
                        auto,
                        three_state,
                    },
                );
            }

            if let Widget::RadioButton {
                on_toggle: Some(f), ..
            } = widget
            {
                self.hwnd_to_action.insert(
                    key,
                    WidgetAction::Toggle {
                        f: f.clone(),
                        auto: true,
                        three_state: false,
                    },
                );
            }
        }

        if widget.is_container() {
            for child in widget.children() {
                self.build_action_map_recursive(child, pos, old_colors);
            }
        }
    }

    /// Create the shared tooltip window on first use.
    fn ensure_tooltip(&mut self) -> Option<HWND> {
        if let Some(hwnd) = self.tooltip {
            return Some(hwnd);
        }
        use windows::Win32::UI::Controls::{TOOLTIPS_CLASSW, TTS_ALWAYSTIP, TTS_NOPREFIX};
        let hinstance = windows::Win32::Foundation::HINSTANCE(
            unsafe { windows::Win32::System::LibraryLoader::GetModuleHandleW(None).ok()? }.0,
        );
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST,
                TOOLTIPS_CLASSW,
                None,
                WINDOW_STYLE(WS_POPUP.0 | TTS_ALWAYSTIP | TTS_NOPREFIX),
                0,
                0,
                0,
                0,
                None,
                None,
                Some(hinstance),
                None,
            )
            .ok()?
        };
        self.tooltip = Some(hwnd);
        Some(hwnd)
    }

    /// Keep the shared tooltip in sync with the controls' hover texts.
    fn sync_tooltips(&mut self, tree: &Widget<Msg>) {
        let mut targets = Vec::new();
        let mut pos = 0usize;
        Self::collect_tooltips(tree, &self.node_tree, &mut pos, &mut targets);

        if targets.is_empty() {
            if let Some(tooltip) = self.tooltip {
                for id in self.tooltip_controls.drain() {
                    delete_tool(tooltip, self.root_hwnd, id);
                }
            }
            return;
        }

        let Some(tooltip) = self.ensure_tooltip() else {
            return;
        };
        let mut seen = HashSet::with_capacity(targets.len());
        for (hwnd, text) in &targets {
            let id = hwnd.0 as isize;
            if self.tooltip_controls.insert(id) {
                add_tool(tooltip, self.root_hwnd, id, text);
            } else {
                update_tool(tooltip, self.root_hwnd, id, text);
            }
            seen.insert(id);
        }
        let stale: Vec<isize> = self.tooltip_controls.difference(&seen).copied().collect();
        for id in stale {
            self.tooltip_controls.remove(&id);
            delete_tool(tooltip, self.root_hwnd, id);
        }
    }

    fn collect_tooltips(
        widget: &Widget<Msg>,
        node_tree: &crate::reconciler::NodeTree,
        pos: &mut usize,
        out: &mut Vec<(HWND, String)>,
    ) {
        let current = *pos;
        *pos += 1;
        let widget = widget.without_key();
        if let Some(node) = node_tree.get_by_position(current)
            && let Some(text) = widget.tooltip()
        {
            out.push((node.hwnd, text.to_string()));
        }
        if widget.is_container() {
            for child in widget.children() {
                Self::collect_tooltips(child, node_tree, pos, out);
            }
        }
    }

    pub fn handle_ctlcolor_edit(&mut self, child_hwnd: HWND, hdc_wparam: WPARAM) -> LRESULT {
        if let Some(colors) = self.hwnd_to_colors.get_mut(&HwndKey::from(child_hwnd)) {
            unsafe {
                let hdc = windows::Win32::Graphics::Gdi::HDC(hdc_wparam.0 as *mut _);
                let _ = SetTextColor(hdc, colors.text_color);
                let _ = SetBkColor(hdc, colors.bg_color);
                if colors.bg_brush.is_none() {
                    let brush = CreateSolidBrush(colors.bg_color);
                    colors.bg_brush = Some(brush.0 as isize);
                }
                LRESULT(colors.bg_brush.unwrap_or(0))
            }
        } else {
            LRESULT(0)
        }
    }

    pub fn handle_command(&mut self, child_hwnd: HWND, code: u32, ctrl_id: u32) {
        if child_hwnd.is_invalid() {
            if let Some(msg) = self.menu_actions.get(&(ctrl_id as u16)) {
                self.pending_msgs.push(msg.clone());
            }
            return;
        }
        if let Some(action) = self.hwnd_to_action.get(&HwndKey::from(child_hwnd)) {
            match action {
                // Trackbar moves arrive via WM_HSCROLL/WM_VSCROLL -> handle_scroll
                WidgetAction::TrackbarMove(_f) => {}
                // Scroll bar moves arrive via WM_HSCROLL/WM_VSCROLL.
                WidgetAction::ScrollBarMove(_f) => {}
                // Up-down deltas arrive via WM_NOTIFY -> handle_notify.
                WidgetAction::UpDownChange(_f) => {}
                // List view and tree view events arrive via WM_NOTIFY.
                WidgetAction::ListViewSelect(_)
                | WidgetAction::ListViewDoubleClick(_)
                | WidgetAction::ListViewColumnClick(_)
                | WidgetAction::TreeSelect(_)
                | WidgetAction::MonthCalendarSelect(_)
                | WidgetAction::IpAddressChange(_)
                | WidgetAction::SysLinkClick(_) => {}
                WidgetAction::HotKeyChange(f) => {
                    if code == 0x0300 {
                        // EN_CHANGE
                        let key = widgets::hotkey::get_hotkey(child_hwnd);
                        self.pending_msgs.push(f(key));
                    }
                }
                WidgetAction::Click(msg) => self.pending_msgs.push(msg.clone()),
                WidgetAction::Change(f) => {
                    if code == 0x0300 {
                        // EN_CHANGE
                        let text = widgets::edit::get_edit_text(child_hwnd);
                        self.pending_msgs.push(f(text));
                    }
                }
                WidgetAction::SelectListBox(f) => {
                    if code == 1 {
                        // LBN_SELCHANGE
                        let idx = widgets::listbox::get_selected_index(child_hwnd);
                        self.pending_msgs.push(f(idx));
                    }
                }
                WidgetAction::SelectComboBox(f) => {
                    if code == 1 {
                        // CBN_SELCHANGE
                        let idx = widgets::combobox::get_selected_index(child_hwnd);
                        self.pending_msgs.push(f(idx));
                    }
                }
                WidgetAction::EditComboBox(f) => {
                    if code == 5 {
                        // CBN_EDITCHANGE
                        let text = widgets::combobox::get_edit_text(child_hwnd);
                        self.pending_msgs.push(f(text));
                    }
                }
                WidgetAction::SelectComboBoxEx(f) => {
                    if code == 1 {
                        // CBN_SELCHANGE
                        let idx = widgets::comboex::get_selected_index(child_hwnd);
                        self.pending_msgs.push(f(idx));
                    }
                }
                WidgetAction::DateTimeChange(_f) => {
                    // DateTime changes are handled via WM_NOTIFY -> handle_notify
                }
                WidgetAction::HeaderColumnClick(_f) => {
                    // Header column clicks are handled via WM_NOTIFY -> handle_notify
                }
                WidgetAction::TabChange(_f) => {
                    // Tab selection is handled via WM_NOTIFY -> handle_notify
                }
                WidgetAction::ToolbarButtonClick(f) => {
                    self.pending_msgs.push(f(ctrl_id as usize));
                }
                WidgetAction::Toggle {
                    f,
                    auto,
                    three_state,
                } => {
                    if code != 0 {
                        return;
                    }
                    let state = widgets::checkbox::get_checked(child_hwnd);
                    let new_state = if *auto {
                        state
                    } else if *three_state {
                        (state + 1) % 3
                    } else {
                        1 - state
                    };
                    self.pending_msgs.push(f.call(new_state));
                }
            }
        }
    }

    /// Trackbar moves arrive as WM_HSCROLL / WM_VSCROLL with lParam = child HWND.
    pub fn handle_scroll(&mut self, child_hwnd: HWND, code: i32) {
        let key = child_hwnd.0 as isize;
        if let Some(state) = self.scrolls.get_mut(&key) {
            let page = state.page;
            match code {
                c if c == SB_LINEUP.0 => state.offset -= 40.0,
                c if c == SB_LINEDOWN.0 => state.offset += 40.0,
                c if c == SB_PAGEUP.0 => state.offset -= (page - 40.0).max(40.0),
                c if c == SB_PAGEDOWN.0 => state.offset += (page - 40.0).max(40.0),
                c if c == SB_THUMBTRACK.0 || c == SB_THUMBPOSITION.0 => {
                    let mut info = SCROLLINFO {
                        cbSize: std::mem::size_of::<SCROLLINFO>() as u32,
                        fMask: SIF_TRACKPOS,
                        ..Default::default()
                    };
                    unsafe {
                        let _ = GetScrollInfo(child_hwnd, SB_VERT, &mut info);
                    }
                    state.offset = info.nTrackPos as f32;
                }
                _ => return,
            }
            state.offset = state.offset.clamp(0.0, state.max_offset);
            self.reapply_prev_layout();
            return;
        }
        match self.hwnd_to_action.get(&HwndKey::from(child_hwnd)) {
            Some(WidgetAction::TrackbarMove(f)) => {
                let pos = widgets::trackbar::get_position(child_hwnd);
                self.pending_msgs.push(f(pos));
            }
            Some(WidgetAction::ScrollBarMove(f)) => {
                let pos = widgets::scrollbar::get_position(child_hwnd);
                self.pending_msgs.push(f(pos));
            }
            _ => {}
        }
    }

    /// Wheel input scrolls the scroll view under the cursor.
    pub fn handle_wheel(&mut self, delta: i32) {
        let mut point = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut point);
        }
        let mut hwnd = unsafe { WindowFromPoint(point) };
        while !hwnd.is_invalid() {
            let key = hwnd.0 as isize;
            if let Some(state) = self.scrolls.get_mut(&key) {
                let step = (state.page / 3.0).max(40.0);
                state.offset =
                    (state.offset - delta as f32 / 120.0 * step).clamp(0.0, state.max_offset);
                self.reapply_prev_layout();
                return;
            }
            let parent = unsafe { GetParent(hwnd) };
            match parent {
                Ok(parent) if !parent.is_invalid() && parent.0 != hwnd.0 => hwnd = parent,
                _ => return,
            }
        }
    }

    pub fn handle_size(&mut self, width: i32, height: i32) {
        self.available_size = (width as f32, height as f32);
        self.reapply_prev_layout();
        self.needs_render = true;
    }

    pub fn handle_dpi_changed(&mut self, new_dpi: u32) {
        self.dpi_factor = new_dpi as f32 / 96.0;
        if let Some(font) = crate::program::ui_font(new_dpi) {
            self.replace_font(font);
        }
        self.reapply_prev_layout();
        self.needs_render = true;
    }

    /// Swap the UI font and push it to every child control already created.
    /// The old handle is only released after the children stop using it.
    fn replace_font(&mut self, new_font: HFONT) {
        let old = self.font.replace(new_font);
        unsafe {
            let _ = EnumChildWindows(
                Some(self.root_hwnd),
                Some(apply_font_to_child),
                LPARAM(new_font.0 as isize),
            );
        }
        if let Some(old) = old {
            unsafe {
                let _ = DeleteObject(HGDIOBJ(old.0));
            }
        }
    }

    pub fn handle_notify(&mut self, child_hwnd: HWND, code: u32, lparam: LPARAM) {
        use windows::Win32::UI::Controls::DTN_DATETIMECHANGE;
        use windows::Win32::UI::Controls::HDN_ITEMCLICK;
        use windows::Win32::UI::Controls::IPN_FIELDCHANGED;
        use windows::Win32::UI::Controls::LVIF_STATE;
        use windows::Win32::UI::Controls::LVIS_SELECTED;
        use windows::Win32::UI::Controls::LVN_COLUMNCLICK;
        use windows::Win32::UI::Controls::LVN_ITEMCHANGED;
        use windows::Win32::UI::Controls::MCN_SELECT;
        use windows::Win32::UI::Controls::NM_CLICK;
        use windows::Win32::UI::Controls::NM_DBLCLK;
        use windows::Win32::UI::Controls::NMITEMACTIVATE;
        use windows::Win32::UI::Controls::NMLINK;
        use windows::Win32::UI::Controls::NMLISTVIEW;
        use windows::Win32::UI::Controls::NMTREEVIEWW;
        use windows::Win32::UI::Controls::NMUPDOWN;
        use windows::Win32::UI::Controls::TCN_SELCHANGE;
        use windows::Win32::UI::Controls::TVN_SELCHANGED;
        use windows::Win32::UI::Controls::UDN_DELTAPOS;
        if let Some(action) = self.hwnd_to_action.get(&HwndKey::from(child_hwnd)) {
            if code == DTN_DATETIMECHANGE
                && let WidgetAction::DateTimeChange(f) = action
            {
                let (y, mo, d, h, mi, s) = widgets::datetime::get_systemtime(child_hwnd);
                self.pending_msgs.push(f(y, mo, d, h, mi, s));
            }
            if code == HDN_ITEMCLICK
                && let WidgetAction::HeaderColumnClick(f) = action
            {
                let nm_header =
                    unsafe { &*(lparam.0 as *const windows::Win32::UI::Controls::NMHEADERW) };
                self.pending_msgs.push(f(nm_header.iItem as usize));
            }
            if code == TCN_SELCHANGE
                && let WidgetAction::TabChange(f) = action
            {
                let idx = widgets::tabcontrol::get_selected_index(child_hwnd);
                self.pending_msgs.push(f(idx));
            }
            if code == UDN_DELTAPOS
                && let WidgetAction::UpDownChange(f) = action
            {
                let nm = unsafe { &*(lparam.0 as *const NMUPDOWN) };
                self.pending_msgs.push(f(nm.iPos + nm.iDelta));
            }
            if code == LVN_ITEMCHANGED
                && let WidgetAction::ListViewSelect(f) = action
            {
                let nm = unsafe { &*(lparam.0 as *const NMLISTVIEW) };
                if nm.iItem >= 0
                    && (nm.uChanged.0 & LVIF_STATE.0) != 0
                    && (nm.uNewState & LVIS_SELECTED.0) != 0
                    && (nm.uOldState & LVIS_SELECTED.0) == 0
                {
                    self.pending_msgs.push(f(nm.iItem as usize));
                }
            }
            if code == NM_DBLCLK
                && let WidgetAction::ListViewDoubleClick(f) = action
            {
                let nm = unsafe { &*(lparam.0 as *const NMITEMACTIVATE) };
                if nm.iItem >= 0 {
                    self.pending_msgs.push(f(nm.iItem as usize));
                }
            }
            if code == LVN_COLUMNCLICK
                && let WidgetAction::ListViewColumnClick(f) = action
            {
                let nm = unsafe { &*(lparam.0 as *const NMLISTVIEW) };
                self.pending_msgs.push(f(nm.iSubItem as usize));
            }
            if code == TVN_SELCHANGED
                && let WidgetAction::TreeSelect(f) = action
            {
                let nm = unsafe { &*(lparam.0 as *const NMTREEVIEWW) };
                if let Some(index) = widgets::treeview::selected_index(child_hwnd, nm.itemNew.hItem)
                {
                    self.pending_msgs.push(f(index));
                }
            }
            if code == MCN_SELECT
                && let WidgetAction::MonthCalendarSelect(f) = action
            {
                let (year, month, day) = widgets::monthcalendar::get_date(child_hwnd);
                self.pending_msgs.push(f(year, month, day));
            }
            if code == IPN_FIELDCHANGED
                && let WidgetAction::IpAddressChange(f) = action
            {
                self.pending_msgs
                    .push(f(widgets::ipaddress::get_address(child_hwnd)));
            }
            if code == NM_CLICK
                && let WidgetAction::SysLinkClick(f) = action
            {
                let nm = unsafe { &*(lparam.0 as *const NMLINK) };
                self.pending_msgs.push(f(nm.item.iLink as usize));
            }
        }
    }
}

/// Register `id` (a child HWND) with the shared tooltip window.
fn set_scroll_info(hwnd: HWND, state: &ScrollState) {
    use windows::Win32::UI::Controls::SetScrollInfo;
    let content = (state.page + state.max_offset).max(state.page);
    let info = SCROLLINFO {
        cbSize: std::mem::size_of::<SCROLLINFO>() as u32,
        fMask: SIF_RANGE | SIF_PAGE | SIF_POS,
        nMin: 0,
        nMax: content as i32,
        nPage: state.page.max(0.0) as u32,
        nPos: state.offset as i32,
        ..Default::default()
    };
    unsafe {
        let _ = SetScrollInfo(hwnd, SB_VERT, &info, true);
    }
}

/// Register `id` (a child HWND) with the shared tooltip window.
fn add_tool(tooltip: HWND, owner: HWND, id: isize, text: &str) {
    use windows::Win32::UI::Controls::{
        TOOLTIP_FLAGS, TTF_IDISHWND, TTF_SUBCLASS, TTM_ADDTOOLW, TTTOOLINFOW,
    };
    let mut buffer: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let mut info = TTTOOLINFOW {
        cbSize: std::mem::size_of::<TTTOOLINFOW>() as u32,
        uFlags: TOOLTIP_FLAGS(TTF_IDISHWND.0 | TTF_SUBCLASS.0),
        hwnd: owner,
        uId: id as usize,
        lpszText: windows::core::PWSTR(buffer.as_mut_ptr()),
        ..Default::default()
    };
    unsafe {
        SendMessageW(
            tooltip,
            TTM_ADDTOOLW,
            Some(WPARAM(0)),
            Some(LPARAM(std::ptr::from_mut(&mut info) as isize)),
        );
    }
}

/// Replace the text of an already registered tool.
fn update_tool(tooltip: HWND, owner: HWND, id: isize, text: &str) {
    use windows::Win32::UI::Controls::{TTM_UPDATETIPTEXTW, TTTOOLINFOW};
    let mut buffer: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let mut info = TTTOOLINFOW {
        cbSize: std::mem::size_of::<TTTOOLINFOW>() as u32,
        hwnd: owner,
        uId: id as usize,
        lpszText: windows::core::PWSTR(buffer.as_mut_ptr()),
        ..Default::default()
    };
    unsafe {
        SendMessageW(
            tooltip,
            TTM_UPDATETIPTEXTW,
            Some(WPARAM(0)),
            Some(LPARAM(std::ptr::from_mut(&mut info) as isize)),
        );
    }
}

/// Remove a tool whose control no longer exists.
fn delete_tool(tooltip: HWND, owner: HWND, id: isize) {
    use windows::Win32::UI::Controls::{TTM_DELTOOLW, TTTOOLINFOW};
    let mut info = TTTOOLINFOW {
        cbSize: std::mem::size_of::<TTTOOLINFOW>() as u32,
        hwnd: owner,
        uId: id as usize,
        ..Default::default()
    };
    unsafe {
        SendMessageW(
            tooltip,
            TTM_DELTOOLW,
            Some(WPARAM(0)),
            Some(LPARAM(std::ptr::from_mut(&mut info) as isize)),
        );
    }
}

unsafe extern "system" fn apply_font_to_child(hwnd: HWND, lparam: LPARAM) -> BOOL {
    unsafe {
        let font = lparam.0 as usize;
        let _ = SendMessageW(hwnd, WM_SETFONT, Some(WPARAM(font)), Some(LPARAM(1)));
    }
    BOOL(1)
}

impl<Msg: Clone> Drop for Runtime<Msg> {
    fn drop(&mut self) {
        if let Some(menu) = self.menu.take() {
            unsafe {
                let _ = DestroyMenu(menu);
            }
        }
        for colors in self.hwnd_to_colors.values_mut() {
            colors.release_brush();
        }
        if let Some(tooltip) = self.tooltip.take() {
            unsafe {
                let _ = DestroyWindow(tooltip);
            }
        }
        if let Some(font) = self.font.take() {
            unsafe {
                let _ = DeleteObject(HGDIOBJ(font.0));
            }
        }
    }
}

// ---- FFI-safe handle for WndProc ----

#[repr(C)]
pub(crate) struct RuntimeHandle {
    pub on_command: unsafe fn(data: *mut std::ffi::c_void, child: HWND, code: u32, ctrl_id: u32),
    pub on_scroll: unsafe fn(data: *mut std::ffi::c_void, child: HWND, code: i32),
    pub on_wheel: unsafe fn(data: *mut std::ffi::c_void, delta: i32),
    pub on_notify: unsafe fn(data: *mut std::ffi::c_void, child: HWND, code: u32, lparam: LPARAM),
    pub on_ctlcolor_edit:
        unsafe fn(data: *mut std::ffi::c_void, child: HWND, wparam: WPARAM) -> LRESULT,
    pub on_size: unsafe fn(data: *mut std::ffi::c_void, w: i32, h: i32),
    pub on_dpi_changed: unsafe fn(data: *mut std::ffi::c_void, dpi: u32),
    pub on_timer: unsafe fn(data: *mut std::ffi::c_void, id: usize),
    pub on_close: unsafe fn(data: *mut std::ffi::c_void) -> bool,
    pub on_destroy: unsafe fn(data: *mut std::ffi::c_void),
    pub data: *mut std::ffi::c_void,
}

impl RuntimeHandle {
    pub fn new<Msg: Clone + 'static>(runtime_ptr: *mut Runtime<Msg>) -> Box<Self> {
        Box::new(RuntimeHandle {
            on_command: Self::on_command_thunk::<Msg>,
            on_scroll: Self::on_scroll_thunk::<Msg>,
            on_wheel: Self::on_wheel_thunk::<Msg>,
            on_notify: Self::on_notify_thunk::<Msg>,
            on_ctlcolor_edit: Self::on_ctlcolor_edit_thunk::<Msg>,
            on_size: Self::on_size_thunk::<Msg>,
            on_dpi_changed: Self::on_dpi_changed_thunk::<Msg>,
            on_timer: Self::on_timer_thunk::<Msg>,
            on_close: Self::on_close_thunk::<Msg>,
            on_destroy: Self::on_destroy_thunk::<Msg>,
            data: runtime_ptr as *mut std::ffi::c_void,
        })
    }

    unsafe fn on_command_thunk<Msg: Clone + 'static>(
        data: *mut std::ffi::c_void,
        child: HWND,
        code: u32,
        ctrl_id: u32,
    ) {
        unsafe {
            let rt = &mut *(data as *mut Runtime<Msg>);
            rt.handle_command(child, code, ctrl_id);
        }
    }

    unsafe fn on_notify_thunk<Msg: Clone + 'static>(
        data: *mut std::ffi::c_void,
        child: HWND,
        code: u32,
        lparam: LPARAM,
    ) {
        unsafe {
            let rt = &mut *(data as *mut Runtime<Msg>);
            rt.handle_notify(child, code, lparam);
        }
    }

    unsafe fn on_scroll_thunk<Msg: Clone + 'static>(
        data: *mut std::ffi::c_void,
        child: HWND,
        code: i32,
    ) {
        unsafe {
            let rt = &mut *(data as *mut Runtime<Msg>);
            rt.handle_scroll(child, code);
        }
    }

    unsafe fn on_wheel_thunk<Msg: Clone + 'static>(data: *mut std::ffi::c_void, delta: i32) {
        unsafe {
            let rt = &mut *(data as *mut Runtime<Msg>);
            rt.handle_wheel(delta);
        }
    }

    unsafe fn on_ctlcolor_edit_thunk<Msg: Clone + 'static>(
        data: *mut std::ffi::c_void,
        child: HWND,
        wparam: WPARAM,
    ) -> LRESULT {
        unsafe {
            let rt = &mut *(data as *mut Runtime<Msg>);
            rt.handle_ctlcolor_edit(child, wparam)
        }
    }

    unsafe fn on_size_thunk<Msg: Clone + 'static>(data: *mut std::ffi::c_void, w: i32, h: i32) {
        unsafe {
            let rt = &mut *(data as *mut Runtime<Msg>);
            rt.handle_size(w, h);
        }
    }

    unsafe fn on_dpi_changed_thunk<Msg: Clone + 'static>(data: *mut std::ffi::c_void, dpi: u32) {
        unsafe {
            let rt = &mut *(data as *mut Runtime<Msg>);
            rt.handle_dpi_changed(dpi);
        }
    }

    unsafe fn on_timer_thunk<Msg: Clone + 'static>(data: *mut std::ffi::c_void, id: usize) {
        unsafe {
            let rt = &mut *(data as *mut Runtime<Msg>);
            rt.handle_timer(id);
        }
    }

    unsafe fn on_close_thunk<Msg: Clone + 'static>(data: *mut std::ffi::c_void) -> bool {
        unsafe {
            let rt = &mut *(data as *mut Runtime<Msg>);
            rt.request_close()
        }
    }

    unsafe fn on_destroy_thunk<Msg: Clone + 'static>(data: *mut std::ffi::c_void) {
        let rt = unsafe { &mut *(data as *mut Runtime<Msg>) };
        unsafe { PostQuitMessage(rt.exit_code) };
    }
}
