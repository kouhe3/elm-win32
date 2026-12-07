# Repository Guidelines

## Project Overview

`elm-win32` is a toy-scale declarative, retained-mode Win32 GUI framework in Rust: a pure
`Model`/`Msg`/`update`/`view` loop (The Elm Architecture) drives a `Widget` tree that the runtime
reconciles onto **real native HWNDs**. Layout is flexbox via [taffy]; all sizes are **96-dpi logical
pixels** scaled by the window's actual DPI.

What exists: 26 leaf control builders (`crates/elm-win32/src/widgets/`), a `ScrollView` container, a
declarative menu bar, keyboard focus/Tab navigation, tooltips, and keyed reconciliation. It is
Windows-only, explicitly not production-grade (native control creation panics on failure), and its UI
layer has no automated tests.

## Architecture & Data Flow

Public surface = `pub use` in `crates/elm-win32/src/lib.rs:63-74`. Every module is private; keep new
internals private and export only concrete types.

| Layer | File | Role |
|---|---|---|
| TEA loop | `program.rs` | `Program` trait, `launch`, message loop, `Cmd`/`Effect`, DPI/font helpers |
| Declarative tree | `widget.rs` | `Widget<Msg>` enum (`:45`), builder structs, `KeyExt`, accessors |
| Style | `style.rs` | `Style`, layout types, typed creation-style enums (`ButtonStyle`, `EditStyle`, …) |
| Diff | `reconciler.rs` | `NodeTree::reconcile_with` (`:97`), `NodeInfo`, `NativeOps`/`Win32Ops` |
| Runtime | `runtime.rs` | `Runtime<Msg>`, `RuntimeHandle` FFI vtable, action map, scroll state, HWND placement |
| Win32 leaf code | `widgets/*.rs` | `create_*_hwnd` / `update_*_hwnd` / `get_*`, dispatch in `widgets/mod.rs` |
| Messages | `wndproc.rs` | one `wndproc`; resolves `RuntimeHandle` from `GWLP_USERDATA` |
| Layout | `layout.rs` | taffy build/compute, `measure_text` (GDI), `default_widget_size` (`:500`) |

Flow of a change: `wndproc` → `RuntimeHandle` thunk → `Runtime<Msg>::handle_*` → `Program::update`
returns `Cmd<Msg>` (queued msgs + immediate effects) → render only when something changed.
`Cmd::perform` runs its closure on a worker thread, which pushes the result into the runtime's
`mpsc` channel and posts `WM_APP_PERFORM` (`runtime.rs`) to wake the loop; `launch` drains the
channel with `Runtime::drain_perform_msgs` before each `update` pass.

`Runtime::render` order is load-bearing (`runtime.rs`): `rebuild_menu` → `reconcile` →
`apply_layout` → `build_action_map` → `sync_tooltips` → `prev_tree = clone`.

Reconciliation facts you must preserve:
- `NodeTree` is a flat **preorder**; containers and `Widget::None` get virtual nodes (`owns_hwnd: false`) so indices stay aligned with widget order.
- A node is reused only when `key_value()`, `variant_eq()` and `creation_style_eq()` all match; otherwise the native control is destroyed and recreated.
- Keyed children match by key within their parent; unkeyed children still match by absolute index.
- Duplicate keys under one parent panic *before* any native mutation.
- `ScrollView` is special-cased in reconciliation because its viewport HWND re-parents the children.

Layout flow: `LayoutEngine::compute` emits a preorder `Vec<Rect>` parallel to `NodeTree` in logical
units; `apply_bounds_recursive`/`place` scale **edges** by the DPI factor and `SetWindowPos` the HWNDs.
`WM_SIZE` and `WM_DPICHANGED` re-run layout on the retained tree.

## Key Directories

```
crates/elm-win32/src/        library: program, widget, style, layout, reconciler, runtime, wndproc, menu
crates/elm-win32/src/widgets/ one file per native control + mod.rs dispatch tables
examples/src/main.rs         `gallery` bin: full control catalog, the manual visual test
examples/src/bin/*.rs        scroll_view, new_controls, keyed_list, perform smoke scenarios
examples/build.rs            embeds PerMonitorV2 + Common-Controls v6 manifest into gallery binaries
docs/spec-key.md             reference doc for key identity/reconciliation semantics
.github/workflows/ci.yml     the only automation; Windows runner, four gates
```

## Development Commands

Run from the repo root. CI (`.github/workflows/ci.yml`) runs exactly these four on `windows-latest`
with `dtolnay/rust-toolchain@stable`:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS=-D warnings cargo doc --no-deps --workspace
```

Narrower loop and manual visual verification:

```bash
cargo test -p elm-win32                  # library tests + doctests only
cargo run --bin gallery                  # full catalog (920x680 window)
cargo run -p gallery --bin scroll_view
cargo run -p gallery --bin new_controls
cargo run -p gallery --bin keyed_list
cargo run -p gallery --bin perform
cargo doc -p elm-win32 --no-deps --open
```

Everything requires Windows. The `gallery` package also needs a resource compiler (`rc.exe` from the
Windows SDK, `llvm-rc`, or `windres`) because `examples/build.rs` calls `winresource`; the library
crate alone has no build script.

## Code Conventions & Common Patterns

**Formatting/typing.** rustfmt defaults, no overrides. Clippy warnings are errors. Edition 2024,
`rust-version = "1.85"`. `unsafe` Win32 FFI is expected; there is no `forbid(unsafe_code)`. Comments
and rustdoc are English; README and `docs/` are Chinese.

**Builders.** Every control is `pub struct Foo<Msg>` with a chainable `new(..)` and by-value setters
returning `Self`. Payload setters are named after the field (`text`, `items`, `selected`, `value`);
events are `on_<event>` (`on_click`, `on_change`, `on_select`, `on_toggle`, `on_link_click`);
creation styles are `*_style(TypedEnum)` resolved to raw Win32 bits. `impl From<Foo<Msg>> for
Widget<Msg>` copies `style.bounds/layout/enabled/visible/tooltip` into the variant.

**Callbacks are `fn` pointers** (`fn(..) -> Msg`), deliberately not closures — no captures. When a
capture is unavoidable use `ToggleHandler<Msg>` = `Rc<dyn Fn(i32) -> Msg>` (`widget.rs:13`).

**Key identity.** `.key(impl Into<String>)` wraps the child in `Widget::Keyed`; the outer key is
canonical (`key_value()` and `into_without_key()` both see it). Keys are scoped to one parent's
children, duplicate keys are a documented panic, and keyed callbacks must carry a stable business ID,
never a list index.

**Errors.** Panic at the native boundary with a context message — this is intentional, not an
oversight: `widgets/mod.rs:97` panics as `"failed to create native control: {error}"`, as do
`RegisterClassW`/`CreateWindowExW`/`CreateMenu`. Runtime state calls are best-effort `let _ = …`.
No public API returns `Result`. Internal invariant failures assert with a "diverged" message rather
than silently continuing.

**Native insertion index.** `HDM_INSERTITEM`, `TCM_INSERTITEM`, `CBEM_INSERTITEM` take the *running
enumerate index* in `wParam`; inserting at `0` reverses the list. Both create and update paths must
pass it.

**State after rebuilds.** When an items list or selection changes, re-apply the controlled selection
(ComboBox/ComboBoxEx/ListView/TreeView/TabControl) and date (`DTM_SETSYSTEMTIME`); otherwise the
declarative value and the control drift apart.

**DPI.** Keep logical units in the layout engine (no DPI parameter there), measure text with GDI at
the target DPI instead of scaling metrics arithmetically, and scale placements by edges so adjacent
controls share boundaries.

### Adding a control: touch points

1. Builder struct + `From<Foo<Msg>> for Widget<Msg>` — model on `Button` (`widget.rs:1047`) or `DateTime`.
2. `Widget::Foo { .. }` variant in the enum (`widget.rs:45`), carrying `bounds`, `layout`, `enabled`, `visible`, `tooltip` and any `*_style: u32`.
3. Accessor arms: `creation_style_eq` (`widget.rs:506`), `bounds`, `layout_style`, `is_enabled`, `is_visible`, `tooltip` (all in the block after it).
4. Register in `impl_key_ext!` (`widget.rs:421`) and `leaf_builder!` (`widget.rs:2541`) so `.key()` and style setters exist on the builder.
5. New `widgets/foo.rs` with `create_foo_hwnd` (via `create_child`, `widgets/mod.rs:43`) and `update_foo_hwnd`; add to the `mod` list.
6. Dispatch arms: `create_hwnd_inner` (`widgets/mod.rs:102`) and `update_controls!` (`widgets/mod.rs:286`).
7. If it emits messages: a `WidgetAction` variant, registration in `build_action_map_recursive`, decoding in `handle_command`/`handle_notify` (all in `runtime.rs`), and a `get_*` reader in the native module.
8. Intrinsic default size in `default_widget_size` (`layout.rs:500`), then re-export from `lib.rs`.

## Important Files

| File | Why it matters |
|---|---|
| `crates/elm-win32/src/lib.rs` | The entire public API; module doc doubles as the usage example |
| `crates/elm-win32/src/program.rs` | Entry point `Program::run`, loop semantics, `Cmd`/`Effect` |
| `crates/elm-win32/src/widget.rs` | Widget enum, builders, key/style equality; huge, edit carefully |
| `crates/elm-win32/src/reconciler.rs` | Identity/diff logic and its 10 regression tests — highest-risk code |
| `crates/elm-win32/src/runtime.rs` | HWND lifecycle, action routing, tooltips, scroll state |
| `crates/elm-win32/src/widgets/mod.rs` | Single create/update dispatch point for all controls |
| `examples/src/main.rs` | Living documentation of every widget and layout feature |
| `docs/spec-key.md` | Authoritative key semantics; update it if identity behavior changes |
| `.github/workflows/ci.yml` | Source of truth for the required gates |

## Runtime/Tooling Preferences

- Cargo only: no `xtask`, Makefile, justfile, or `scripts/` directory. Do not add a second workflow.
- Toolchain: stable Rust, edition 2024, declared MSRV `1.85`; no `rust-toolchain` file.
- Dependencies are deliberately minimal: `windows = "0.101"` (UI/Messaging, GDI, Controls, HiDpi, Input, LibraryLoader, Foundation) and `taffy = "0.15.1"`. Do not add crates for problems standard library or these two cover.
- `Cargo.lock` is **gitignored** (as is `/tasks` and `/target`); never force-add it, and never `git add -A`.
- No non-Windows fallback exists; `windows` is `#![cfg(windows)]`, so non-Windows builds fail by construction.
- Downstream binaries that want consistent per-monitor-v2 behavior need their own manifest; the crate's `SetProcessDpiAwarenessContext` call is best-effort and the gallery supplies the manifest via `winresource`.
- Known limitations to design around, not to "fix silently": single window only, vertical-only `ScrollView`, `Image` decodes BMP only, native control failures panic, no automated UI tests.

## Testing & QA

- Unit tests live in inline `#[cfg(test)] mod tests`; doctests live in public API docs. The `open_file` example also tests viewer state transitions.
  - `layout.rs` — flex math, spacing/padding/nesting, fixed sizes not double-scaled at high DPI.
  - `program.rs` — `Cmd`/`Program` behavior, worker wake-up through a real message-only HWND, and DPI helpers (`font_px`, `physical_size`).
  - `reconciler.rs` — fake `NativeOps` backend: reuse, reorder, insert/delete, recycled HWND values, type/style remounts, duplicate-key panic.
  - `widget.rs` — builders, key transparency, style equality, enabled/visible defaults.
  - `menu.rs` — preorder menu IDs (uses real USER32 menus, destroyed after the test).
  - `widgets/listbox.rs` — native ListBox selection after item replacement, selection-only updates, and clearing.
- Tests are headless but Windows-only: layout tests reach `measure_text` (a memory DC), not a visible window.
- Style to copy: build a `Widget<Msg>` tree, call the engine/`NodeTree` directly, assert on observable outputs (`Rect`s, handle lists, `ops.destroyed`), and comment the arithmetic when asserting geometry.
- In a dedicated interactive Windows session, run `cargo test -p elm-win32 --lib keyed_reorder_preserves_native_edit_focus_and_caret -- --ignored` to verify focus and caret retention on keyed reorder. The test sets native focus and is excluded from default runs.
- In a dedicated interactive Windows session, run `cargo test -p elm-win32 --lib ctrl_s_reaches_update_with_edit_focused -- --ignored` to verify shortcut delivery with `SendInput`. The test requires the test window to be foreground and is excluded from default runs.
- In a dedicated interactive Windows session, run `cargo test -p elm-win32 --lib native_file_picker_selects_unicode_path_and_cancels -- --ignored` to verify native file selection and cancellation.
- **Rendering, Tab navigation, DPI-change relayout, and native state sync outside the cases above still need manual verification.** Run the relevant gallery binaries and observe their behavior.
- For a change here, the minimal gate is the four CI commands above; a widget/UI change additionally needs a gallery smoke run.