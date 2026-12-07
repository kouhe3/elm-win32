//! The declarative tree: [`Widget`], its variants, and the builder types that
//! produce them. [`Program::view`](crate::Program::view) returns one tree per
//! render; the runtime reconciles it against the previous tree and reuses
//! native controls instead of recreating them.

use crate::style::{Align, Edges, KeyCombination, LayoutStyle, Length, Style};
use crate::widgets::canvas::{CanvasContext, CanvasDraw};
use std::rc::Rc;

pub use crate::style::Rect;

/// A toggle callback. It is boxed so each checkbox/radio can capture its own
/// index while `Widget` stays cloneable.
#[derive(Clone)]
pub struct ToggleHandler<Msg>(Rc<dyn Fn(i32) -> Msg>);

impl<Msg> ToggleHandler<Msg> {
    /// Wrap a closing handler; it receives the control's new `BST_*` state.
    pub fn new(f: impl Fn(i32) -> Msg + 'static) -> Self {
        Self(Rc::new(f))
    }

    /// Invoke the handler with the control state reported by Win32.
    pub fn call(&self, state: i32) -> Msg {
        (self.0)(state)
    }
}

impl<Msg> std::fmt::Debug for ToggleHandler<Msg> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ToggleHandler")
    }
}

/// One node of the declarative UI tree.
///
/// Build nodes through the typed builders (for example [`Button::new`] or
/// [`Column::new`]) and convert them with `.into()`; constructing variants by
/// hand is possible but skips the builder defaults.
///
/// Reconciliation matches the new tree against the old one node by node:
/// keyed siblings are matched by [`KeyExt::key`], unkeyed siblings by
/// position, and a node whose variant changed is destroyed and recreated
/// rather than updated.
#[derive(Debug, Clone, Default)]
pub enum Widget<Msg> {
    /// Renders nothing and owns no native control. Useful as an empty branch
    /// or as the view result when there is nothing to show.
    #[default]
    None,
    /// A transparent identity wrapper. It contributes no layout or native node.
    Keyed {
        key: String,
        widget: Box<Widget<Msg>>,
    },
    /// Vertical flex container, built by [`Column`].
    Column {
        children: Vec<Widget<Msg>>,
        layout: LayoutStyle,
    },
    /// Horizontal flex container, built by [`Row`].
    Row {
        children: Vec<Widget<Msg>>,
        layout: LayoutStyle,
    },
    /// Vertically scrollable viewport, built by [`ScrollView`].
    ScrollView {
        children: Vec<Widget<Msg>>,
        layout: LayoutStyle,
    },
    /// Push button, built by [`Button`].
    Button {
        text: String,
        on_click: Option<Msg>,
        bounds: Rect,
        layout: LayoutStyle,
        button_style: u32,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Static text, built by [`Label`].
    Label {
        text: String,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Edit control, built by [`TextEdit`].
    TextEdit {
        text: String,
        on_change: Option<fn(String) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
        edit_style: u32,
        text_color: Option<u32>,
        bg_color: Option<u32>,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Single-selection list box, built by [`ListBox`].
    ListBox {
        items: Vec<String>,
        selected: Option<usize>,
        on_select: Option<fn(usize) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Combo box, built by [`ComboBox`].
    ComboBox {
        items: Vec<String>,
        selected: Option<usize>,
        on_select: Option<fn(usize) -> Msg>,
        on_edit_change: Option<fn(String) -> Msg>,
        combo_style: u32,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Extended combo box (`ComboBoxEx`), built by [`ComboBoxEx`].
    ComboBoxEx {
        items: Vec<String>,
        selected: Option<usize>,
        on_select: Option<fn(usize) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Date/time picker, built by [`DateTime`].
    #[allow(clippy::type_complexity)]
    DateTime {
        format: u32,
        value: Option<(u16, u16, u16, u16, u16, u16)>,
        on_change: Option<fn(u16, u16, u16, u16, u16, u16) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Check box, built by [`CheckBox`].
    CheckBox {
        text: String,
        check_state: i32,
        checkbox_style: u32,
        on_toggle: Option<ToggleHandler<Msg>>,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Radio button, built by [`RadioButton`].
    RadioButton {
        text: String,
        checked: bool,
        group: bool,
        on_toggle: Option<ToggleHandler<Msg>>,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Group box frame, built by [`GroupBox`].
    GroupBox {
        text: String,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Column header control, built by [`Header`].
    Header {
        columns: Vec<(String, f32)>,
        header_style: u32,
        on_column_click: Option<fn(usize) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Tab control, built by [`TabControl`].
    TabControl {
        tabs: Vec<String>,
        selected: Option<usize>,
        tab_style: u32,
        on_tab_change: Option<fn(usize) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Toolbar of text buttons, built by [`Toolbar`].
    Toolbar {
        buttons: Vec<String>,
        toolbar_style: u32,
        on_button_click: Option<fn(usize) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Horizontal trackbar (slider), built by [`Trackbar`].
    Trackbar {
        min: i32,
        max: i32,
        position: i32,
        page_size: Option<i32>,
        selection: Option<(i32, i32)>,
        trackbar_style: u32,
        on_change: Option<fn(i32) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Progress bar, built by [`ProgressBar`].
    ProgressBar {
        min: i32,
        max: i32,
        position: i32,
        state: u32,
        progress_style: u32,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Status bar, built by [`StatusBar`].
    StatusBar {
        text: String,
        status_style: u32,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Stand-alone scroll bar, built by [`ScrollBar`].
    ScrollBar {
        vertical: bool,
        min: i32,
        max: i32,
        position: i32,
        scroll_style: u32,
        on_change: Option<fn(i32) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Up-down (spinner) control, built by [`UpDown`].
    UpDown {
        min: i32,
        max: i32,
        position: i32,
        updown_style: u32,
        on_change: Option<fn(i32) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Report-mode list view, built by [`ListView`].
    ListView {
        columns: Vec<(String, f32)>,
        rows: Vec<Vec<String>>,
        selected: Option<usize>,
        listview_style: u32,
        on_select: Option<fn(usize) -> Msg>,
        on_double_click: Option<fn(usize) -> Msg>,
        on_column_click: Option<fn(usize) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Tree view, built by [`TreeView`].
    TreeView {
        nodes: Vec<TreeNode>,
        selected: Option<usize>,
        treeview_style: u32,
        on_select: Option<fn(usize) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Rich text edit control, built by [`RichEdit`].
    RichEdit {
        text: String,
        readonly: bool,
        on_change: Option<fn(String) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Bitmap image (`STATIC` with `SS_BITMAP`), built by [`Image`].
    Image {
        path: String,
        image_style: u32,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Month calendar, built by [`MonthCalendar`].
    MonthCalendar {
        value: Option<(u16, u16, u16)>,
        on_select: Option<fn(u16, u16, u16) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Custom-drawn surface, built by [`Canvas`].
    Canvas {
        draw: CanvasDraw,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Hot-key editor, built by [`HotKey`].
    HotKey {
        hotkey: Option<KeyCombination>,
        on_change: Option<fn(KeyCombination) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// IPv4 address editor, built by [`IpAddress`].
    IpAddress {
        value: [u8; 4],
        on_change: Option<fn([u8; 4]) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
    /// Hyperlink text (`SysLink`), built by [`SysLink`].
    SysLink {
        text: String,
        on_link_click: Option<fn(usize) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
        enabled: bool,
        visible: bool,
        tooltip: Option<String>,
    },
}

/// One node of a [`TreeView`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TreeNode {
    /// Text shown for this node.
    pub text: String,
    /// Child nodes, in display order.
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    /// Create a leaf node.
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            children: Vec::new(),
        }
    }

    /// Append a child node.
    pub fn child(mut self, node: TreeNode) -> Self {
        self.children.push(node);
        self
    }
}

/// Adds a stable logical identity to any builder or node.
///
/// The key only has to be unique among the children of one parent; a
/// duplicate panics before the native tree is touched. Reordering keyed
/// siblings moves their existing HWNDs, so native state such as focus, caret
/// and selection follows the key. Unkeyed nodes keep matching by position,
/// which is why dynamic lists should carry a business id in their keys and
/// messages.
pub trait KeyExt<Msg>: Into<Widget<Msg>> + Sized {
    /// Wrap `self` in a [`Widget::Keyed`] identity node.
    fn key(self, key: impl Into<String>) -> Widget<Msg> {
        Widget::Keyed {
            key: key.into(),
            widget: Box::new(self.into()),
        }
    }
}

macro_rules! impl_key_ext {
    ($($name:ident),+ $(,)?) => {
        $(impl<Msg> KeyExt<Msg> for $name<Msg> {})+
    };
}

impl_key_ext!(
    Column,
    Row,
    Button,
    Label,
    TextEdit,
    ListBox,
    ComboBox,
    CheckBox,
    RadioButton,
    GroupBox,
    ComboBoxEx,
    DateTime,
    Header,
    TabControl,
    Toolbar,
    Trackbar,
    ScrollView,
    Canvas,
    MonthCalendar,
    HotKey,
    IpAddress,
    SysLink
);

impl<Msg> KeyExt<Msg> for Widget<Msg> {}

impl<Msg> Widget<Msg> {
    /// The identity key of this node, if it has one.
    pub fn key_value(&self) -> Option<&str> {
        match self {
            Widget::Keyed { key, .. } => Some(key),
            _ => None,
        }
    }

    /// Strip any [`Widget::Keyed`] wrapper and return the inner node.
    pub fn without_key(&self) -> &Widget<Msg> {
        match self {
            Widget::Keyed { widget, .. } => widget.without_key(),
            _ => self,
        }
    }

    /// Split this node into its optional key and the unkeyed inner node.
    pub fn into_without_key(self) -> (Option<String>, Widget<Msg>) {
        match self {
            Widget::Keyed { key, widget } => {
                let (_, widget) = widget.into_without_key();
                (Some(key), widget)
            }
            widget => (None, widget),
        }
    }

    /// Whether this node is a [`Widget::Column`] or [`Widget::Row`].
    pub fn is_container(&self) -> bool {
        matches!(
            self.without_key(),
            Widget::Column { .. } | Widget::Row { .. } | Widget::ScrollView { .. }
        )
    }

    /// Child nodes of a container; empty for leaf nodes.
    pub fn children(&self) -> &[Widget<Msg>] {
        match self.without_key() {
            Widget::Column { children, .. }
            | Widget::Row { children, .. }
            | Widget::ScrollView { children, .. } => children,
            _ => &[],
        }
    }

    /// Whether two nodes share a variant. A node can only be updated in place
    /// when its creation-time native styles also match; the reconciler checks
    /// both and rebuilds the control otherwise.
    pub fn variant_eq(&self, other: &Self) -> bool {
        std::mem::discriminant(self.without_key()) == std::mem::discriminant(other.without_key())
    }

    /// Whether the two nodes use the same creation-time native styles.
    ///
    /// Most Win32 styles (`BS_*`, `CBS_*`, `ES_*`, `DTS_*`, `TCS_*`,
    /// `TBSTYLE_*`, `TBS_*`, ...) can only be set by `CreateWindowExW`. When
    /// they differ, reconciliation destroys and recreates the control instead
    /// of updating it in place.
    pub(crate) fn creation_style_eq(&self, other: &Self) -> bool {
        match (self.without_key(), other.without_key()) {
            (
                Widget::Button {
                    button_style: a, ..
                },
                Widget::Button {
                    button_style: b, ..
                },
            )
            | (Widget::TextEdit { edit_style: a, .. }, Widget::TextEdit { edit_style: b, .. })
            | (Widget::ComboBox { combo_style: a, .. }, Widget::ComboBox { combo_style: b, .. })
            | (Widget::DateTime { format: a, .. }, Widget::DateTime { format: b, .. })
            | (
                Widget::CheckBox {
                    checkbox_style: a, ..
                },
                Widget::CheckBox {
                    checkbox_style: b, ..
                },
            )
            | (
                Widget::Header {
                    header_style: a, ..
                },
                Widget::Header {
                    header_style: b, ..
                },
            )
            | (Widget::TabControl { tab_style: a, .. }, Widget::TabControl { tab_style: b, .. })
            | (
                Widget::Toolbar {
                    toolbar_style: a, ..
                },
                Widget::Toolbar {
                    toolbar_style: b, ..
                },
            )
            | (
                Widget::Trackbar {
                    trackbar_style: a, ..
                },
                Widget::Trackbar {
                    trackbar_style: b, ..
                },
            )
            | (
                Widget::ProgressBar {
                    progress_style: a, ..
                },
                Widget::ProgressBar {
                    progress_style: b, ..
                },
            )
            | (
                Widget::StatusBar {
                    status_style: a, ..
                },
                Widget::StatusBar {
                    status_style: b, ..
                },
            )
            | (
                Widget::UpDown {
                    updown_style: a, ..
                },
                Widget::UpDown {
                    updown_style: b, ..
                },
            )
            | (
                Widget::ListView {
                    listview_style: a, ..
                },
                Widget::ListView {
                    listview_style: b, ..
                },
            )
            | (
                Widget::TreeView {
                    treeview_style: a, ..
                },
                Widget::TreeView {
                    treeview_style: b, ..
                },
            ) => a == b,
            (Widget::Image { image_style: a, .. }, Widget::Image { image_style: b, .. }) => a == b,
            (Widget::RadioButton { group: a, .. }, Widget::RadioButton { group: b, .. }) => a == b,
            (
                Widget::ScrollBar {
                    scroll_style: a,
                    vertical: av,
                    ..
                },
                Widget::ScrollBar {
                    scroll_style: b,
                    vertical: bv,
                    ..
                },
            ) => a == b && av == bv,
            _ => true,
        }
    }

    /// Explicit bounds stored by the builder (non-zero only when `pos`/`size`
    /// were used); layout-computed rects live in the runtime instead.
    pub fn bounds(&self) -> Rect {
        match self.without_key() {
            Widget::Button { bounds, .. }
            | Widget::Label { bounds, .. }
            | Widget::TextEdit { bounds, .. }
            | Widget::ListBox { bounds, .. }
            | Widget::ComboBox { bounds, .. }
            | Widget::ComboBoxEx { bounds, .. }
            | Widget::DateTime { bounds, .. }
            | Widget::CheckBox { bounds, .. }
            | Widget::RadioButton { bounds, .. }
            | Widget::GroupBox { bounds, .. }
            | Widget::Header { bounds, .. }
            | Widget::TabControl { bounds, .. }
            | Widget::Toolbar { bounds, .. }
            | Widget::Trackbar { bounds, .. }
            | Widget::ProgressBar { bounds, .. }
            | Widget::StatusBar { bounds, .. }
            | Widget::ScrollBar { bounds, .. }
            | Widget::UpDown { bounds, .. }
            | Widget::ListView { bounds, .. }
            | Widget::TreeView { bounds, .. }
            | Widget::RichEdit { bounds, .. }
            | Widget::Image { bounds, .. }
            | Widget::Canvas { bounds, .. }
            | Widget::MonthCalendar { bounds, .. }
            | Widget::HotKey { bounds, .. }
            | Widget::IpAddress { bounds, .. }
            | Widget::SysLink { bounds, .. } => *bounds,
            Widget::None
            | Widget::Keyed { .. }
            | Widget::Column { .. }
            | Widget::Row { .. }
            | Widget::ScrollView { .. } => Rect::ZERO,
        }
    }

    /// The flex layout style attached to this node.
    pub fn layout_style(&self) -> LayoutStyle {
        match self.without_key() {
            Widget::Column { layout, .. }
            | Widget::Row { layout, .. }
            | Widget::ScrollView { layout, .. }
            | Widget::Button { layout, .. }
            | Widget::Label { layout, .. }
            | Widget::TextEdit { layout, .. }
            | Widget::ListBox { layout, .. }
            | Widget::ComboBox { layout, .. }
            | Widget::ComboBoxEx { layout, .. }
            | Widget::DateTime { layout, .. }
            | Widget::CheckBox { layout, .. }
            | Widget::RadioButton { layout, .. }
            | Widget::GroupBox { layout, .. }
            | Widget::Header { layout, .. }
            | Widget::TabControl { layout, .. }
            | Widget::Toolbar { layout, .. }
            | Widget::Trackbar { layout, .. }
            | Widget::ProgressBar { layout, .. }
            | Widget::StatusBar { layout, .. }
            | Widget::ScrollBar { layout, .. }
            | Widget::UpDown { layout, .. }
            | Widget::ListView { layout, .. }
            | Widget::TreeView { layout, .. }
            | Widget::RichEdit { layout, .. }
            | Widget::Image { layout, .. }
            | Widget::Canvas { layout, .. }
            | Widget::MonthCalendar { layout, .. }
            | Widget::HotKey { layout, .. }
            | Widget::IpAddress { layout, .. }
            | Widget::SysLink { layout, .. } => *layout,
            Widget::None | Widget::Keyed { .. } => LayoutStyle::default(),
        }
    }

    /// Whether the native control accepts input. Containers and empty nodes
    /// report `true`; they have no native control of their own.
    pub fn is_enabled(&self) -> bool {
        match self.without_key() {
            Widget::Button { enabled, .. }
            | Widget::Label { enabled, .. }
            | Widget::TextEdit { enabled, .. }
            | Widget::ListBox { enabled, .. }
            | Widget::ComboBox { enabled, .. }
            | Widget::ComboBoxEx { enabled, .. }
            | Widget::DateTime { enabled, .. }
            | Widget::CheckBox { enabled, .. }
            | Widget::RadioButton { enabled, .. }
            | Widget::GroupBox { enabled, .. }
            | Widget::Header { enabled, .. }
            | Widget::TabControl { enabled, .. }
            | Widget::Toolbar { enabled, .. }
            | Widget::Trackbar { enabled, .. }
            | Widget::ProgressBar { enabled, .. }
            | Widget::StatusBar { enabled, .. }
            | Widget::ScrollBar { enabled, .. }
            | Widget::UpDown { enabled, .. }
            | Widget::ListView { enabled, .. }
            | Widget::TreeView { enabled, .. }
            | Widget::RichEdit { enabled, .. }
            | Widget::Image { enabled, .. }
            | Widget::Canvas { enabled, .. }
            | Widget::MonthCalendar { enabled, .. }
            | Widget::HotKey { enabled, .. }
            | Widget::IpAddress { enabled, .. }
            | Widget::SysLink { enabled, .. } => *enabled,
            Widget::None
            | Widget::Keyed { .. }
            | Widget::Column { .. }
            | Widget::Row { .. }
            | Widget::ScrollView { .. } => true,
        }
    }

    /// Whether the native control is shown. Hiding keeps the node's layout
    /// slot; use [`Widget::None`] when a branch should not take space.
    pub fn is_visible(&self) -> bool {
        match self.without_key() {
            Widget::Button { visible, .. }
            | Widget::Label { visible, .. }
            | Widget::TextEdit { visible, .. }
            | Widget::ListBox { visible, .. }
            | Widget::ComboBox { visible, .. }
            | Widget::ComboBoxEx { visible, .. }
            | Widget::DateTime { visible, .. }
            | Widget::CheckBox { visible, .. }
            | Widget::RadioButton { visible, .. }
            | Widget::GroupBox { visible, .. }
            | Widget::Header { visible, .. }
            | Widget::TabControl { visible, .. }
            | Widget::Toolbar { visible, .. }
            | Widget::Trackbar { visible, .. }
            | Widget::ProgressBar { visible, .. }
            | Widget::StatusBar { visible, .. }
            | Widget::ScrollBar { visible, .. }
            | Widget::UpDown { visible, .. }
            | Widget::ListView { visible, .. }
            | Widget::TreeView { visible, .. }
            | Widget::RichEdit { visible, .. }
            | Widget::Image { visible, .. }
            | Widget::Canvas { visible, .. }
            | Widget::MonthCalendar { visible, .. }
            | Widget::HotKey { visible, .. }
            | Widget::IpAddress { visible, .. }
            | Widget::SysLink { visible, .. } => *visible,
            Widget::None
            | Widget::Keyed { .. }
            | Widget::Column { .. }
            | Widget::Row { .. }
            | Widget::ScrollView { .. } => true,
        }
    }

    /// Hover text for the shared tooltip control.
    pub fn tooltip(&self) -> Option<&str> {
        match self.without_key() {
            Widget::Button { tooltip, .. }
            | Widget::Label { tooltip, .. }
            | Widget::TextEdit { tooltip, .. }
            | Widget::ListBox { tooltip, .. }
            | Widget::ComboBox { tooltip, .. }
            | Widget::ComboBoxEx { tooltip, .. }
            | Widget::DateTime { tooltip, .. }
            | Widget::CheckBox { tooltip, .. }
            | Widget::RadioButton { tooltip, .. }
            | Widget::GroupBox { tooltip, .. }
            | Widget::Header { tooltip, .. }
            | Widget::TabControl { tooltip, .. }
            | Widget::Toolbar { tooltip, .. }
            | Widget::Trackbar { tooltip, .. }
            | Widget::ProgressBar { tooltip, .. }
            | Widget::StatusBar { tooltip, .. }
            | Widget::ScrollBar { tooltip, .. }
            | Widget::UpDown { tooltip, .. }
            | Widget::ListView { tooltip, .. }
            | Widget::TreeView { tooltip, .. }
            | Widget::RichEdit { tooltip, .. }
            | Widget::Image { tooltip, .. }
            | Widget::Canvas { tooltip, .. }
            | Widget::MonthCalendar { tooltip, .. }
            | Widget::HotKey { tooltip, .. }
            | Widget::IpAddress { tooltip, .. }
            | Widget::SysLink { tooltip, .. } => tooltip.as_deref(),
            Widget::None
            | Widget::Keyed { .. }
            | Widget::Column { .. }
            | Widget::Row { .. }
            | Widget::ScrollView { .. } => None,
        }
    }
}

// ---- Builder types ----

/// Vertical flex container.
///
/// Children stack top to bottom in declaration order. A fresh `Column` is
/// `width: Length::Fill` and `height: Auto`; free space is distributed by
/// [`flex_grow`](Column::flex_grow). Sizes are 96-dpi logical pixels.
///
/// ```
/// # use elm_win32::{Column, Label};
/// let column: Column<()> = Column::new()
///     .padding_all(8)
///     .spacing(4)
///     .push(Label::<()>::new("a"));
/// # let _ = column;
/// ```
pub struct Column<Msg> {
    children: Vec<Widget<Msg>>,
    layout: LayoutStyle,
}

/// Horizontal flex container.
///
/// Children sit left to right in declaration order. A fresh `Row` is
/// `width: Length::Fill` and `height: Auto`; free space is distributed by
/// [`flex_grow`](Row::flex_grow). Sizes are 96-dpi logical pixels.
pub struct Row<Msg> {
    children: Vec<Widget<Msg>>,
    layout: LayoutStyle,
}

/// Vertically scrollable viewport.
///
/// Children keep their intrinsic height and are clipped to the viewport; a
/// vertical scrollbar appears when they overflow. Wheel and scrollbar input
/// move the content without round-tripping through the model. Give it an
/// explicit height (or `flex_grow`) so there is a viewport to scroll.
///
/// ```
/// # use elm_win32::{Column, Label, ScrollView};
/// let view: ScrollView<()> = ScrollView::new()
///     .height(200.0)
///     .push(Label::<()>::new("first"))
///     .push(Label::<()>::new("second"));
/// # let _ = view;
/// ```
pub struct ScrollView<Msg> {
    children: Vec<Widget<Msg>>,
    layout: LayoutStyle,
}

/// Builder methods shared by [`Column`] and [`Row`]; the two differ only in
/// the widget variant they produce.
macro_rules! flex_builder {
    ($name:ident) => {
        impl<Msg> $name<Msg> {
            /// An empty container with `width: Length::Fill`.
            pub fn new() -> Self {
                Self {
                    children: Vec::new(),
                    layout: LayoutStyle {
                        width: Length::Fill,
                        ..Default::default()
                    },
                }
            }

            /// Append a child; builders convert through `Into<Widget<Msg>>`.
            pub fn push(mut self, widget: impl Into<Widget<Msg>>) -> Self {
                self.children.push(widget.into());
                self
            }

            /// Set both the row and column gap between children.
            pub fn spacing(mut self, s: impl Into<Length>) -> Self {
                let val = s.into();
                self.layout.gap_row = val;
                self.layout.gap_col = val;
                self
            }

            /// Alias for [`spacing`](Self::spacing).
            pub fn gap(self, g: impl Into<Length>) -> Self {
                self.spacing(g)
            }

            /// Per-side padding around the children.
            pub fn padding(mut self, p: Edges) -> Self {
                self.layout.padding = p;
                self
            }

            /// Uniform padding around the children.
            pub fn padding_all(mut self, p: impl Into<Length>) -> Self {
                self.layout.padding = Edges::all(p);
                self
            }

            /// Cross-axis alignment of children (`Start`, `Center`, `End`,
            /// `Stretch`; space-* values do not apply here).
            pub fn align_items(mut self, a: Align) -> Self {
                self.layout.align_items = Some(a);
                self
            }

            /// Main-axis distribution of children (`Start`/`Center`/`End`,
            /// `Stretch`, `SpaceBetween`, `SpaceAround`, `SpaceEvenly`).
            pub fn justify_content(mut self, j: Align) -> Self {
                self.layout.justify_content = Some(j);
                self
            }

            /// Container width; accepts pixels, percent or [`Length::Fill`].
            pub fn width(mut self, w: impl Into<Length>) -> Self {
                self.layout.width = w.into();
                self
            }

            /// Container height; accepts pixels, percent or [`Length::Fill`].
            pub fn height(mut self, h: impl Into<Length>) -> Self {
                self.layout.height = h.into();
                self
            }

            /// Share of the parent's free main-axis space (0.0 = fixed).
            pub fn flex_grow(mut self, g: f32) -> Self {
                self.layout.flex_grow = g;
                self
            }

            /// How much this container shrinks when space is tight.
            pub fn flex_shrink(mut self, s: f32) -> Self {
                self.layout.flex_shrink = s;
                self
            }
        }

        impl<Msg> Default for $name<Msg> {
            fn default() -> Self {
                Self::new()
            }
        }
    };
}

/// Adds the shared [`Style`] setters to every leaf builder. Each builder
/// stores its state in `style`, so the forwarding methods are identical for
/// all 22 native controls.
macro_rules! leaf_builder {
    ($($name:ident),* $(,)?) => {
        $(
            impl<Msg> $name<Msg> {
                /// Explicit width in logical pixels (or percent/fill).
                pub fn width(mut self, w: impl Into<Length>) -> Self {
                    self.style = self.style.width(w);
                    self
                }

                /// Explicit height in logical pixels (or percent/fill).
                pub fn height(mut self, h: impl Into<Length>) -> Self {
                    self.style = self.style.height(h);
                    self
                }

                /// Share of the parent's free main-axis space (0.0 = fixed).
                pub fn flex_grow(mut self, g: f32) -> Self {
                    self.style = self.style.flex_grow(g);
                    self
                }

                /// How much this control shrinks when space is tight.
                pub fn flex_shrink(mut self, s: f32) -> Self {
                    self.style = self.style.flex_shrink(s);
                    self
                }

                /// Override the parent's cross-axis alignment for this node.
                pub fn align_self(mut self, a: Align) -> Self {
                    self.style = self.style.align_self(a);
                    self
                }

                /// Adjust the shared [`Style`]: native style, colors, bounds.
                pub fn style(mut self, f: impl FnOnce(Style) -> Style) -> Self {
                    self.style = f(self.style);
                    self
                }

                /// Enable or disable the native control.
                pub fn enabled(mut self, enabled: bool) -> Self {
                    self.style = self.style.enabled(enabled);
                    self
                }

                /// Show or hide the native control while keeping its layout
                /// slot. Use [`Widget::None`] for a branch that should not
                /// take space.
                pub fn visible(mut self, visible: bool) -> Self {
                    self.style = self.style.visible(visible);
                    self
                }

                /// Set the hover text shown by the shared tooltip control.
                pub fn tooltip(mut self, text: &str) -> Self {
                    self.style = self.style.tooltip(text);
                    self
                }
            }
        )*
    };
}

flex_builder!(Column);
flex_builder!(Row);
flex_builder!(ScrollView);

impl<Msg> From<Column<Msg>> for Widget<Msg> {
    fn from(c: Column<Msg>) -> Self {
        Widget::Column {
            children: c.children,
            layout: c.layout,
        }
    }
}

impl<Msg> From<Row<Msg>> for Widget<Msg> {
    fn from(r: Row<Msg>) -> Self {
        Widget::Row {
            children: r.children,
            layout: r.layout,
        }
    }
}

impl<Msg> From<ScrollView<Msg>> for Widget<Msg> {
    fn from(view: ScrollView<Msg>) -> Self {
        Widget::ScrollView {
            children: view.children,
            layout: view.layout,
        }
    }
}

/// Push button.
///
/// `on_click` carries the message produced by a click; the button label and
/// all other properties come from the latest [`Widget`] the view returned.
/// When no explicit size is set, the control is measured to fit the label plus
/// the native dialog margins.
pub struct Button<Msg> {
    text: String,
    on_click: Option<Msg>,
    style: Style,
}

impl<Msg> Button<Msg> {
    /// Create a button with `text` as its label.
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            on_click: None,
            style: Style::new(),
        }
    }

    /// Emit `msg` when the button is clicked.
    pub fn on_click(mut self, msg: Msg) -> Self {
        self.on_click = Some(msg);
        self
    }
}

impl<Msg> From<Button<Msg>> for Widget<Msg> {
    fn from(b: Button<Msg>) -> Self {
        Widget::Button {
            text: b.text,
            on_click: b.on_click,
            bounds: b.style.bounds,
            layout: b.style.layout,
            button_style: b.style.button_style.win32_style(),
            enabled: b.style.enabled,
            visible: b.style.visible,
            tooltip: b.style.tooltip,
        }
    }
}

/// Static text label (Win32 `STATIC`, `SS_LEFT`).
///
/// Labels are measured from the UI font, so they size themselves to their
/// text unless a width or height is given.
pub struct Label<Msg> {
    text: String,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> Label<Msg> {
    /// Create a label showing `text`.
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }
}

impl<Msg> From<Label<Msg>> for Widget<Msg> {
    fn from(l: Label<Msg>) -> Self {
        Widget::Label {
            text: l.text,
            bounds: l.style.bounds,
            layout: l.style.layout,
            enabled: l.style.enabled,
            visible: l.style.visible,
            tooltip: l.style.tooltip,
        }
    }
}

/// Edit control.
///
/// The `text` passed to [`TextEdit::new`] is the displayed content for this
/// render; input is reported through [`on_change`](TextEdit::on_change) on
/// `EN_CHANGE`. Because the callback is a plain `fn(String) -> Msg` pointer,
/// capturing closures have to go through a message that carries the item id.
pub struct TextEdit<Msg> {
    text: String,
    on_change: Option<fn(String) -> Msg>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> TextEdit<Msg> {
    /// Create an edit control with initial `text`.
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            on_change: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Emit a message built from the full edit text on every change.
    pub fn on_change(mut self, f: fn(String) -> Msg) -> Self {
        self.on_change = Some(f);
        self
    }
}

impl<Msg> From<TextEdit<Msg>> for Widget<Msg> {
    fn from(e: TextEdit<Msg>) -> Self {
        Widget::TextEdit {
            text: e.text,
            on_change: e.on_change,
            bounds: e.style.bounds,
            layout: e.style.layout,
            edit_style: e.style.edit_style.win32_style(),
            text_color: e.style.text_color.map(|c| c.to_colorref()),
            bg_color: e.style.bg_color.map(|c| c.to_colorref()),
            enabled: e.style.enabled,
            visible: e.style.visible,
            tooltip: e.style.tooltip,
        }
    }
}

/// Single-selection list box (`LBS_NOTIFY`, vertical scrollbar).
///
/// [`on_select`](ListBox::on_select) receives the zero-based index of the
/// clicked item; replace `items` from the model to refresh the contents.
pub struct ListBox<Msg> {
    items: Vec<String>,
    selected: Option<usize>,
    on_select: Option<fn(usize) -> Msg>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> ListBox<Msg> {
    /// Create a list box with `items` in order.
    pub fn new(items: &[&str]) -> Self {
        Self {
            items: items.iter().map(|s| s.to_string()).collect(),
            selected: None,
            on_select: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Preselect `idx`, or leave nothing selected when omitted.
    pub fn selected(mut self, idx: usize) -> Self {
        self.selected = Some(idx);
        self
    }

    /// Emit a message built from the newly selected index.
    pub fn on_select(mut self, f: fn(usize) -> Msg) -> Self {
        self.on_select = Some(f);
        self
    }
}

impl<Msg> From<ListBox<Msg>> for Widget<Msg> {
    fn from(lb: ListBox<Msg>) -> Self {
        Widget::ListBox {
            items: lb.items,
            selected: lb.selected,
            on_select: lb.on_select,
            bounds: lb.style.bounds,
            layout: lb.style.layout,
            enabled: lb.style.enabled,
            visible: lb.style.visible,
            tooltip: lb.style.tooltip,
        }
    }
}

/// Combo box.
///
/// The content style is chosen with `.style(|s| s.combobox_style(...))`:
/// [`crate::style::ComboBoxStyle::DropdownList`] (default, not editable),
/// [`crate::style::ComboBoxStyle::Dropdown`] or
/// [`crate::style::ComboBoxStyle::Simple`]. Editable styles
/// additionally report typed text through
/// [`on_edit_change`](ComboBox::on_edit_change); the editable text itself is
/// not part of the declaration tree, so keep it in the model.
pub struct ComboBox<Msg> {
    items: Vec<String>,
    selected: Option<usize>,
    on_select: Option<fn(usize) -> Msg>,
    on_edit_change: Option<fn(String) -> Msg>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> ComboBox<Msg> {
    /// Create a combo box with `items` in order.
    pub fn new(items: &[&str]) -> Self {
        Self {
            items: items.iter().map(|s| s.to_string()).collect(),
            selected: None,
            on_select: None,
            on_edit_change: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Preselect `idx`, or leave nothing selected when omitted.
    pub fn selected(mut self, idx: usize) -> Self {
        self.selected = Some(idx);
        self
    }

    /// Emit a message built from the selected item index.
    pub fn on_select(mut self, f: fn(usize) -> Msg) -> Self {
        self.on_select = Some(f);
        self
    }

    /// Emit a message built from the edited text (editable styles only).
    pub fn on_edit_change(mut self, f: fn(String) -> Msg) -> Self {
        self.on_edit_change = Some(f);
        self
    }
}

impl<Msg> From<ComboBox<Msg>> for Widget<Msg> {
    fn from(cb: ComboBox<Msg>) -> Self {
        Widget::ComboBox {
            items: cb.items,
            selected: cb.selected,
            on_select: cb.on_select,
            on_edit_change: cb.on_edit_change,
            combo_style: cb.style.combobox_style.win32_style(),
            bounds: cb.style.bounds,
            layout: cb.style.layout,
            enabled: cb.style.enabled,
            visible: cb.style.visible,
            tooltip: cb.style.tooltip,
        }
    }
}

/// Check box (`BS_AUTOCHECKBOX` by default).
///
/// The state is the raw Win32 `BST_*` value: 0 unchecked, 1 checked, 2
/// indeterminate (three-state styles only). The toggle callback receives the
/// new state so a message can carry it, e.g. `Msg::Toggled(state)`.
pub struct CheckBox<Msg> {
    text: String,
    check_state: i32,
    checkbox_style: crate::style::CheckBoxStyle,
    on_toggle: Option<ToggleHandler<Msg>>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> CheckBox<Msg> {
    /// Create an unchecked check box with `text` as its label.
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            check_state: 0, // BST_UNCHECKED
            checkbox_style: crate::style::CheckBoxStyle::Auto,
            on_toggle: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Start in the checked state (`BST_CHECKED`).
    pub fn checked(mut self) -> Self {
        self.check_state = 1; // BST_CHECKED
        self
    }

    /// Set the initial `BST_*` state (`2` = indeterminate).
    pub fn check_state(mut self, state: i32) -> Self {
        self.check_state = state;
        self
    }

    /// Choose the Win32 button style: `Auto` (default), `Manual` (the app must
    /// call `BM_SETCHECK` itself), `ThreeState` or `Auto3State`.
    pub fn checkbox_style(mut self, s: crate::style::CheckBoxStyle) -> Self {
        self.checkbox_style = s;
        self
    }

    /// Emit a message built from the new `BST_*` state on every click.
    pub fn on_toggle(mut self, f: impl Fn(i32) -> Msg + 'static) -> Self {
        self.on_toggle = Some(ToggleHandler::new(f));
        self
    }
}

impl<Msg> From<CheckBox<Msg>> for Widget<Msg> {
    fn from(cb: CheckBox<Msg>) -> Self {
        Widget::CheckBox {
            text: cb.text,
            check_state: cb.check_state,
            checkbox_style: cb.checkbox_style.win32_style(),
            on_toggle: cb.on_toggle,
            bounds: cb.style.bounds,
            layout: cb.style.layout,
            enabled: cb.style.enabled,
            visible: cb.style.visible,
            tooltip: cb.style.tooltip,
        }
    }
}

/// Radio button.
///
/// Radio buttons under the same parent form one group. Call
/// [`group`](RadioButton::group) on the first button of each further logical
/// group, which sets `WS_GROUP`.
pub struct RadioButton<Msg> {
    text: String,
    checked: bool,
    group: bool,
    on_toggle: Option<ToggleHandler<Msg>>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> RadioButton<Msg> {
    /// Create a radio button showing `text`, initially `checked` or not.
    pub fn new(text: &str, checked: bool) -> Self {
        Self {
            text: text.to_string(),
            checked,
            group: false,
            on_toggle: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Start a new radio group at this control (`WS_GROUP`).
    pub fn group(mut self) -> Self {
        self.group = true;
        self
    }

    /// Emit a message built from the new `BST_*` state.
    pub fn on_toggle(mut self, f: impl Fn(i32) -> Msg + 'static) -> Self {
        self.on_toggle = Some(ToggleHandler::new(f));
        self
    }
}

impl<Msg> From<RadioButton<Msg>> for Widget<Msg> {
    fn from(rb: RadioButton<Msg>) -> Self {
        Widget::RadioButton {
            text: rb.text,
            checked: rb.checked,
            group: rb.group,
            on_toggle: rb.on_toggle,
            bounds: rb.style.bounds,
            layout: rb.style.layout,
            enabled: rb.style.enabled,
            visible: rb.style.visible,
            tooltip: rb.style.tooltip,
        }
    }
}

/// Group box frame (`BS_GROUPBOX`).
///
/// This is a plain frame: it does not parent, clip or lay out other nodes, and
/// it takes part in the flex flow like any leaf. Size it explicitly and place
/// the controls it visually encloses as siblings.
pub struct GroupBox<Msg> {
    text: String,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> GroupBox<Msg> {
    /// Create a frame with `text` as its caption.
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }
}

impl<Msg> From<GroupBox<Msg>> for Widget<Msg> {
    fn from(gb: GroupBox<Msg>) -> Self {
        Widget::GroupBox {
            text: gb.text,
            bounds: gb.style.bounds,
            layout: gb.style.layout,
            enabled: gb.style.enabled,
            visible: gb.style.visible,
            tooltip: gb.style.tooltip,
        }
    }
}

/// Extended combo box (`ComboBoxEx32`, drop-down list).
///
/// Win32 uses this class for items with per-item images; this binding inserts
/// text items only. Selection is reported as an index, like [`ComboBox`].
pub struct ComboBoxEx<Msg> {
    items: Vec<String>,
    selected: Option<usize>,
    on_select: Option<fn(usize) -> Msg>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> ComboBoxEx<Msg> {
    /// Create a drop-down list with `items` in order.
    pub fn new(items: &[&str]) -> Self {
        Self {
            items: items.iter().map(|s| s.to_string()).collect(),
            selected: None,
            on_select: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Preselect `idx`, or leave nothing selected when omitted.
    pub fn selected(mut self, idx: usize) -> Self {
        self.selected = Some(idx);
        self
    }

    /// Emit a message built from the selected item index.
    pub fn on_select(mut self, f: fn(usize) -> Msg) -> Self {
        self.on_select = Some(f);
        self
    }
}

impl<Msg> From<ComboBoxEx<Msg>> for Widget<Msg> {
    fn from(cb: ComboBoxEx<Msg>) -> Self {
        Widget::ComboBoxEx {
            items: cb.items,
            selected: cb.selected,
            on_select: cb.on_select,
            bounds: cb.style.bounds,
            layout: cb.style.layout,
            enabled: cb.style.enabled,
            visible: cb.style.visible,
            tooltip: cb.style.tooltip,
        }
    }
}

/// Date/time picker (`DATETIMEPICK_CLASS`).
///
/// The format is chosen with
/// `.style(|s| s.datetime_format(crate::style::DateTimeFormat::Time))` and defaults to a
/// short date. Changes arrive from `DTN_DATETIMECHANGE` as
/// `(year, month, day, hour, minute, second)`.
pub struct DateTime<Msg> {
    value: Option<(u16, u16, u16, u16, u16, u16)>,
    #[allow(clippy::type_complexity)]
    on_change: Option<fn(u16, u16, u16, u16, u16, u16) -> Msg>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> DateTime<Msg> {
    /// Create a picker showing the current date in the default format.
    pub fn new() -> Self {
        Self {
            value: None,
            on_change: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Set the displayed date and time for this render. Omit it to leave the
    /// control on its current value.
    pub fn value(
        mut self,
        year: u16,
        month: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
    ) -> Self {
        self.value = Some((year, month, day, hour, minute, second));
        self
    }

    /// Emit a message built from the new date and time components.
    #[allow(clippy::type_complexity)]
    pub fn on_change(mut self, f: fn(u16, u16, u16, u16, u16, u16) -> Msg) -> Self {
        self.on_change = Some(f);
        self
    }
}

impl<Msg> Default for DateTime<Msg> {
    fn default() -> Self {
        Self::new()
    }
}

impl<Msg> From<DateTime<Msg>> for Widget<Msg> {
    fn from(dt: DateTime<Msg>) -> Self {
        Widget::DateTime {
            format: dt.style.datetime_format.win32_style(),
            value: dt.value,
            on_change: dt.on_change,
            bounds: dt.style.bounds,
            layout: dt.style.layout,
            enabled: dt.style.enabled,
            visible: dt.style.visible,
            tooltip: dt.style.tooltip,
        }
    }
}

/// Column header control.
///
/// `new` takes `(title, width)` pairs with widths in logical pixels. Column
/// clicks are reported as zero-based indices. The control is created with
/// `CCS_NORESIZE | CCS_NOPARENTALIGN | CCS_NODIVIDER`.
pub struct Header<Msg> {
    columns: Vec<(String, f32)>,
    header_style: u32,
    on_column_click: Option<fn(usize) -> Msg>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> Header<Msg> {
    /// Create a header with one column per `(title, width)` pair.
    pub fn new(columns: &[(&str, f32)]) -> Self {
        Self {
            columns: columns.iter().map(|(t, w)| (t.to_string(), *w)).collect(),
            header_style: 0,
            on_column_click: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Extra `HDS_*` / common-control flags OR-ed into the window style.
    pub fn header_style(mut self, s: u32) -> Self {
        self.header_style = s;
        self
    }

    /// Emit a message built from the clicked column index.
    pub fn on_column_click(mut self, f: fn(usize) -> Msg) -> Self {
        self.on_column_click = Some(f);
        self
    }
}

impl<Msg> From<Header<Msg>> for Widget<Msg> {
    fn from(h: Header<Msg>) -> Self {
        Widget::Header {
            columns: h.columns,
            header_style: h.header_style,
            on_column_click: h.on_column_click,
            bounds: h.style.bounds,
            layout: h.style.layout,
            enabled: h.style.enabled,
            visible: h.style.visible,
            tooltip: h.style.tooltip,
        }
    }
}

/// Tab control.
///
/// Only the tab strip is managed: [`on_tab_change`](TabControl::on_tab_change)
/// reports the selected index and the view decides what to render inside the
/// page. `selected` preselects a tab for this render.
pub struct TabControl<Msg> {
    tabs: Vec<String>,
    selected: Option<usize>,
    tab_style: u32,
    on_tab_change: Option<fn(usize) -> Msg>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> TabControl<Msg> {
    /// Create a tab control with one tab per entry.
    pub fn new(tabs: &[&str]) -> Self {
        Self {
            tabs: tabs.iter().map(|s| s.to_string()).collect(),
            selected: None,
            tab_style: 0,
            on_tab_change: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Preselect `idx`, or leave the first tab selected when omitted.
    pub fn selected(mut self, idx: usize) -> Self {
        self.selected = Some(idx);
        self
    }

    /// Extra `TCS_*` / common-control flags OR-ed into the window style.
    pub fn tab_style(mut self, s: u32) -> Self {
        self.tab_style = s;
        self
    }

    /// Emit a message built from the newly selected tab index.
    pub fn on_tab_change(mut self, f: fn(usize) -> Msg) -> Self {
        self.on_tab_change = Some(f);
        self
    }
}

impl<Msg> From<TabControl<Msg>> for Widget<Msg> {
    fn from(tc: TabControl<Msg>) -> Self {
        Widget::TabControl {
            tabs: tc.tabs,
            selected: tc.selected,
            tab_style: tc.tab_style,
            on_tab_change: tc.on_tab_change,
            bounds: tc.style.bounds,
            layout: tc.style.layout,
            enabled: tc.style.enabled,
            visible: tc.style.visible,
            tooltip: tc.style.tooltip,
        }
    }
}

/// Toolbar with text-only buttons.
///
/// Buttons are inserted with `BTNS_BUTTON | BTNS_AUTOSIZE | BTNS_SHOWTEXT`;
/// the reported index is the button's position in `buttons`. The control is
/// created with `CCS_NORESIZE | CCS_NOPARENTALIGN | CCS_NODIVIDER`.
pub struct Toolbar<Msg> {
    buttons: Vec<String>,
    toolbar_style: u32,
    on_button_click: Option<fn(usize) -> Msg>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> Toolbar<Msg> {
    /// Create a toolbar with one button per label.
    pub fn new(buttons: &[&str]) -> Self {
        Self {
            buttons: buttons.iter().map(|s| s.to_string()).collect(),
            toolbar_style: 0,
            on_button_click: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Extra `TBSTYLE_*` / common-control flags OR-ed into the window style.
    pub fn toolbar_style(mut self, s: u32) -> Self {
        self.toolbar_style = s;
        self
    }

    /// Emit a message built from the clicked button index.
    pub fn on_button_click(mut self, f: fn(usize) -> Msg) -> Self {
        self.on_button_click = Some(f);
        self
    }
}

impl<Msg> From<Toolbar<Msg>> for Widget<Msg> {
    fn from(tb: Toolbar<Msg>) -> Self {
        Widget::Toolbar {
            buttons: tb.buttons,
            toolbar_style: tb.toolbar_style,
            on_button_click: tb.on_button_click,
            bounds: tb.style.bounds,
            layout: tb.style.layout,
            enabled: tb.style.enabled,
            visible: tb.style.visible,
            tooltip: tb.style.tooltip,
        }
    }
}

/// Horizontal trackbar (slider).
///
/// `min..=max` is the range and `position` the thumb position for this render;
/// moves arrive from `WM_HSCROLL`. [`selection`](Trackbar::selection) draws a
/// highlighted subrange and needs `TBS_ENABLESELRANGE` in
/// [`trackbar_style`](Trackbar::trackbar_style).
pub struct Trackbar<Msg> {
    min: i32,
    max: i32,
    position: i32,
    page_size: Option<i32>,
    selection: Option<(i32, i32)>,
    trackbar_style: u32,
    on_change: Option<fn(i32) -> Msg>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> Trackbar<Msg> {
    /// Create a trackbar with `position` clamped inside `min..=max`.
    pub fn new(min: i32, max: i32, position: i32) -> Self {
        Self {
            min,
            max,
            position,
            page_size: None,
            selection: None,
            trackbar_style: 0,
            on_change: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Extra trackbar styles, e.g. `TBS_AUTOTICKS | TBS_ENABLESELRANGE`
    /// (0x0001 | 0x0020) as in the canonical "Create a Trackbar" example.
    pub fn trackbar_style(mut self, s: u32) -> Self {
        self.trackbar_style = s;
        self
    }

    /// Number of positions the thumb moves in response to PgUp/PgDown.
    pub fn page_size(mut self, n: i32) -> Self {
        self.page_size = Some(n);
        self
    }

    /// Selectable subrange, drawn highlighted with `TBS_ENABLESELRANGE`.
    pub fn selection(mut self, min: i32, max: i32) -> Self {
        self.selection = Some((min, max));
        self
    }

    /// Called with the new thumb position on WM_HSCROLL / WM_VSCROLL.
    pub fn on_change(mut self, f: fn(i32) -> Msg) -> Self {
        self.on_change = Some(f);
        self
    }
}

impl<Msg> From<Trackbar<Msg>> for Widget<Msg> {
    fn from(tb: Trackbar<Msg>) -> Self {
        Widget::Trackbar {
            min: tb.min,
            max: tb.max,
            position: tb.position,
            page_size: tb.page_size,
            selection: tb.selection,
            trackbar_style: tb.trackbar_style,
            on_change: tb.on_change,
            bounds: tb.style.bounds,
            layout: tb.style.layout,
            enabled: tb.style.enabled,
            visible: tb.style.visible,
            tooltip: tb.style.tooltip,
        }
    }
}

/// Progress bar (`PROGRESS_CLASS`).
///
/// `min..=max` is the range and `position` the filled length for this render.
/// `state` is a `PBST_*` value (1 normal, 2 error, 3 paused).
pub struct ProgressBar<Msg> {
    min: i32,
    max: i32,
    position: i32,
    state: u32,
    progress_style: u32,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> ProgressBar<Msg> {
    /// Create a horizontal progress bar with a 0..=100 range.
    pub fn new() -> Self {
        Self {
            min: 0,
            max: 100,
            position: 0,
            state: 1,
            progress_style: 0,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Set the value range.
    pub fn range(mut self, min: i32, max: i32) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    /// Set the filled position for this render.
    pub fn value(mut self, position: i32) -> Self {
        self.position = position;
        self
    }

    /// Set a `PBST_*` state (1 normal, 2 error, 3 paused).
    pub fn state(mut self, state: u32) -> Self {
        self.state = state;
        self
    }

    /// Extra `PBS_*` flags OR-ed into the window style.
    pub fn progress_style(mut self, s: u32) -> Self {
        self.progress_style = s;
        self
    }
}

impl<Msg> Default for ProgressBar<Msg> {
    fn default() -> Self {
        Self::new()
    }
}

impl<Msg> From<ProgressBar<Msg>> for Widget<Msg> {
    fn from(pb: ProgressBar<Msg>) -> Self {
        Widget::ProgressBar {
            min: pb.min,
            max: pb.max,
            position: pb.position,
            state: pb.state,
            progress_style: pb.progress_style,
            bounds: pb.style.bounds,
            layout: pb.style.layout,
            enabled: pb.style.enabled,
            visible: pb.style.visible,
            tooltip: pb.style.tooltip,
        }
    }
}

/// Status bar (`STATUSCLASSNAME`).
///
/// Shows one full-width text field; replace `text` from the model to update
/// it. The control is a normal flex child, so size it or give it
/// `flex_grow(1.0)` at the bottom of a `Column`.
pub struct StatusBar<Msg> {
    text: String,
    status_style: u32,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> StatusBar<Msg> {
    /// Create a status bar showing `text`.
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            status_style: 0,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Extra `SBARS_*` flags OR-ed into the window style.
    pub fn status_style(mut self, s: u32) -> Self {
        self.status_style = s;
        self
    }
}

impl<Msg> From<StatusBar<Msg>> for Widget<Msg> {
    fn from(sb: StatusBar<Msg>) -> Self {
        Widget::StatusBar {
            text: sb.text,
            status_style: sb.status_style,
            bounds: sb.style.bounds,
            layout: sb.style.layout,
            enabled: sb.style.enabled,
            visible: sb.style.visible,
            tooltip: sb.style.tooltip,
        }
    }
}

/// Stand-alone scroll bar (`SCROLLBAR`).
///
/// Moves arrive from `WM_HSCROLL`/`WM_VSCROLL`; the callback receives the new
/// position.
pub struct ScrollBar<Msg> {
    vertical: bool,
    min: i32,
    max: i32,
    position: i32,
    scroll_style: u32,
    on_change: Option<fn(i32) -> Msg>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> ScrollBar<Msg> {
    /// Create a horizontal scroll bar.
    pub fn horizontal() -> Self {
        Self {
            vertical: false,
            min: 0,
            max: 100,
            position: 0,
            scroll_style: 0,
            on_change: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Create a vertical scroll bar.
    pub fn vertical() -> Self {
        Self {
            vertical: true,
            ..Self::horizontal()
        }
    }

    /// Set the value range.
    pub fn range(mut self, min: i32, max: i32) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    /// Set the thumb position for this render.
    pub fn value(mut self, position: i32) -> Self {
        self.position = position;
        self
    }

    /// Extra `SBS_*` flags OR-ed into the window style.
    pub fn scroll_style(mut self, s: u32) -> Self {
        self.scroll_style = s;
        self
    }

    /// Called with the new position on `WM_HSCROLL`/`WM_VSCROLL`.
    pub fn on_change(mut self, f: fn(i32) -> Msg) -> Self {
        self.on_change = Some(f);
        self
    }
}

impl<Msg> From<ScrollBar<Msg>> for Widget<Msg> {
    fn from(sb: ScrollBar<Msg>) -> Self {
        Widget::ScrollBar {
            vertical: sb.vertical,
            min: sb.min,
            max: sb.max,
            position: sb.position,
            scroll_style: sb.scroll_style,
            on_change: sb.on_change,
            bounds: sb.style.bounds,
            layout: sb.style.layout,
            enabled: sb.style.enabled,
            visible: sb.style.visible,
            tooltip: sb.style.tooltip,
        }
    }
}

/// Up-down (spinner) control (`UPDOWN_CLASS`).
///
/// `UDS_SETBUDDYINT` and buddy-control styles are not managed; use it as a
/// standalone spinner or keep the value in the model.
pub struct UpDown<Msg> {
    min: i32,
    max: i32,
    position: i32,
    updown_style: u32,
    on_change: Option<fn(i32) -> Msg>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> UpDown<Msg> {
    /// Create a spinner with `position` inside `min..=max`.
    pub fn new(min: i32, max: i32, position: i32) -> Self {
        Self {
            min,
            max,
            position,
            updown_style: 0,
            on_change: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Extra `UDS_*` flags OR-ed into the window style.
    pub fn updown_style(mut self, s: u32) -> Self {
        self.updown_style = s;
        self
    }

    /// Called with the new position when an arrow is clicked.
    pub fn on_change(mut self, f: fn(i32) -> Msg) -> Self {
        self.on_change = Some(f);
        self
    }
}

impl<Msg> From<UpDown<Msg>> for Widget<Msg> {
    fn from(ud: UpDown<Msg>) -> Self {
        Widget::UpDown {
            min: ud.min,
            max: ud.max,
            position: ud.position,
            updown_style: ud.updown_style,
            on_change: ud.on_change,
            bounds: ud.style.bounds,
            layout: ud.style.layout,
            enabled: ud.style.enabled,
            visible: ud.style.visible,
            tooltip: ud.style.tooltip,
        }
    }
}

/// Report-mode list view (`WC_LISTVIEW`).
///
/// `new` takes `(title, width)` column pairs; `rows` takes one inner slice
/// per row, the first entry filling the first column. Selection is reported
/// as a row index.
pub struct ListView<Msg> {
    columns: Vec<(String, f32)>,
    rows: Vec<Vec<String>>,
    selected: Option<usize>,
    listview_style: u32,
    on_select: Option<fn(usize) -> Msg>,
    on_double_click: Option<fn(usize) -> Msg>,
    on_column_click: Option<fn(usize) -> Msg>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> ListView<Msg> {
    /// Create a report-mode list view with the given columns.
    pub fn new(columns: &[(&str, f32)]) -> Self {
        Self {
            columns: columns.iter().map(|(t, w)| (t.to_string(), *w)).collect(),
            rows: Vec::new(),
            selected: None,
            listview_style: 0,
            on_select: None,
            on_double_click: None,
            on_column_click: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Replace all rows; each inner slice lists the cells from column 0 on.
    pub fn rows(mut self, rows: &[&[&str]]) -> Self {
        self.rows = rows
            .iter()
            .map(|row| row.iter().map(|cell| cell.to_string()).collect())
            .collect();
        self
    }

    /// Preselect a row, or leave nothing selected when omitted.
    pub fn selected(mut self, idx: usize) -> Self {
        self.selected = Some(idx);
        self
    }

    /// Extra `LVS_*` flags OR-ed into the window style.
    pub fn listview_style(mut self, s: u32) -> Self {
        self.listview_style = s;
        self
    }

    /// Emit a message built from the newly selected row index.
    pub fn on_select(mut self, f: fn(usize) -> Msg) -> Self {
        self.on_select = Some(f);
        self
    }

    /// Emit a message built from the double-clicked row index.
    pub fn on_double_click(mut self, f: fn(usize) -> Msg) -> Self {
        self.on_double_click = Some(f);
        self
    }

    /// Emit a message built from the clicked column index.
    pub fn on_column_click(mut self, f: fn(usize) -> Msg) -> Self {
        self.on_column_click = Some(f);
        self
    }
}

impl<Msg> From<ListView<Msg>> for Widget<Msg> {
    fn from(lv: ListView<Msg>) -> Self {
        Widget::ListView {
            columns: lv.columns,
            rows: lv.rows,
            selected: lv.selected,
            listview_style: lv.listview_style,
            on_select: lv.on_select,
            on_double_click: lv.on_double_click,
            on_column_click: lv.on_column_click,
            bounds: lv.style.bounds,
            layout: lv.style.layout,
            enabled: lv.style.enabled,
            visible: lv.style.visible,
            tooltip: lv.style.tooltip,
        }
    }
}

/// Tree view (`WC_TREEVIEW`).
///
/// Selection is reported as the node's zero-based preorder index.
pub struct TreeView<Msg> {
    nodes: Vec<TreeNode>,
    selected: Option<usize>,
    treeview_style: u32,
    on_select: Option<fn(usize) -> Msg>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> TreeView<Msg> {
    /// Create an empty tree view.
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            selected: None,
            treeview_style: 0,
            on_select: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Append a root node.
    pub fn push(mut self, node: TreeNode) -> Self {
        self.nodes.push(node);
        self
    }

    /// Preselect a node by preorder index, or leave nothing selected.
    pub fn selected(mut self, idx: usize) -> Self {
        self.selected = Some(idx);
        self
    }

    /// Extra `TVS_*` flags OR-ed into the window style.
    pub fn treeview_style(mut self, s: u32) -> Self {
        self.treeview_style = s;
        self
    }

    /// Emit a message built from the newly selected preorder index.
    pub fn on_select(mut self, f: fn(usize) -> Msg) -> Self {
        self.on_select = Some(f);
        self
    }
}

impl<Msg> Default for TreeView<Msg> {
    fn default() -> Self {
        Self::new()
    }
}

impl<Msg> From<TreeView<Msg>> for Widget<Msg> {
    fn from(tv: TreeView<Msg>) -> Self {
        Widget::TreeView {
            nodes: tv.nodes,
            selected: tv.selected,
            treeview_style: tv.treeview_style,
            on_select: tv.on_select,
            bounds: tv.style.bounds,
            layout: tv.style.layout,
            enabled: tv.style.enabled,
            visible: tv.style.visible,
            tooltip: tv.style.tooltip,
        }
    }
}

/// Rich text edit control (`RICHEDIT50W`, loaded from `Msftedit.dll`).
///
/// Text editing is plain text; changes report through
/// [`on_change`](RichEdit::on_change) on `EN_CHANGE`.
pub struct RichEdit<Msg> {
    text: String,
    readonly: bool,
    on_change: Option<fn(String) -> Msg>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> RichEdit<Msg> {
    /// Create a multi-line rich edit with `text`.
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            readonly: false,
            on_change: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Toggle read-only mode (`EM_SETREADONLY`).
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Emit a message built from the full text on every change.
    pub fn on_change(mut self, f: fn(String) -> Msg) -> Self {
        self.on_change = Some(f);
        self
    }
}

impl<Msg> From<RichEdit<Msg>> for Widget<Msg> {
    fn from(re: RichEdit<Msg>) -> Self {
        Widget::RichEdit {
            text: re.text,
            readonly: re.readonly,
            on_change: re.on_change,
            bounds: re.style.bounds,
            layout: re.style.layout,
            enabled: re.style.enabled,
            visible: re.style.visible,
            tooltip: re.style.tooltip,
        }
    }
}

/// Bitmap image (`STATIC` with `SS_BITMAP`).
///
/// The file is loaded with `LR_SHARED`, so the system owns the bitmap handle
/// and it is not released when the control is destroyed. Only formats
/// `LoadImage` understands (BMP) are supported.
pub struct Image<Msg> {
    path: String,
    image_style: u32,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> Image<Msg> {
    /// Show the bitmap file at `path`.
    pub fn from_file(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            image_style: 0,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Extra `SS_*` flags OR-ed into the window style.
    pub fn image_style(mut self, s: u32) -> Self {
        self.image_style = s;
        self
    }
}

impl<Msg> From<Image<Msg>> for Widget<Msg> {
    fn from(image: Image<Msg>) -> Self {
        Widget::Image {
            path: image.path,
            image_style: image.image_style,
            bounds: image.style.bounds,
            layout: image.style.layout,
            enabled: image.style.enabled,
            visible: image.style.visible,
            tooltip: image.style.tooltip,
        }
    }
}

/// A custom-drawn leaf backed by a native child window.
///
/// Capture any state needed for drawing from `Program::view`. The callback
/// runs during painting on the UI thread, not on every call to `view`, and
/// may be called again when Windows exposes the surface. It should only draw
/// and must not panic. The surface does not take keyboard focus or emit input.
pub struct Canvas<Msg> {
    draw: CanvasDraw,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> Canvas<Msg> {
    /// Draw onto a surface cleared to the system window background color.
    pub fn new(draw: impl Fn(&CanvasContext) + 'static) -> Self {
        Self {
            draw: CanvasDraw::new(draw),
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }
}

impl<Msg> From<Canvas<Msg>> for Widget<Msg> {
    fn from(canvas: Canvas<Msg>) -> Self {
        Widget::Canvas {
            draw: canvas.draw,
            bounds: canvas.style.bounds,
            layout: canvas.style.layout,
            enabled: canvas.style.enabled,
            visible: canvas.style.visible,
            tooltip: canvas.style.tooltip,
        }
    }
}

/// Month calendar (`SysMonthCal32`).
///
/// [`value`](MonthCalendar::value) selects a date for this render; clicking a
/// day reports the new date through [`on_select`](MonthCalendar::on_select).
pub struct MonthCalendar<Msg> {
    value: Option<(u16, u16, u16)>,
    on_select: Option<fn(u16, u16, u16) -> Msg>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> MonthCalendar<Msg> {
    /// A calendar showing the current month.
    pub fn new() -> Self {
        Self {
            value: None,
            on_select: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Select `year`/`month`/`day` for this render.
    pub fn value(mut self, year: u16, month: u16, day: u16) -> Self {
        self.value = Some((year, month, day));
        self
    }

    /// Emit a message built from the picked date.
    pub fn on_select(mut self, f: fn(u16, u16, u16) -> Msg) -> Self {
        self.on_select = Some(f);
        self
    }
}

impl<Msg> Default for MonthCalendar<Msg> {
    fn default() -> Self {
        Self::new()
    }
}

impl<Msg> From<MonthCalendar<Msg>> for Widget<Msg> {
    fn from(calendar: MonthCalendar<Msg>) -> Self {
        Widget::MonthCalendar {
            value: calendar.value,
            on_select: calendar.on_select,
            bounds: calendar.style.bounds,
            layout: calendar.style.layout,
            enabled: calendar.style.enabled,
            visible: calendar.style.visible,
            tooltip: calendar.style.tooltip,
        }
    }
}

/// Hot-key editor (`msctls_hotkey32`).
///
/// The control captures the next key combination the user presses;
/// [`on_change`](HotKey::on_change) reports it as a [`KeyCombination`].
pub struct HotKey<Msg> {
    hotkey: Option<KeyCombination>,
    on_change: Option<fn(KeyCombination) -> Msg>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> HotKey<Msg> {
    /// An empty hot-key field.
    pub fn new() -> Self {
        Self {
            hotkey: None,
            on_change: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Set the displayed combination for this render.
    pub fn hotkey(mut self, hotkey: KeyCombination) -> Self {
        self.hotkey = Some(hotkey);
        self
    }

    /// Emit a message when the captured combination changes.
    pub fn on_change(mut self, f: fn(KeyCombination) -> Msg) -> Self {
        self.on_change = Some(f);
        self
    }
}

impl<Msg> Default for HotKey<Msg> {
    fn default() -> Self {
        Self::new()
    }
}

impl<Msg> From<HotKey<Msg>> for Widget<Msg> {
    fn from(hotkey: HotKey<Msg>) -> Self {
        Widget::HotKey {
            hotkey: hotkey.hotkey,
            on_change: hotkey.on_change,
            bounds: hotkey.style.bounds,
            layout: hotkey.style.layout,
            enabled: hotkey.style.enabled,
            visible: hotkey.style.visible,
            tooltip: hotkey.style.tooltip,
        }
    }
}

/// IPv4 address editor (`SysIPAddress32`).
pub struct IpAddress<Msg> {
    value: [u8; 4],
    on_change: Option<fn([u8; 4]) -> Msg>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> IpAddress<Msg> {
    /// An address field showing `0.0.0.0`.
    pub fn new() -> Self {
        Self {
            value: [0; 4],
            on_change: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Set the displayed octets for this render.
    pub fn value(mut self, value: [u8; 4]) -> Self {
        self.value = value;
        self
    }

    /// Emit a message when any field changes.
    pub fn on_change(mut self, f: fn([u8; 4]) -> Msg) -> Self {
        self.on_change = Some(f);
        self
    }
}

impl<Msg> Default for IpAddress<Msg> {
    fn default() -> Self {
        Self::new()
    }
}

impl<Msg> From<IpAddress<Msg>> for Widget<Msg> {
    fn from(address: IpAddress<Msg>) -> Self {
        Widget::IpAddress {
            value: address.value,
            on_change: address.on_change,
            bounds: address.style.bounds,
            layout: address.style.layout,
            enabled: address.style.enabled,
            visible: address.style.visible,
            tooltip: address.style.tooltip,
        }
    }
}

/// Clickable hyperlink text (`SysLink`).
///
/// The text uses SysLink markup, for example
/// `"Learn <a href=\"docs\">more</a>"`; link clicks report the zero-based
/// link index.
pub struct SysLink<Msg> {
    text: String,
    on_link_click: Option<fn(usize) -> Msg>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> SysLink<Msg> {
    /// Create a link with SysLink markup in `text`.
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
            on_link_click: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Emit a message when the link at `index` is clicked.
    pub fn on_link_click(mut self, f: fn(usize) -> Msg) -> Self {
        self.on_link_click = Some(f);
        self
    }
}

impl<Msg> From<SysLink<Msg>> for Widget<Msg> {
    fn from(link: SysLink<Msg>) -> Self {
        Widget::SysLink {
            text: link.text,
            on_link_click: link.on_link_click,
            bounds: link.style.bounds,
            layout: link.style.layout,
            enabled: link.style.enabled,
            visible: link.style.visible,
            tooltip: link.style.tooltip,
        }
    }
}

leaf_builder!(
    Button,
    Label,
    TextEdit,
    ListBox,
    ComboBox,
    ComboBoxEx,
    DateTime,
    CheckBox,
    RadioButton,
    GroupBox,
    Header,
    TabControl,
    Toolbar,
    Trackbar,
    ProgressBar,
    StatusBar,
    ScrollBar,
    UpDown,
    ListView,
    TreeView,
    RichEdit,
    Image,
    Canvas,
    MonthCalendar,
    HotKey,
    IpAddress,
    SysLink,
);

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, PartialEq)]
    enum TestMsg {
        Click,
    }

    #[test]
    fn test_column_builder() {
        let w: Widget<TestMsg> = Column::new()
            .push(Label::new("Hello"))
            .push(Button::new("Click").on_click(TestMsg::Click))
            .into();
        assert!(w.is_container());
        assert_eq!(w.children().len(), 2);
    }

    #[test]
    fn test_variant_eq() {
        let a: Widget<TestMsg> = Label::new("A").into();
        let b: Widget<TestMsg> = Label::new("B").into();
        let c: Widget<TestMsg> = Button::new("B").into();
        assert!(a.variant_eq(&b));
        assert!(!a.variant_eq(&c));
    }

    #[test]
    fn test_button_on_click() {
        let w: Widget<TestMsg> = Button::new("Go").on_click(TestMsg::Click).into();
        match w {
            Widget::Button { on_click, .. } => {
                assert_eq!(on_click, Some(TestMsg::Click));
            }
            _ => panic!("expected Button"),
        }
    }

    #[test]
    fn test_key_is_transparent_to_widget_shape() {
        let w: Widget<TestMsg> = Button::new("Go").key("item-1");
        assert_eq!(w.key_value(), Some("item-1"));
        assert!(w.variant_eq(&Button::new("Other").into()));
        assert_eq!(w.without_key().bounds(), Rect::ZERO);
    }

    #[test]
    fn test_nested_keys_use_outer_identity_when_unwrapped() {
        let w: Widget<TestMsg> = Button::new("Go").key("inner").key("outer");
        let (key, widget) = w.into_without_key();
        assert_eq!(key.as_deref(), Some("outer"));
        assert!(matches!(widget, Widget::Button { .. }));
    }

    #[test]
    fn test_key_does_not_add_container_child_slot() {
        let w: Widget<TestMsg> = Column::new().push(Label::new("A").key("a")).into();
        assert_eq!(w.children().len(), 1);
        assert_eq!(w.children()[0].key_value(), Some("a"));
    }

    #[test]
    fn test_keyed_none_remains_virtual() {
        let w: Widget<TestMsg> = Widget::None.key("empty");
        assert_eq!(w.key_value(), Some("empty"));
        assert!(!w.is_container());
        assert_eq!(w.children().len(), 0);
        assert_eq!(w.without_key().bounds(), Rect::ZERO);
    }

    #[test]
    fn test_bounds() {
        let w: Widget<TestMsg> = Button::new("B").style(|s| s.pos(10.0, 20.0)).into();
        let b = w.bounds();
        assert_eq!(b.x, 10.0);
        assert_eq!(b.y, 20.0);
    }

    #[test]
    fn test_style_width_height_bounds_sync() {
        let s = Style::new().width(100.0).height(50.0);
        assert_eq!(s.bounds.w, 100.0);
        assert_eq!(s.bounds.h, 50.0);
        assert_eq!(s.layout.width, Length::Px(100.0));
        assert_eq!(s.layout.height, Length::Px(50.0));

        let s2 = s.width(Length::Fill).height(Length::Percent(50.0));
        assert_eq!(s2.bounds.w, 0.0);
        assert_eq!(s2.bounds.h, 0.0);
        assert_eq!(s2.layout.width, Length::Fill);
        assert_eq!(s2.layout.height, Length::Percent(50.0));
    }

    #[test]
    fn test_trackbar_builder() {
        let w: Widget<TestMsg> = Trackbar::new(0, 100, 50)
            .page_size(10)
            .selection(20, 80)
            .trackbar_style(0x0001)
            .width(200.0)
            .height(30.0)
            .into();
        match w {
            Widget::Trackbar {
                min,
                max,
                position,
                page_size,
                selection,
                trackbar_style,
                bounds,
                ..
            } => {
                assert_eq!(min, 0);
                assert_eq!(max, 100);
                assert_eq!(position, 50);
                assert_eq!(page_size, Some(10));
                assert_eq!(selection, Some((20, 80)));
                assert_eq!(trackbar_style, 0x0001);
                assert_eq!(bounds.w, 200.0);
                assert_eq!(bounds.h, 30.0);
            }
            _ => panic!("expected Trackbar"),
        }
    }

    #[test]
    fn test_state_defaults_to_enabled_and_visible() {
        let w: Widget<TestMsg> = Label::new("A").into();
        assert!(w.is_enabled());
        assert!(w.is_visible());

        let s = Style::new();
        assert!(s.enabled);
        assert!(s.visible);
    }

    #[test]
    fn test_state_setters_reach_leaf_widgets() {
        let w: Widget<TestMsg> = Button::new("Go").enabled(false).visible(false).into();
        assert!(!w.is_enabled());
        assert!(!w.is_visible());

        let w: Widget<TestMsg> = TextEdit::new("x").visible(false).into();
        assert!(w.is_enabled());
        assert!(!w.is_visible());

        let w: Widget<TestMsg> = CheckBox::new("c").enabled(false).into();
        assert!(!w.is_enabled());
        assert!(w.is_visible());
    }

    #[test]
    fn test_state_survives_key_wrapper() {
        let w: Widget<TestMsg> = Button::new("Go").enabled(false).visible(false).key("item");
        assert!(!w.is_enabled());
        assert!(!w.is_visible());
    }

    #[test]
    fn test_creation_style_change_is_detected() {
        let normal: Widget<TestMsg> = Button::new("A").into();
        let flat: Widget<TestMsg> = Button::new("A")
            .style(|s| s.button_style(crate::style::ButtonStyle::Flat))
            .into();
        let other_normal: Widget<TestMsg> = Button::new("B").into();

        assert!(normal.creation_style_eq(&other_normal));
        assert!(!normal.creation_style_eq(&flat));

        let auto: Widget<TestMsg> = CheckBox::new("c").into();
        let manual: Widget<TestMsg> = CheckBox::new("c")
            .checkbox_style(crate::style::CheckBoxStyle::Manual)
            .into();
        assert!(!auto.creation_style_eq(&manual));

        let plain: Widget<TestMsg> = RadioButton::new("r", true).into();
        let grouped: Widget<TestMsg> = RadioButton::new("r", true).group().into();
        assert!(!plain.creation_style_eq(&grouped));
    }

    #[test]
    fn test_listbox_selection_and_datetime_value() {
        let w: Widget<TestMsg> = ListBox::new(&["a", "b"]).selected(1).into();
        match w {
            Widget::ListBox { selected, .. } => assert_eq!(selected, Some(1)),
            _ => panic!("expected ListBox"),
        }

        let w: Widget<TestMsg> = DateTime::new().value(2024, 1, 2, 3, 4, 5).into();
        match w {
            Widget::DateTime { value, .. } => assert_eq!(value, Some((2024, 1, 2, 3, 4, 5))),
            _ => panic!("expected DateTime"),
        }
    }

    #[test]
    fn test_new_control_builders() {
        let w: Widget<TestMsg> = ProgressBar::new().range(0, 10).value(5).into();
        match w {
            Widget::ProgressBar {
                min, max, position, ..
            } => assert_eq!((min, max, position), (0, 10, 5)),
            _ => panic!("expected ProgressBar"),
        }

        let w: Widget<TestMsg> = StatusBar::new("ready").into();
        match w {
            Widget::StatusBar { text, .. } => assert_eq!(text, "ready"),
            _ => panic!("expected StatusBar"),
        }

        let w: Widget<TestMsg> = ScrollBar::horizontal().range(0, 50).value(10).into();
        match w {
            Widget::ScrollBar {
                vertical, position, ..
            } => {
                assert!(!vertical);
                assert_eq!(position, 10);
            }
            _ => panic!("expected ScrollBar"),
        }

        let w: Widget<TestMsg> = UpDown::new(0, 9, 3).into();
        match w {
            Widget::UpDown { position, .. } => assert_eq!(position, 3),
            _ => panic!("expected UpDown"),
        }

        let row: &[&str] = &["a", "b"];
        let w: Widget<TestMsg> = ListView::new(&[("A", 100.0)])
            .rows(&[row])
            .selected(0)
            .into();
        match w {
            Widget::ListView {
                columns,
                rows,
                selected,
                ..
            } => {
                assert_eq!(columns.len(), 1);
                assert_eq!(rows[0], vec!["a".to_string(), "b".to_string()]);
                assert_eq!(selected, Some(0));
            }
            _ => panic!("expected ListView"),
        }

        let w: Widget<TestMsg> = TreeView::new()
            .push(TreeNode::new("root").child(TreeNode::new("leaf")))
            .selected(1)
            .into();
        match w {
            Widget::TreeView {
                nodes, selected, ..
            } => {
                assert_eq!(nodes[0].children.len(), 1);
                assert_eq!(selected, Some(1));
            }
            _ => panic!("expected TreeView"),
        }

        let w: Widget<TestMsg> = RichEdit::new("hi").readonly(true).into();
        match w {
            Widget::RichEdit { text, readonly, .. } => {
                assert_eq!(text, "hi");
                assert!(readonly);
            }
            _ => panic!("expected RichEdit"),
        }

        let w: Widget<TestMsg> = Image::from_file("x.bmp").into();
        match w {
            Widget::Image { path, .. } => assert_eq!(path, "x.bmp"),
            _ => panic!("expected Image"),
        }
    }
}
