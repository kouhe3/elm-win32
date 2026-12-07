//! Shared visual and layout style values used by every builder.

pub use crate::layout::{Align, Edges, LayoutStyle, Length};

/// An explicit rectangle in 96-dpi logical pixels.
///
/// Builders normally leave this at [`Rect::ZERO`] and let the layout engine
/// compute the rectangle; `Style::pos`/`Style::size` fill it in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    /// Left edge.
    pub x: f32,
    /// Top edge.
    pub y: f32,
    /// Width.
    pub w: f32,
    /// Height.
    pub h: f32,
}

impl Rect {
    /// A zero-sized rectangle at the origin.
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        w: 0.0,
        h: 0.0,
    };
}

impl Default for Rect {
    fn default() -> Self {
        Self::ZERO
    }
}

/// Push-button style (`BS_*` subset).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ButtonStyle {
    /// Standard push button (`BS_PUSHBUTTON`).
    #[default]
    Normal,
    /// Flat push button (`BS_FLAT`).
    Flat,
    /// Default (accented) push button (`BS_DEFPUSHBUTTON`).
    Default,
    /// Command link (`BS_COMMANDLINK`): a large button with a bold title.
    CommandLink,
}

impl ButtonStyle {
    pub(crate) fn win32_style(self) -> u32 {
        match self {
            ButtonStyle::Normal => 0,
            ButtonStyle::Flat => 0x00008000,        // BS_FLAT
            ButtonStyle::Default => 0x00000001,     // BS_DEFPUSHBUTTON
            ButtonStyle::CommandLink => 0x0000000E, // BS_COMMANDLINK
        }
    }
}

/// Check-box style (`BS_*` subset).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CheckBoxStyle {
    /// Clicking toggles the box automatically (`BS_AUTOCHECKBOX`, default).
    #[default]
    Auto, // BS_AUTOCHECKBOX
    /// Clicking sends a notification only; the app sets the check state
    /// (`BS_CHECKBOX`).
    Manual, // BS_CHECKBOX
    /// Three states, toggled by the app (`BS_3STATE`).
    ThreeState, // BS_3STATE
    /// Three states, toggled automatically (`BS_AUTO3STATE`).
    Auto3State, // BS_AUTO3STATE
}

impl CheckBoxStyle {
    pub(crate) fn win32_style(self) -> u32 {
        match self {
            CheckBoxStyle::Auto => 0x0003,
            CheckBoxStyle::Manual => 0x0002,
            CheckBoxStyle::ThreeState => 0x0005,
            CheckBoxStyle::Auto3State => 0x0006,
        }
    }
}

/// Combo-box style (`CBS_*` subset).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ComboBoxStyle {
    /// Drop-down list: the text field is read-only (`CBS_DROPDOWNLIST`, default).
    #[default]
    DropdownList,
    /// Drop-down with an editable text field (`CBS_DROPDOWN`).
    Dropdown,
    /// Permanently open list above the text field (`CBS_SIMPLE`).
    Simple,
}

impl ComboBoxStyle {
    pub(crate) fn win32_style(self) -> u32 {
        match self {
            ComboBoxStyle::Simple => 0x0001,
            ComboBoxStyle::Dropdown => 0x0002,
            ComboBoxStyle::DropdownList => 0x0003,
        }
    }
}

/// Date/time picker display format (`DTS_*` subset).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DateTimeFormat {
    /// Locale short date (`DTS_SHORTDATEFORMAT`, default).
    #[default]
    ShortDate,
    /// Locale long date (`DTS_LONGDATEFORMAT`).
    LongDate,
    /// Time only (`DTS_TIMEFORMAT`).
    Time,
    /// Short date with a four-digit year (`DTS_SHORTDATECENTURYFORMAT`).
    ShortDateCentury,
}

impl DateTimeFormat {
    pub(crate) fn win32_style(self) -> u32 {
        match self {
            DateTimeFormat::ShortDate => 0x0000,
            DateTimeFormat::Time => 0x0009,
            DateTimeFormat::LongDate => 0x0004,
            DateTimeFormat::ShortDateCentury => 0x000C,
        }
    }
}

/// Edit-control content style (`ES_*` subset).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EditStyle {
    /// One line of text (default).
    #[default]
    SingleLine,
    /// Multi-line editor with Enter producing a new line.
    MultiLine,
    /// Multi-line, read-only (`ES_MULTILINE | ES_READONLY`).
    MultiLineReadOnly,
    /// Single-line, read-only (`ES_READONLY`).
    ReadOnly,
    /// Password field (`ES_PASSWORD`).
    Password,
    /// Digits only (`ES_NUMBER`).
    Number,
}

impl EditStyle {
    pub(crate) fn win32_style(self) -> u32 {
        match self {
            EditStyle::SingleLine => 0,
            EditStyle::MultiLine => 0x0004, // ES_MULTILINE
            EditStyle::MultiLineReadOnly => 0x0004 | 0x0800, // ES_MULTILINE | ES_READONLY
            EditStyle::ReadOnly => 0x0800,  // ES_READONLY
            EditStyle::Password => 0x0020,  // ES_PASSWORD
            EditStyle::Number => 0x2000,    // ES_NUMBER
        }
    }
}

/// A `COLORREF` value: `0x00BBGGRR`, not RGB.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color(u32);

impl Color {
    /// White.
    pub const WHITE: Self = Self(0x00FFFFFF);
    /// Black.
    pub const BLACK: Self = Self(0x00000000);
    /// Mid gray.
    pub const GRAY: Self = Self(0x00808080);
    /// Light gray.
    pub const LIGHT_GRAY: Self = Self(0x00E0E0E0);

    /// Build a color from 8-bit components.
    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
    }

    pub(crate) fn to_colorref(self) -> u32 {
        self.0
    }
}

impl From<u32> for Color {
    fn from(v: u32) -> Self {
        Self(v)
    }
}

/// A hot-key combination: virtual-key code plus `MOD_*` modifier bits.
///
/// The `modifiers` byte uses the Win32 `MOD_ALT` (1), `MOD_CONTROL` (2),
/// `MOD_SHIFT` (4) and `MOD_WIN` (8) flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeyCombination {
    /// Virtual-key code, for example `0x41` for the `A` key.
    pub virtual_key: u8,
    /// `MOD_*` modifier bits.
    pub modifiers: u8,
}

impl KeyCombination {
    /// Build a combination from a virtual-key code and `MOD_*` bits.
    pub const fn new(virtual_key: u8, modifiers: u8) -> Self {
        Self {
            virtual_key,
            modifiers,
        }
    }

    /// The packed `HKM_SETHOTKEY` word (`vk | modifiers << 8`).
    pub(crate) fn to_word(self) -> u16 {
        u16::from(self.virtual_key) | (u16::from(self.modifiers) << 8)
    }

    /// Decode a packed `HKM_GETHOTKEY` word.
    pub(crate) fn from_word(word: u16) -> Self {
        Self {
            virtual_key: word as u8,
            modifiers: (word >> 8) as u8,
        }
    }
}

/// Accumulated per-widget style: bounds, flex layout and native flags.
///
/// Builders start from `Style::default()` and collect calls made on the
/// widget (`.width(...)`, `.on_click(...)`, `.style(|s| ...)`); the conversion
/// into [`Widget`](crate::Widget) splits it into the variant fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Style {
    /// Explicit position and size; zero when the layout engine decides.
    pub bounds: Rect,
    /// Flex properties (size, padding, margin, gaps, alignment).
    pub layout: LayoutStyle,
    /// Native push-button style.
    pub button_style: ButtonStyle,
    /// Native check-box style.
    pub checkbox_style: CheckBoxStyle,
    /// Native combo-box style.
    pub combobox_style: ComboBoxStyle,
    /// Date/time picker format.
    pub datetime_format: DateTimeFormat,
    /// Edit-control content style.
    pub edit_style: EditStyle,
    /// Text color for edit controls; `None` keeps the system default.
    pub text_color: Option<Color>,
    /// Background color for edit controls; `None` keeps the system default.
    pub bg_color: Option<Color>,
    /// Whether the native control accepts input (`EnableWindow`). Defaults to
    /// `true`.
    pub enabled: bool,
    /// Whether the native control is shown (`ShowWindow`). Defaults to `true`.
    ///
    /// Hiding keeps the node's layout slot, so the rest of the UI does not
    /// move. Use [`Widget::None`](crate::Widget::None) (or an `if` that
    /// returns one) when a hidden branch should not take space at all.
    pub visible: bool,
    /// Hover text shown by the shared tooltip control; `None` shows no tip.
    pub tooltip: Option<String>,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            bounds: Rect::default(),
            layout: LayoutStyle::default(),
            button_style: ButtonStyle::default(),
            checkbox_style: CheckBoxStyle::default(),
            combobox_style: ComboBoxStyle::default(),
            datetime_format: DateTimeFormat::default(),
            edit_style: EditStyle::default(),
            text_color: None,
            bg_color: None,
            enabled: true,
            visible: true,
            tooltip: None,
        }
    }
}

impl Style {
    /// An empty style with default layout and native flags.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set an absolute position (logical pixels) instead of relying on layout.
    pub fn pos(mut self, x: f32, y: f32) -> Self {
        self.bounds.x = x;
        self.bounds.y = y;
        self
    }

    /// Set an absolute size in logical pixels.
    pub fn size(mut self, w: f32, h: f32) -> Self {
        self.bounds.w = w;
        self.bounds.h = h;
        self
    }

    /// Set the width (pixels, percent or fill) and record its pixel value.
    pub fn width(mut self, w: impl Into<Length>) -> Self {
        let l = w.into();
        self.bounds.w = match l {
            Length::Px(px) => px,
            _ => 0.0,
        };
        self.layout.width = l;
        self
    }

    /// Set the height (pixels, percent or fill) and record its pixel value.
    pub fn height(mut self, h: impl Into<Length>) -> Self {
        let l = h.into();
        self.bounds.h = match l {
            Length::Px(px) => px,
            _ => 0.0,
        };
        self.layout.height = l;
        self
    }

    /// Minimum width.
    pub fn min_width(mut self, w: impl Into<Length>) -> Self {
        self.layout.min_width = w.into();
        self
    }

    /// Minimum height.
    pub fn min_height(mut self, h: impl Into<Length>) -> Self {
        self.layout.min_height = h.into();
        self
    }

    /// Maximum width.
    pub fn max_width(mut self, w: impl Into<Length>) -> Self {
        self.layout.max_width = w.into();
        self
    }

    /// Maximum height.
    pub fn max_height(mut self, h: impl Into<Length>) -> Self {
        self.layout.max_height = h.into();
        self
    }

    /// Per-side padding.
    pub fn padding(mut self, p: Edges) -> Self {
        self.layout.padding = p;
        self
    }

    /// Uniform padding.
    pub fn padding_all(mut self, p: impl Into<Length>) -> Self {
        self.layout.padding = Edges::all(p);
        self
    }

    /// Per-side margin.
    pub fn margin(mut self, m: Edges) -> Self {
        self.layout.margin = m;
        self
    }

    /// Uniform margin.
    pub fn margin_all(mut self, m: impl Into<Length>) -> Self {
        self.layout.margin = Edges::all(m);
        self
    }

    /// Set the row and column gap.
    pub fn gap(mut self, g: impl Into<Length>) -> Self {
        let val = g.into();
        self.layout.gap_row = val;
        self.layout.gap_col = val;
        self
    }

    /// Alias for [`gap`](Style::gap).
    pub fn spacing(self, s: impl Into<Length>) -> Self {
        self.gap(s)
    }

    /// Share of the parent's free main-axis space.
    pub fn flex_grow(mut self, g: f32) -> Self {
        self.layout.flex_grow = g;
        self
    }

    /// Shrink factor when space is tight.
    pub fn flex_shrink(mut self, s: f32) -> Self {
        self.layout.flex_shrink = s;
        self
    }

    /// Cross-axis alignment inside the parent.
    pub fn align_items(mut self, a: Align) -> Self {
        self.layout.align_items = Some(a);
        self
    }

    /// Main-axis distribution of children.
    pub fn justify_content(mut self, j: Align) -> Self {
        self.layout.justify_content = Some(j);
        self
    }

    /// Override the parent's cross-axis alignment for this node.
    pub fn align_self(mut self, a: Align) -> Self {
        self.layout.align_self = Some(a);
        self
    }

    /// Replace the whole layout style.
    pub fn layout(mut self, l: LayoutStyle) -> Self {
        self.layout = l;
        self
    }
    /// Select the native push-button style.
    pub fn button_style(mut self, s: ButtonStyle) -> Self {
        self.button_style = s;
        self
    }

    /// Select the native check-box style.
    pub fn checkbox_style(mut self, s: CheckBoxStyle) -> Self {
        self.checkbox_style = s;
        self
    }

    /// Select the native combo-box style.
    pub fn combobox_style(mut self, s: ComboBoxStyle) -> Self {
        self.combobox_style = s;
        self
    }

    /// Select the date/time display format.
    pub fn datetime_format(mut self, f: DateTimeFormat) -> Self {
        self.datetime_format = f;
        self
    }

    /// Select the edit content style.
    pub fn edit_style(mut self, s: EditStyle) -> Self {
        self.edit_style = s;
        self
    }

    /// Set the edit text color.
    pub fn text_color(mut self, c: Color) -> Self {
        self.text_color = Some(c);
        self
    }

    /// Set the edit background color.
    pub fn bg_color(mut self, c: Color) -> Self {
        self.bg_color = Some(c);
        self
    }

    /// Enable or disable the native control.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Show or hide the native control while keeping its layout slot.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Set the hover text shown by the shared tooltip control.
    pub fn tooltip(mut self, text: &str) -> Self {
        self.tooltip = Some(text.to_string());
        self
    }
}
