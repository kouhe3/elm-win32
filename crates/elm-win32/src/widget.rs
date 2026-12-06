//! The declarative tree: [`Widget`], its variants, and the builder types that
//! produce them. [`Program::view`](crate::Program::view) returns one tree per
//! render; the runtime reconciles it against the previous tree and reuses
//! native controls instead of recreating them.

use crate::style::{Align, Edges, LayoutStyle, Length, Style};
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
    /// Push button, built by [`Button`].
    Button {
        text: String,
        on_click: Option<Msg>,
        bounds: Rect,
        layout: LayoutStyle,
        button_style: u32,
    },
    /// Static text, built by [`Label`].
    Label {
        text: String,
        bounds: Rect,
        layout: LayoutStyle,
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
    },
    /// Single-selection list box, built by [`ListBox`].
    ListBox {
        items: Vec<String>,
        on_select: Option<fn(usize) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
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
    },
    /// Extended combo box (`ComboBoxEx`), built by [`ComboBoxEx`].
    ComboBoxEx {
        items: Vec<String>,
        selected: Option<usize>,
        on_select: Option<fn(usize) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
    },
    /// Date/time picker, built by [`DateTime`].
    #[allow(clippy::type_complexity)]
    DateTime {
        format: u32,
        on_change: Option<fn(u16, u16, u16, u16, u16, u16) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
    },
    /// Check box, built by [`CheckBox`].
    CheckBox {
        text: String,
        check_state: i32,
        checkbox_style: u32,
        on_toggle: Option<ToggleHandler<Msg>>,
        bounds: Rect,
        layout: LayoutStyle,
    },
    /// Radio button, built by [`RadioButton`].
    RadioButton {
        text: String,
        checked: bool,
        group: bool,
        on_toggle: Option<ToggleHandler<Msg>>,
        bounds: Rect,
        layout: LayoutStyle,
    },
    /// Group box frame, built by [`GroupBox`].
    GroupBox {
        text: String,
        bounds: Rect,
        layout: LayoutStyle,
    },
    /// Column header control, built by [`Header`].
    Header {
        columns: Vec<(String, f32)>,
        header_style: u32,
        on_column_click: Option<fn(usize) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
    },
    /// Tab control, built by [`TabControl`].
    TabControl {
        tabs: Vec<String>,
        selected: Option<usize>,
        tab_style: u32,
        on_tab_change: Option<fn(usize) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
    },
    /// Toolbar of text buttons, built by [`Toolbar`].
    Toolbar {
        buttons: Vec<String>,
        toolbar_style: u32,
        on_button_click: Option<fn(usize) -> Msg>,
        bounds: Rect,
        layout: LayoutStyle,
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
    },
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
    Trackbar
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
            Widget::Column { .. } | Widget::Row { .. }
        )
    }

    /// Child nodes of a container; empty for leaf nodes.
    pub fn children(&self) -> &[Widget<Msg>] {
        match self.without_key() {
            Widget::Column { children, .. } | Widget::Row { children, .. } => children,
            _ => &[],
        }
    }

    /// Whether two nodes share a variant and can therefore be updated in place.
    pub fn variant_eq(&self, other: &Self) -> bool {
        std::mem::discriminant(self.without_key()) == std::mem::discriminant(other.without_key())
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
            | Widget::Trackbar { bounds, .. } => *bounds,
            _ => Rect::ZERO,
        }
    }

    /// The flex layout style attached to this node.
    pub fn layout_style(&self) -> LayoutStyle {
        match self.without_key() {
            Widget::Column { layout, .. }
            | Widget::Row { layout, .. }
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
            | Widget::Trackbar { layout, .. } => *layout,
            Widget::None | Widget::Keyed { .. } => LayoutStyle::default(),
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

flex_builder!(Column);
flex_builder!(Row);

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

    pub fn flex_grow(mut self, g: f32) -> Self {
        self.style = self.style.flex_grow(g);
        self
    }

    pub fn align_self(mut self, a: Align) -> Self {
        self.style = self.style.align_self(a);
        self
    }

    /// Adjust the shared [`Style`]: button style, padding, colors, bounds.
    pub fn style(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.style = f(self.style);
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

    pub fn width(mut self, w: impl Into<Length>) -> Self {
        self.style = self.style.width(w);
        self
    }

    pub fn height(mut self, h: impl Into<Length>) -> Self {
        self.style = self.style.height(h);
        self
    }

    pub fn flex_grow(mut self, g: f32) -> Self {
        self.style = self.style.flex_grow(g);
        self
    }

    pub fn style(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.style = f(self.style);
        self
    }
}

impl<Msg> From<Label<Msg>> for Widget<Msg> {
    fn from(l: Label<Msg>) -> Self {
        Widget::Label {
            text: l.text,
            bounds: l.style.bounds,
            layout: l.style.layout,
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

    /// Explicit width in logical pixels (or percent/fill).
    pub fn width(mut self, w: impl Into<Length>) -> Self {
        self.style = self.style.width(w);
        self
    }

    pub fn height(mut self, h: impl Into<Length>) -> Self {
        self.style = self.style.height(h);
        self
    }

    pub fn flex_grow(mut self, g: f32) -> Self {
        self.style = self.style.flex_grow(g);
        self
    }

    /// Adjust the shared [`Style`], e.g. `.style(|s| s.edit_style(EditStyle::Password))`,
    /// `.text_color(...)`, `.bg_color(...)`.
    pub fn style(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.style = f(self.style);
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
        }
    }
}

/// Single-selection list box (`LBS_NOTIFY`, vertical scrollbar).
///
/// [`on_select`](ListBox::on_select) receives the zero-based index of the
/// clicked item; replace `items` from the model to refresh the contents.
pub struct ListBox<Msg> {
    items: Vec<String>,
    on_select: Option<fn(usize) -> Msg>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> ListBox<Msg> {
    /// Create a list box with `items` in order.
    pub fn new(items: &[&str]) -> Self {
        Self {
            items: items.iter().map(|s| s.to_string()).collect(),
            on_select: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Emit a message built from the newly selected index.
    pub fn on_select(mut self, f: fn(usize) -> Msg) -> Self {
        self.on_select = Some(f);
        self
    }

    pub fn width(mut self, w: impl Into<Length>) -> Self {
        self.style = self.style.width(w);
        self
    }

    pub fn height(mut self, h: impl Into<Length>) -> Self {
        self.style = self.style.height(h);
        self
    }

    pub fn flex_grow(mut self, g: f32) -> Self {
        self.style = self.style.flex_grow(g);
        self
    }

    pub fn style(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.style = f(self.style);
        self
    }
}

impl<Msg> From<ListBox<Msg>> for Widget<Msg> {
    fn from(lb: ListBox<Msg>) -> Self {
        Widget::ListBox {
            items: lb.items,
            on_select: lb.on_select,
            bounds: lb.style.bounds,
            layout: lb.style.layout,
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

    pub fn width(mut self, w: impl Into<Length>) -> Self {
        self.style = self.style.width(w);
        self
    }

    pub fn height(mut self, h: impl Into<Length>) -> Self {
        self.style = self.style.height(h);
        self
    }

    pub fn style(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.style = f(self.style);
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

    pub fn width(mut self, w: impl Into<Length>) -> Self {
        self.style = self.style.width(w);
        self
    }

    pub fn height(mut self, h: impl Into<Length>) -> Self {
        self.style = self.style.height(h);
        self
    }

    pub fn style(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.style = f(self.style);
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

    pub fn width(mut self, w: impl Into<Length>) -> Self {
        self.style = self.style.width(w);
        self
    }

    pub fn height(mut self, h: impl Into<Length>) -> Self {
        self.style = self.style.height(h);
        self
    }

    pub fn style(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.style = f(self.style);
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

    pub fn width(mut self, w: impl Into<Length>) -> Self {
        self.style = self.style.width(w);
        self
    }

    pub fn height(mut self, h: impl Into<Length>) -> Self {
        self.style = self.style.height(h);
        self
    }

    pub fn style(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.style = f(self.style);
        self
    }
}

impl<Msg> From<GroupBox<Msg>> for Widget<Msg> {
    fn from(gb: GroupBox<Msg>) -> Self {
        Widget::GroupBox {
            text: gb.text,
            bounds: gb.style.bounds,
            layout: gb.style.layout,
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

    pub fn width(mut self, w: impl Into<Length>) -> Self {
        self.style = self.style.width(w);
        self
    }

    pub fn height(mut self, h: impl Into<Length>) -> Self {
        self.style = self.style.height(h);
        self
    }

    pub fn style(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.style = f(self.style);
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
    #[allow(clippy::type_complexity)]
    on_change: Option<fn(u16, u16, u16, u16, u16, u16) -> Msg>,
    style: Style,
    _phantom: std::marker::PhantomData<fn(Msg)>,
}

impl<Msg> DateTime<Msg> {
    /// Create a picker showing the current date in the default format.
    pub fn new() -> Self {
        Self {
            on_change: None,
            style: Style::new(),
            _phantom: std::marker::PhantomData,
        }
    }

    /// Emit a message built from the new date and time components.
    #[allow(clippy::type_complexity)]
    pub fn on_change(mut self, f: fn(u16, u16, u16, u16, u16, u16) -> Msg) -> Self {
        self.on_change = Some(f);
        self
    }

    pub fn width(mut self, w: impl Into<Length>) -> Self {
        self.style = self.style.width(w);
        self
    }

    pub fn height(mut self, h: impl Into<Length>) -> Self {
        self.style = self.style.height(h);
        self
    }

    pub fn style(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.style = f(self.style);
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
            on_change: dt.on_change,
            bounds: dt.style.bounds,
            layout: dt.style.layout,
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

    pub fn style(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.style = f(self.style);
        self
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

    pub fn width(mut self, w: impl Into<Length>) -> Self {
        self.style = self.style.width(w);
        self
    }

    pub fn height(mut self, h: impl Into<Length>) -> Self {
        self.style = self.style.height(h);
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

    pub fn width(mut self, w: impl Into<Length>) -> Self {
        self.style = self.style.width(w);
        self
    }

    pub fn height(mut self, h: impl Into<Length>) -> Self {
        self.style = self.style.height(h);
        self
    }

    pub fn style(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.style = f(self.style);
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

    pub fn width(mut self, w: impl Into<Length>) -> Self {
        self.style = self.style.width(w);
        self
    }

    pub fn height(mut self, h: impl Into<Length>) -> Self {
        self.style = self.style.height(h);
        self
    }

    pub fn style(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.style = f(self.style);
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

    pub fn width(mut self, w: impl Into<Length>) -> Self {
        self.style = self.style.width(w);
        self
    }

    pub fn height(mut self, h: impl Into<Length>) -> Self {
        self.style = self.style.height(h);
        self
    }

    pub fn style(mut self, f: impl FnOnce(Style) -> Style) -> Self {
        self.style = f(self.style);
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
        }
    }
}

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
}
