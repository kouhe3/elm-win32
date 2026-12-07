use crate::menu::Menu;
use crate::runtime::{Runtime, RuntimeHandle};
use crate::style::KeyCombination;
use crate::widget::Widget;
use crate::wndproc::wndproc;
use std::mem;
use std::path::PathBuf;
use std::result::Result;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::{
    CLEARTYPE_QUALITY, CreateFontIndirectW, DEFAULT_CHARSET, HFONT, LOGFONTW,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForSystem, GetDpiForWindow,
    SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, IsWindowEnabled, SetFocus, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::*;

/// A side effect requested by `update`.
///
/// Effects are executed by the runtime after `update` returns, in the order
/// they appear in the command. They exist so a pure `update` can still ask
/// for window-level actions (topmost, focus, timers, quit).
pub enum Effect<Msg> {
    /// Add or remove `WS_EX_TOPMOST` and move the window in the z-order.
    SetTopmost(bool),
    /// Return focus to the window that was foreground before this one opened.
    RestoreFocus,
    /// Destroy the window and exit the message loop with this process code.
    Quit(i32),
    /// Install a `WM_TIMER` that posts `msg` every `ms` milliseconds.
    SetTimer { id: usize, ms: u32, msg: Msg },
    /// Remove the timer previously installed with this `id`.
    KillTimer(usize),
    /// Show a modal confirmation and map its result to a message.
    Confirm {
        title: String,
        text: String,
        on_result: fn(bool) -> Msg,
    },
    /// Select one existing file with a native dialog.
    OpenFile {
        title: String,
        filters: Vec<u16>,
        on_result: fn(Result<Option<PathBuf>, u32>) -> Msg,
    },
    /// Select a destination with a native save dialog and overwrite confirmation.
    SaveFile {
        title: String,
        filters: Vec<u16>,
        on_result: fn(Result<Option<PathBuf>, u32>) -> Msg,
    },
    /// Run a closure on a worker thread and deliver the message it returns.
    ///
    /// The message travels through the message loop, so it is processed like
    /// any other input; results of concurrent commands may arrive in any
    /// order. A panic inside the closure ends only the worker thread.
    Perform(Box<dyn FnOnce() -> Msg + Send>),
}

/// The result of `init`/`update`: messages to feed back into the loop and
/// side effects for the runtime to execute.
///
/// Plain messages are queued in order; effects run immediately after the
/// producing `update` returns.
pub struct Cmd<Msg> {
    pub(crate) msgs: Vec<Msg>,
    pub(crate) effects: Vec<Effect<Msg>>,
}

impl<Msg> Cmd<Msg> {
    /// Do nothing.
    pub fn none() -> Self {
        Cmd {
            msgs: Vec::new(),
            effects: Vec::new(),
        }
    }

    /// Queue several messages in order.
    pub fn batch(msgs: Vec<Msg>) -> Self {
        Cmd {
            msgs,
            effects: Vec::new(),
        }
    }

    /// Run a single effect.
    pub fn effect(effect: Effect<Msg>) -> Self {
        Cmd {
            msgs: Vec::new(),
            effects: vec![effect],
        }
    }

    /// Concatenate commands, preserving message and effect order.
    pub fn all(cmds: Vec<Self>) -> Self {
        let mut msgs = Vec::new();
        let mut effects = Vec::new();
        for cmd in cmds {
            msgs.extend(cmd.msgs);
            effects.extend(cmd.effects);
        }
        Cmd { msgs, effects }
    }

    /// Make the window topmost or restore it.
    pub fn set_topmost(topmost: bool) -> Self {
        Self::effect(Effect::SetTopmost(topmost))
    }

    /// Give focus back to the window that was foreground before this one.
    pub fn restore_focus() -> Self {
        Self::effect(Effect::RestoreFocus)
    }

    /// Close the window; `code` becomes the process exit code.
    pub fn quit(code: i32) -> Self {
        Self::effect(Effect::Quit(code))
    }

    /// Start a repeating timer that posts `msg` every `ms` milliseconds.
    pub fn set_timer(id: usize, ms: u32, msg: Msg) -> Self {
        Self::effect(Effect::SetTimer { id, ms, msg })
    }

    /// Stop the timer started with `id`.
    pub fn kill_timer(id: usize) -> Self {
        Self::effect(Effect::KillTimer(id))
    }

    /// Run `work` on a background thread and feed the message it returns back
    /// into [`Program::update`].
    ///
    /// This is how to do slow work — file I/O, network calls, long
    /// computations — without blocking the message loop. The message is
    /// queued like any control event, so `update` still runs on the UI thread
    /// and the model never needs synchronization.
    ///
    /// ```no_run
    /// # use elm_win32::{Cmd, Label, Program, Widget, WindowConfig};
    /// # #[derive(Clone)]
    /// # enum Msg { Loaded(String) }
    /// # struct App;
    /// # impl Program for App {
    /// #     type Model = String;
    /// #     type Msg = Msg;
    /// #     fn init(&self) -> (Self::Model, Cmd<Self::Msg>) {
    /// #         (
    /// #             "loading".to_string(),
    /// #             Cmd::perform(|| Msg::Loaded("done".to_string())),
    /// #         )
    /// #     }
    /// #     fn update(&self, msg: Self::Msg, model: &mut Self::Model) -> Cmd<Self::Msg> {
    /// #         if let Msg::Loaded(text) = msg {
    /// #             *model = text;
    /// #         }
    /// #         Cmd::none()
    /// #     }
    /// #     fn view(&self, model: &Self::Model) -> Widget<Self::Msg> {
    /// #         Label::new(model).into()
    /// #     }
    /// # }
    /// # fn main() {
    /// #     App.run(WindowConfig::new("App", 320.0, 200.0));
    /// # }
    /// ```
    ///
    /// `Msg` must be `Send` because the result crosses a thread boundary.
    pub fn perform<F>(work: F) -> Self
    where
        F: FnOnce() -> Msg + Send + 'static,
        Msg: Send + 'static,
    {
        Self::effect(Effect::Perform(Box::new(work)))
    }

    /// Show an OK/Cancel dialog owned by the application window.
    ///
    /// `on_result` receives `true` for OK and `false` for Cancel, Escape,
    /// or closing the dialog. Cancel is the default button. The resulting
    /// message is delivered to [`Program::update`] after the dialog closes.
    pub fn confirm(title: &str, text: &str, on_result: fn(bool) -> Msg) -> Self {
        Self::effect(Effect::Confirm {
            title: title.into(),
            text: text.into(),
            on_result,
        })
    }

    /// Open an owned, single-selection dialog for an existing file.
    ///
    /// Each filter is a `(label, pattern)` pair, such as `("Text", "*.txt;*.log")`.
    /// The callback receives `Ok(Some(path))`, `Ok(None)` on cancellation, or
    /// `Err(code)` with a Win32 common-dialog error code. No file is read.
    ///
    /// # Panics
    /// Panics if a filter label or pattern is empty or contains a NUL.
    pub fn open_file(
        title: &str,
        filters: &[(&str, &str)],
        on_result: fn(Result<Option<PathBuf>, u32>) -> Msg,
    ) -> Self {
        Self::effect(Effect::OpenFile {
            title: title.into(),
            filters: crate::file_dialog::encode_filters(filters),
            on_result,
        })
    }

    /// Open an owned, single-selection dialog for a save destination.
    ///
    /// The native dialog prompts before accepting an existing file. Filters
    /// and callback results follow [`Self::open_file`]. No file is written.
    ///
    /// # Panics
    /// Panics if a filter label or pattern is empty or contains a NUL.
    pub fn save_file(
        title: &str,
        filters: &[(&str, &str)],
        on_result: fn(Result<Option<PathBuf>, u32>) -> Msg,
    ) -> Self {
        Self::effect(Effect::SaveFile {
            title: title.into(),
            filters: crate::file_dialog::encode_filters(filters),
            on_result,
        })
    }

    /// Split the command into its messages and effects.
    pub fn into_parts(self) -> (Vec<Msg>, Vec<Effect<Msg>>) {
        (self.msgs, self.effects)
    }

    /// Drop the effects and keep only the queued messages.
    pub fn into_vec(self) -> Vec<Msg> {
        self.msgs
    }
}

/// The main window created by [`Program::run`].
///
/// `width` and `height` are the outer window size in 96-dpi logical units, the
/// same unit every widget size uses; they are scaled by the system DPI when
/// the window is created. The client area, which layout uses, is slightly
/// smaller because it excludes the frame.
pub struct WindowConfig {
    /// Window title shown in the title bar and taskbar.
    pub title: String,
    /// Outer window width in 96-dpi logical units.
    pub width: f32,
    /// Outer window height in 96-dpi logical units.
    pub height: f32,
    /// Whether the window starts in the topmost z-order band.
    pub topmost: bool,
}

impl WindowConfig {
    /// Create a normal (non-topmost) window configuration.
    pub fn new(title: &str, width: f32, height: f32) -> Self {
        Self {
            title: title.to_string(),
            width,
            height,
            topmost: false,
        }
    }

    /// Start the window topmost.
    pub fn topmost(mut self, topmost: bool) -> Self {
        self.topmost = topmost;
        self
    }
}

/// Base font height in pixels, expressed at 96 dpi.
const BASE_FONT_PX: i32 = 14;

/// Device-pixel height of the UI font at `dpi`, rounded from the 96-dpi
/// baseline. GDI selects whole pixels anyway; rounding here keeps the font
/// size and the layout measurement derived from it in step.
fn font_px(dpi: u32) -> i32 {
    ((BASE_FONT_PX as i64 * dpi as i64 + 48) / 96) as i32
}

/// Convert a 96-dpi logical size to the physical pixels `CreateWindowExW`
/// expects, rounding to the nearest device pixel.
fn physical_size(logical: f32, dpi: u32) -> i32 {
    (logical * dpi as f32 / 96.0).round() as i32
}

/// Create the UI font sized for `dpi`, or `None` when GDI cannot create it.
/// The caller owns the returned HFONT.
///
/// The face is the system message font, the same one dialogs and message boxes
/// use: Microsoft YaHei UI on a zh-CN Windows, Segoe UI on an en-US one.
/// Hardcoding Segoe UI made GDI font-link every CJK glyph to a fallback, so a
/// mixed line carried two sets of text metrics and drifted from the native
/// controls next to it. Only the face is borrowed; the size stays at the
/// 14-dpi-unit body size the layout is designed around.
pub(crate) fn ui_font(dpi: u32) -> Option<HFONT> {
    unsafe {
        let face = system_face();
        let len = face.len().min(31);
        let mut lf = LOGFONTW {
            // lfHeight is in device pixels; a negative value asks for the
            // character height rather than the cell height.
            lfHeight: -font_px(dpi),
            lfWeight: 400,
            lfCharSet: DEFAULT_CHARSET,
            lfQuality: CLEARTYPE_QUALITY,
            ..Default::default()
        };
        lf.lfFaceName[..len].copy_from_slice(&face[..len]);
        let font = CreateFontIndirectW(&lf);
        (!font.is_invalid()).then_some(font)
    }
}

/// UTF-16 face name of the system message font, or `Segoe UI` when the query
/// fails.
fn system_face() -> Vec<u16> {
    let mut metrics = NONCLIENTMETRICSW {
        cbSize: mem::size_of::<NONCLIENTMETRICSW>() as u32,
        ..Default::default()
    };
    let queried = unsafe {
        SystemParametersInfoW(
            SPI_GETNONCLIENTMETRICS,
            metrics.cbSize,
            Some(&mut metrics as *mut _ as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    let face: Vec<u16> = if queried.is_ok() {
        metrics
            .lfMessageFont
            .lfFaceName
            .iter()
            .copied()
            .take_while(|unit| *unit != 0)
            .collect()
    } else {
        Vec::new()
    };
    if face.is_empty() {
        "Segoe UI".encode_utf16().collect()
    } else {
        face
    }
}

/// The Elm Architecture program: a model, messages, a pure update and a view.
///
/// `run` creates the window, owns the model and message loop, and calls
/// `update` for every message the controls produce. The view is re-evaluated
/// after any message or system resize/DPI change, and the returned tree is
/// reconciled into native controls.
///
/// ```no_run
/// # use elm_win32::{Cmd, Program, Widget, WindowConfig};
/// #[derive(Clone)]
/// enum Msg {}
///
/// struct App;
///
/// impl Program for App {
///     type Model = ();
///     type Msg = Msg;
///
///     fn init(&self) -> (Self::Model, Cmd<Self::Msg>) {
///         ((), Cmd::none())
///     }
///
///     fn update(&self, msg: Msg, _model: &mut ()) -> Cmd<Msg> {
///         match msg {}
///     }
///
///     fn view(&self, _model: &()) -> Widget<Msg> {
///         Widget::None
///     }
/// }
///
/// fn main() {
///     App.run(WindowConfig::new("App", 400.0, 300.0));
/// }
/// ```
pub trait Program: Sized {
    /// Application state owned by the runtime.
    type Model;
    /// Message type produced by controls and effects.
    ///
    /// `Send` is required so [`Cmd::perform`] can deliver results from worker
    /// threads; `Clone` lets the runtime keep a message for deferred use
    /// (timers, close requests).
    type Msg: Clone + Send + 'static;

    /// Build the initial model and any startup command.
    fn init(&self) -> (Self::Model, Cmd<Self::Msg>);
    /// Apply one message to the model and return follow-up work.
    fn update(&self, msg: Self::Msg, model: &mut Self::Model) -> Cmd<Self::Msg>;
    /// Describe the window contents for the current model.
    fn view(&self, model: &Self::Model) -> Widget<Self::Msg>;

    /// Message posted when the user closes the window. Returning `None`
    /// keeps the old behavior: close destroys the window immediately.
    fn close_msg(&self) -> Option<Self::Msg> {
        None
    }

    /// Describe the application menu bar for the current model.
    fn menu(&self, _model: &Self::Model) -> Menu<Self::Msg> {
        Menu::new()
    }

    /// Bind application-local shortcuts to messages. Called once at startup.
    ///
    /// For example, `(KeyCombination::new(b'S', 2), Msg::Save)` binds Ctrl+S.
    /// Modifiers must match exactly; the first duplicate wins. A held key
    /// does not trigger repeatedly. Matching key-down events are consumed
    /// before normal control input and Tab navigation.
    fn shortcuts(&self) -> Vec<(KeyCombination, Self::Msg)> {
        Vec::new()
    }

    /// Run the program until the window closes, returning its exit code.
    fn run(self, config: WindowConfig) -> i32 {
        launch(self, config)
    }
}

/// Give the first visible, enabled `WS_TABSTOP` child the initial keyboard
/// focus, matching what a dialog template does.
fn focus_first_control(hwnd: HWND) {
    let mut first = HWND::default();
    unsafe {
        let _ = EnumChildWindows(
            Some(hwnd),
            Some(find_first_tabstop),
            LPARAM(&mut first as *mut HWND as isize),
        );
        if !first.is_invalid() {
            let _ = SetFocus(Some(first));
        }
    }
}

unsafe extern "system" fn find_first_tabstop(child: HWND, lparam: LPARAM) -> BOOL {
    let style = unsafe { GetWindowLongPtrW(child, GWL_STYLE) } as u32;
    if style & WS_TABSTOP.0 != 0
        && unsafe { IsWindowVisible(child) }.as_bool()
        && unsafe { IsWindowEnabled(child) }.as_bool()
    {
        let out = lparam.0 as *mut HWND;
        unsafe { *out = child };
        return BOOL(0);
    }
    BOOL(1)
}

fn launch<P: Program>(program: P, config: WindowConfig) -> i32 {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }

    let prev_fg = unsafe { GetForegroundWindow() };
    let hinstance =
        unsafe { HINSTANCE(GetModuleHandleW(None).expect("GetModuleHandleW failed").0) };

    let class_name = w!("ELM_WIN32_WINDOW");

    let wc = WNDCLASSW {
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(wndproc),
        hInstance: hinstance,
        lpszClassName: PCWSTR::from_raw(class_name.as_ptr()),
        ..Default::default()
    };

    if unsafe { RegisterClassW(&wc) } == 0 {
        panic!("RegisterClassW failed");
    }

    let title_h = HSTRING::from(config.title.as_str());
    let mut ex_style = WINDOW_EX_STYLE::default();
    if config.topmost {
        ex_style |= WS_EX_TOPMOST;
    }
    // Makes IsDialogMessageW treat this ordinary window as a control
    // container, so Tab and arrow-key focus navigation work without a
    // dialog template.
    ex_style |= WS_EX_CONTROLPARENT;
    // WindowConfig is expressed in 96-dpi units like every widget size, while
    // CreateWindowExW takes physical pixels. Without this scaling the same
    // configuration shrinks in logical terms on a 125%/150% display and the
    // content overflows the client area.
    let system_dpi = unsafe { GetDpiForSystem() };
    let width = physical_size(config.width, system_dpi);
    let height = physical_size(config.height, system_dpi);
    let hwnd = unsafe {
        CreateWindowExW(
            ex_style,
            class_name,
            &title_h,
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            width,
            height,
            None,
            None,
            Some(hinstance),
            None,
        )
    }
    .expect("CreateWindowExW failed");

    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        if config.topmost {
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    };

    // Create the UI font for the DPI this window opened on. A hardcoded
    // pixel height renders text at 2/3 of native dialog text on a 150%
    // display, because GDI fonts are not scaled by the system for a
    // DPI-aware process.
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    let font = ui_font(dpi);

    // Seed the runtime with this window's real DPI factor: view sizes are
    // written in 96-dpi units, so the same factor must scale fonts and
    // bounds. WM_DPICHANGED updates it later.
    let close_msg = program.close_msg();
    // The config size is the outer window size; layout must start from the
    // client area or anything that grows to fill overflows under the frame.
    let client = unsafe {
        let mut rect = RECT::default();
        let _ = GetClientRect(hwnd, &mut rect);
        (
            (rect.right - rect.left) as f32,
            (rect.bottom - rect.top) as f32,
        )
    };
    let mut runtime = Box::new(Runtime::<P::Msg>::new(
        hwnd,
        client,
        dpi as f32 / 96.0,
        font,
        prev_fg,
        close_msg,
    ));
    let runtime_ptr: *mut Runtime<P::Msg> = &mut *runtime;
    let handle = RuntimeHandle::new::<P::Msg>(runtime_ptr);
    let handle_ptr = Box::into_raw(handle);

    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, handle_ptr as isize);
    }

    // Init model
    let (mut model, init_cmd) = program.init();
    let (init_msgs, init_effects) = init_cmd.into_parts();
    for effect in init_effects {
        let _ = apply_effect(effect, hwnd, runtime_ptr);
    }
    for msg in init_msgs {
        runtime.pending_msgs.push(msg);
    }

    // Initial render
    let tree = program.view(&model);
    let menu = program.menu(&model);
    runtime.render(&tree, &menu);
    focus_first_control(hwnd);

    let shortcuts = program.shortcuts();

    // Message loop
    let mut msg = MSG::default();
    let exit_code;
    loop {
        let ret = unsafe { GetMessageW(&mut msg, None, 0, 0) };
        if ret.0 == 0 {
            exit_code = msg.wParam.0 as i32;
            break;
        }

        if let Some(action) = match_shortcut(hwnd, &msg, &shortcuts) {
            if msg.lParam.0 & (1 << 30) == 0 {
                runtime.pending_msgs.push(action.clone());
            }
        } else if unsafe { IsDialogMessageW(hwnd, &msg) }.as_bool() {
            // The dialog manager consumed a navigation key (Tab and the
            // arrow keys inside a radio group) and already dispatched it to
            // the focused control.
        } else {
            unsafe {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        // Worker threads hand their messages over through a channel and wake
        // the loop with WM_APP_PERFORM; take them before running `update`.
        runtime.drain_perform_msgs();

        // Process pending messages
        let pending: Vec<P::Msg> = mem::take(&mut runtime.pending_msgs);
        let had_pending = !pending.is_empty();
        let mut forced_quit = false;
        for m in pending {
            let cmd = program.update(m, &mut model);
            let (msgs, effects) = cmd.into_parts();
            for effect in effects {
                if apply_effect(effect, hwnd, runtime_ptr) {
                    forced_quit = true;
                    break;
                }
            }
            if forced_quit {
                break;
            }
            for batch_msg in msgs {
                runtime.pending_msgs.push(batch_msg);
            }
        }
        if forced_quit {
            exit_code = runtime.exit_code;
            break;
        }

        // Only re-render if model may have changed or system event (resize/dpi),
        // avoiding unnecessary SetWindowPos calls that can close ComboBox
        // dropdowns mid-interaction.
        if had_pending || runtime.needs_render {
            let new_tree = program.view(&model);
            let menu = program.menu(&model);
            runtime.render(&new_tree, &menu);
        }
    }

    // Cleanup
    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        let _ = Box::from_raw(handle_ptr);
    }

    exit_code
}

fn match_shortcut<'a, Msg>(
    root: HWND,
    msg: &MSG,
    shortcuts: &'a [(KeyCombination, Msg)],
) -> Option<&'a Msg> {
    if shortcuts.is_empty()
        || !matches!(msg.message, WM_KEYDOWN | WM_SYSKEYDOWN)
        || (msg.hwnd != root && !unsafe { IsChild(root, msg.hwnd) }.as_bool())
    {
        return None;
    }

    let down = |key| unsafe { GetKeyState(i32::from(key)) < 0 };
    let modifiers = u8::from(down(VK_MENU.0))
        | (u8::from(down(VK_CONTROL.0)) << 1)
        | (u8::from(down(VK_SHIFT.0)) << 2)
        | (u8::from(down(VK_LWIN.0) || down(VK_RWIN.0)) << 3);
    shortcuts.iter().find_map(|(key, action)| {
        (usize::from(key.virtual_key) == msg.wParam.0 && key.modifiers == modifiers)
            .then_some(action)
    })
}

fn apply_effect<Msg: Clone + Send + 'static>(
    effect: Effect<Msg>,
    hwnd: HWND,
    runtime: *mut Runtime<Msg>,
) -> bool {
    // MessageBoxW pumps messages that can reenter wndproc. Do not borrow
    // the runtime while the modal loop is running.
    if let Effect::Confirm {
        title,
        text,
        on_result,
    } = effect
    {
        let result = unsafe {
            MessageBoxW(
                Some(hwnd),
                &HSTRING::from(text.as_str()),
                &HSTRING::from(title.as_str()),
                MB_OKCANCEL | MB_ICONWARNING | MB_DEFBUTTON2,
            )
        };
        assert_ne!(result.0, 0, "MessageBoxW failed");
        let msg = on_result(result == IDOK);
        queue_modal_result(hwnd, unsafe { &mut *runtime }, msg);
        return false;
    }
    if let Effect::OpenFile {
        title,
        filters,
        on_result,
    } = effect
    {
        let msg = on_result(crate::file_dialog::open_file(hwnd, &title, &filters));
        queue_modal_result(hwnd, unsafe { &mut *runtime }, msg);
        return false;
    }
    if let Effect::SaveFile {
        title,
        filters,
        on_result,
    } = effect
    {
        let msg = on_result(crate::file_dialog::save_file(hwnd, &title, &filters));
        queue_modal_result(hwnd, unsafe { &mut *runtime }, msg);
        return false;
    }
    let runtime = unsafe { &mut *runtime };
    match effect {
        Effect::SetTopmost(topmost) => {
            unsafe {
                // Flip the style bit for observers, then let SetWindowPos own the
                // z-order transition. On some Windows builds the bit reads back
                // stale, but HWND_NOTOPMOST still demotes the window.
                let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
                let topmost_bit = WS_EX_TOPMOST.0 as isize;
                let new_ex = if topmost {
                    ex | topmost_bit
                } else {
                    ex & !topmost_bit
                };
                let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_ex);
                let after = if topmost {
                    Some(HWND_TOPMOST)
                } else {
                    Some(HWND_NOTOPMOST)
                };
                let _ = SetWindowPos(
                    hwnd,
                    after,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
            false
        }
        Effect::RestoreFocus => {
            unsafe {
                if !runtime.prev_fg.0.is_null() {
                    let _ = SetForegroundWindow(runtime.prev_fg);
                }
            }
            false
        }
        Effect::Quit(code) => {
            runtime.exit_code = code;
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
            true
        }
        Effect::SetTimer { id, ms, msg } => {
            unsafe {
                SetTimer(Some(hwnd), id, ms, None);
            }
            runtime.timer_msgs.insert(id, msg);
            false
        }
        Effect::KillTimer(id) => {
            unsafe {
                let _ = KillTimer(Some(hwnd), id);
            }
            runtime.timer_msgs.remove(&id);
            false
        }
        Effect::Perform(work) => {
            runtime.spawn_perform(work);
            false
        }
        Effect::Confirm { .. } | Effect::OpenFile { .. } | Effect::SaveFile { .. } => {
            unreachable!()
        }
    }
}

fn queue_modal_result<Msg: Clone>(hwnd: HWND, runtime: &mut Runtime<Msg>, msg: Msg) {
    runtime.pending_msgs.push(msg);
    unsafe { PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0)) }
        .expect("wake message loop after modal dialog");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone)]
    enum Msg {
        Click,
    }

    struct TestModel {
        count: i32,
    }

    struct TestApp;

    impl Program for TestApp {
        type Model = TestModel;
        type Msg = Msg;

        fn init(&self) -> (Self::Model, Cmd<Self::Msg>) {
            (TestModel { count: 0 }, Cmd::none())
        }

        fn update(&self, msg: Self::Msg, model: &mut Self::Model) -> Cmd<Self::Msg> {
            match msg {
                Msg::Click => model.count += 1,
            }
            Cmd::none()
        }

        fn view(&self, _model: &Self::Model) -> Widget<Self::Msg> {
            Widget::None
        }
    }

    #[test]
    fn test_cmd_none() {
        let cmd: Cmd<Msg> = Cmd::none();
        assert!(cmd.into_vec().is_empty());
    }

    #[test]
    fn test_program_init() {
        let app = TestApp;
        let (model, cmd) = app.init();
        assert_eq!(model.count, 0);
        assert!(cmd.into_vec().is_empty());
    }

    #[test]
    fn test_program_update() {
        let app = TestApp;
        let mut model = TestModel { count: 0 };
        let cmd = app.update(Msg::Click, &mut model);
        assert_eq!(model.count, 1);
        assert!(cmd.into_vec().is_empty());
    }

    #[test]
    fn test_perform_wakes_native_message_queue() {
        use std::time::{Duration, Instant};

        // A message-only window has a real HWND and queue without taking
        // foreground focus or requiring a user to interact with the desktop.
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("STATIC"),
                w!(""),
                WINDOW_STYLE::default(),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                None,
                None,
            )
        }
        .expect("create message-only test window");
        let mut runtime = Runtime::new(hwnd, (0.0, 0.0), 1.0, None, HWND::default(), None);
        let ui_thread = std::thread::current().id();
        let (_, effects) = Cmd::perform(|| std::thread::current().id()).into_parts();
        for effect in effects {
            let _ = apply_effect(effect, hwnd, &mut runtime);
        }

        let mut wake = MSG::default();
        let deadline = Instant::now() + Duration::from_secs(2);
        let woke = loop {
            if unsafe { PeekMessageW(&mut wake, Some(hwnd), WM_APP, 0xBFFF, PM_REMOVE) }.as_bool() {
                break true;
            }
            if Instant::now() >= deadline {
                break false;
            }
            std::thread::sleep(Duration::from_millis(1));
        };
        runtime.drain_perform_msgs();
        unsafe { DestroyWindow(hwnd) }.expect("destroy message-only test window");

        assert!(woke, "background result did not wake the Win32 queue");
        assert_eq!(runtime.pending_msgs.len(), 1);
        assert_ne!(runtime.pending_msgs[0], ui_thread);
    }

    #[test]
    #[ignore = "injects keyboard input; run in a dedicated Windows session"]
    fn ctrl_s_reaches_update_with_edit_focused() {
        use crate::TextEdit;
        use windows::Win32::UI::Input::KeyboardAndMouse::{
            GetActiveWindow, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
            SendInput, VIRTUAL_KEY, VK_LCONTROL,
        };

        #[derive(Clone)]
        enum ShortcutMsg {
            Save,
            Timeout,
        }

        struct ShortcutApp;

        impl Program for ShortcutApp {
            type Model = ();
            type Msg = ShortcutMsg;

            fn init(&self) -> ((), Cmd<ShortcutMsg>) {
                ((), Cmd::set_timer(1, 2000, ShortcutMsg::Timeout))
            }

            fn view(&self, _: &()) -> Widget<ShortcutMsg> {
                TextEdit::new("editable").into()
            }

            fn shortcuts(&self) -> Vec<(KeyCombination, ShortcutMsg)> {
                // This hook runs after the initial render and focus setup.
                let hwnd = unsafe { GetActiveWindow() };
                assert!(!hwnd.0.is_null());
                assert_eq!(unsafe { GetForegroundWindow() }, hwnd);
                assert!(unsafe {
                    IsChild(
                        hwnd,
                        windows::Win32::UI::Input::KeyboardAndMouse::GetFocus(),
                    )
                    .as_bool()
                });
                let key = |w_vk, up| INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wVk: w_vk,
                            dwFlags: if up {
                                KEYEVENTF_KEYUP
                            } else {
                                Default::default()
                            },
                            ..Default::default()
                        },
                    },
                };
                let s = VIRTUAL_KEY(u16::from(b'S'));
                let input = [
                    key(VK_LCONTROL, false),
                    key(s, false),
                    key(s, true),
                    key(VK_LCONTROL, true),
                ];
                assert_eq!(
                    unsafe { SendInput(&input, size_of::<INPUT>() as i32) },
                    input.len() as u32
                );
                vec![(KeyCombination::new(b'S', 2), ShortcutMsg::Save)]
            }

            fn update(&self, msg: ShortcutMsg, _: &mut ()) -> Cmd<ShortcutMsg> {
                Cmd::quit(match msg {
                    ShortcutMsg::Save => 0,
                    ShortcutMsg::Timeout => 1,
                })
            }
        }

        assert_eq!(
            ShortcutApp.run(WindowConfig::new("Shortcut regression", 320.0, 160.0)),
            0,
            "Ctrl+S did not reach update"
        );
    }

    #[test]
    #[ignore = "opens native modal dialogs; run in an interactive Windows session"]
    fn confirmation_delivers_native_dialog_results() {
        const TITLE: PCWSTR = w!("elm-win32 confirmation regression");
        const CASES: [(u32, WPARAM, bool); 4] = [
            (WM_COMMAND, WPARAM(IDOK.0 as usize), true),
            (WM_COMMAND, WPARAM(IDCANCEL.0 as usize), false),
            (WM_KEYDOWN, WPARAM(27), false),
            (WM_CLOSE, WPARAM(0), false),
        ];

        std::thread_local! {
            static CASE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
        }

        unsafe extern "system" fn dismiss(_: HWND, _: u32, timer: usize, _: u32) {
            if let Ok(dialog) = unsafe { FindWindowW(w!("#32770"), TITLE) } {
                let (message, key, _) = CASE.with(|case| CASES[case.get()]);
                unsafe {
                    let _ = KillTimer(None, timer);
                    let _ = PostMessageW(Some(dialog), message, key, LPARAM(0));
                }
            }
        }

        struct App;

        impl Program for App {
            type Model = usize;
            type Msg = bool;

            fn init(&self) -> (usize, Cmd<bool>) {
                (0, confirm_case(0))
            }

            fn view(&self, _: &usize) -> Widget<bool> {
                Widget::None
            }

            fn update(&self, accepted: bool, case: &mut usize) -> Cmd<bool> {
                assert_eq!(accepted, CASES[*case].2, "dialog case {case}");
                *case += 1;
                if *case == CASES.len() {
                    Cmd::quit(0)
                } else {
                    confirm_case(*case)
                }
            }
        }

        fn confirm_case(case: usize) -> Cmd<bool> {
            CASE.with(|current| current.set(case));
            assert_ne!(unsafe { SetTimer(None, 0, 10, Some(dismiss)) }, 0);
            Cmd::confirm(
                "elm-win32 confirmation regression",
                "Discard changes?",
                |ok| ok,
            )
        }

        assert_eq!(
            App.run(WindowConfig::new("Confirmation host", 320.0, 160.0)),
            0
        );
    }

    #[test]
    fn test_ui_font_height_rounds_to_device_pixels() {
        assert_eq!(font_px(96), 14);
        assert_eq!(font_px(120), 18);
        assert_eq!(font_px(144), 21);
        assert_eq!(font_px(192), 28);
    }

    #[test]
    fn test_window_size_scales_from_logical_units() {
        assert_eq!(physical_size(920.0, 96), 920);
        assert_eq!(physical_size(920.0, 120), 1150);
        assert_eq!(physical_size(920.0, 144), 1380);
        assert_eq!(physical_size(680.0, 144), 1020);
        assert_eq!(physical_size(680.0, 192), 1360);
    }
}
