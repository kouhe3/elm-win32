//! A declarative, retained-mode Win32 GUI framework built on
//! [The Elm Architecture]: a pure `Model`/`Msg`/`update` loop drives a
//! declaration tree that the runtime reconciles into real native controls.
//!
//! Layout is delegated to [taffy] (flexbox), sizes are written in 96-dpi
//! logical pixels and scaled by the window's real DPI factor, and controls are
//! created with classic Win32 common-control classes.
//!
//! ```no_run
//! use elm_win32::{Button, Cmd, Column, Label, Program, Widget, WindowConfig};
//!
//! #[derive(Clone)]
//! enum Msg {
//!     Increment,
//! }
//!
//! struct Counter;
//!
//! impl Program for Counter {
//!     type Model = i32;
//!     type Msg = Msg;
//!
//!     fn init(&self) -> (Self::Model, Cmd<Self::Msg>) {
//!         (0, Cmd::none())
//!     }
//!
//!     fn update(&self, msg: Self::Msg, model: &mut Self::Model) -> Cmd<Self::Msg> {
//!         match msg {
//!             Msg::Increment => *model += 1,
//!         }
//!         Cmd::none()
//!     }
//!
//!     fn view(&self, model: &Self::Model) -> Widget<Self::Msg> {
//!         Column::new()
//!             .padding_all(16)
//!             .spacing(8)
//!             .push(Label::new(&format!("Count: {model}")))
//!             .push(Button::new("+1").on_click(Msg::Increment))
//!             .into()
//!     }
//! }
//!
//! fn main() {
//!     let code = Counter.run(WindowConfig::new("Counter", 320.0, 200.0));
//!     std::process::exit(code);
//! }
//! ```
//!
//! [The Elm Architecture]: https://guide.elm-lang.org/architecture/
//! [taffy]: https://github.com/DioxusLabs/taffy

mod file_dialog;
mod layout;
mod menu;
mod program;
mod reconciler;
mod runtime;
mod style;
mod widget;
mod widgets;
mod wndproc;

pub use layout::{Align, Edges, LayoutEngine, LayoutStyle, Length};
pub use menu::{Menu, MenuItem};
pub use program::{Cmd, Program, WindowConfig};
pub use style::{
    ButtonStyle, CheckBoxStyle, Color, ComboBoxStyle, DateTimeFormat, EditStyle, KeyCombination,
    Style,
};
pub use widget::{
    Button, Canvas, CheckBox, Column, ComboBox, ComboBoxEx, DateTime, GroupBox, Header, HotKey,
    Image, IpAddress, KeyExt, Label, ListBox, ListView, MonthCalendar, ProgressBar, RadioButton,
    Rect, RichEdit, Row, ScrollBar, ScrollView, StatusBar, SysLink, TabControl, TextEdit,
    ToggleHandler, Toolbar, Trackbar, TreeNode, TreeView, UpDown, Widget,
};
pub use widgets::canvas::{CanvasContext, CanvasDraw};
