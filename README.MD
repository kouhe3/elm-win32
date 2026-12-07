# elm-win32

[![CI](https://github.com/kouhe3/elm-win32/actions/workflows/ci.yml/badge.svg)](https://github.com/kouhe3/elm-win32/actions/workflows/ci.yml)

玩具项目：基于 The Elm Architecture (TEA) 的声明式 Win32 原生 GUI 框架。

![Widget Gallery](examples/screenshot.png)

## 特性

- 🦀 **The Elm Architecture (TEA)**：纯函数式状态管理（Model / Msg / Update / View）。
- 📐 **Taffy 布局引擎**：内置 `taffy` 现代 Flexbox 布局（支持 `Row`、`Column`、`spacing`、`padding`、`flex_grow`、`align_items` 等），告别手动绝对坐标计算。
- 📏 **固有尺寸测量 (Intrinsic Sizing)**：基于 GDI 字体文本测量，按钮、标签、复选框等未指定宽高时自动适配内容大小。
- 🪟 **Win32 原生控件（26 种）**：Button, Label, TextEdit, RichEdit, CheckBox, RadioButton, ListBox, ComboBox, ComboBoxEx, ListView, TreeView, DateTime, MonthCalendar, Header, TabControl, Toolbar, Trackbar, ProgressBar, StatusBar, ScrollBar, UpDown, HotKey, IpAddress, SysLink, GroupBox, Image。
- 💬 **工具提示**：任意控件 `.tooltip("…")`，由运行时共享的 `tooltips_class32` 窗口显示。
- 📜 **可滚动容器**：`ScrollView` 以原生子窗口做视口，超出部分自动裁剪，滚轮与滚动条由运行时驱动。
- 🎨 **自绘画布**：`Canvas` 用原生子窗口绘制图表等内容，绘制回调使用控件内的逻辑像素坐标。
- ⌨️ **键盘焦点**：可聚焦控件带 `WS_TABSTOP`，窗口使用 `IsDialogMessage`，Tab / 方向键在控件间导航，启动时焦点落在第一个可见且启用控件上。
- 🚦 **enabled / visible**：`.enabled(false)` 禁用控件；`.visible(false)` 隐藏控件并保留布局槽位（需要不占位时返回 `Widget::None`）。
- 🔧 **样式变化自动重建**：创建期原生样式（`BS_*`/`CBS_*`/`ES_*`/`DTS_*`/`TCS_*` 等）变化时，自动销毁并重建对应控件。
- 🎛 **受控选中与日期**：ListBox / ComboBox / ComboBoxEx / ListView / TreeView / TabControl 支持声明式选中，DateTime 支持声明式日期值；列表内容变化时选中不再丢失。
- 🧭 **菜单栏**：`Program::menu` 返回声明式 `Menu`，支持子菜单、分隔符和 `&` 助记符。
- **应用内快捷键**：实现 `Program::shortcuts`，例如返回 `vec![(KeyCombination::new(b'S', 2), Msg::Save)]` 绑定 Ctrl+S。修饰键须精确匹配，长按不重复触发；快捷键优先于聚焦控件处理。
- 🧵 **后台任务**：`Cmd::perform` 在工作线程执行闭包，返回的消息经消息循环回到 `update`，不阻塞界面（要求 `Msg: Send`）。
- ⚡ **响应式自适应**：窗口缩放（`WM_SIZE`）与系统 DPI 变更（`WM_DPICHANGED`）自动重新解算布局。

## 最小示例

```rust
use elm_win32::{Button, Cmd, Column, Label, Program, Widget, WindowConfig};

#[derive(Clone)]
enum Msg {
    Increment,
}

struct Counter;

impl Program for Counter {
    type Model = i32;
    type Msg = Msg;

    fn init(&self) -> (Self::Model, Cmd<Self::Msg>) {
        (0, Cmd::none())
    }

    fn update(&self, msg: Self::Msg, model: &mut Self::Model) -> Cmd<Self::Msg> {
        match msg {
            Msg::Increment => *model += 1,
        }
        Cmd::none()
    }

    fn view(&self, model: &Self::Model) -> Widget<Self::Msg> {
        Column::new()
            .padding_all(16)
            .spacing(8)
            .push(Label::new(&format!("Count: {model}")))
            .push(Button::new("+1").on_click(Msg::Increment))
            .into()
    }
}

fn main() {
    let code = Counter.run(WindowConfig::new("Counter", 320.0, 200.0));
    std::process::exit(code);
}
```

所有尺寸都是 96-dpi 逻辑像素，运行时按窗口实际 DPI 缩放。

## 动态列表与 key

动态、有状态的子列表应使用稳定业务 ID 设置 key：

```rust
Column::new()
    .push(
        TextEdit::new(&item.text)
            .on_change(Msg::Edit(item.id))
            .key(item.id.to_string()),
    )
```

`.key(...)` 只在同一 `Column`/`Row` 的兄弟节点中匹配。插入、删除或重排时，相同 key 会复用原生控件；key 改变或 Widget 类型改变会重新创建控件。同一父节点重复 key 会 panic。未设置 key 的节点继续按位置匹配，因此回调消息应携带稳定业务 ID，不应依赖列表 index。

运行 keyed 动态列表示例：

```bash
cargo run -p gallery --bin keyed_list
```

运行新增控件（MonthCalendar / HotKey / IpAddress / SysLink / CommandLink / tooltip）示例：

```bash
cargo run -p gallery --bin new_controls
```

## 运行示例

```bash
cargo run --bin gallery
```

运行其余控件总览（RichEdit / ListView / TreeView / ProgressBar / StatusBar / ScrollBar / UpDown / Image）：

```bash
cargo run -p gallery --bin controls
```

运行滚动容器示例：

```bash
cargo run -p gallery --bin scroll_view
```

运行自绘折线图示例；点击 **Rotate data** 更新数据，调整窗口大小可以看到图表随布局重绘：

```bash
cargo run -p gallery --bin canvas
```

`Canvas::new(move |paint| { … })` 从 `view` 捕获绘图数据。`paint.size()` 返回逻辑尺寸，`fill_rect` 绘制实色矩形，`stroke_line` 按逻辑线宽绘制线段，`draw_text` 用界面字体绘制透明背景的单行 Unicode 文本。每次绘制前会清理需要重绘的区域；画布本身不接收键盘焦点、不发出输入事件。

运行后台任务示例（`init` 起工作线程，标签在消息到达后更新）：

```bash
cargo run -p gallery --bin perform
```

## 文档

`Cmd::open_file(title, &[("文本文件", "*.txt;*.log")], Msg::Picked)` 打开单选文件对话框。结果为 `Ok(Some(path))`（选中）、`Ok(None)`（取消）或 `Err(code)`（Win32 对话框错误）。`Cmd::save_file` 使用相同签名，选择保存路径并在覆盖前确认，不负责写文件。

运行 `cargo run -p gallery --bin open_file` 体验 UTF-8 文本编辑器：Ctrl+O 打开、Ctrl+S 保存、Ctrl+Shift+S 另存为。读写在后台进行；取消或失败时保留编辑内容，打开其他文件或关闭窗口前会确认是否放弃未保存的修改。编辑器保存时统一换行：源文件含 CRLF 时使用 CRLF，否则使用 LF。

`Cmd::confirm(title, text, Msg::Confirmed)` 打开当前窗口的原生确认框。确定返回 `true`，取消、Esc 和关闭按钮返回 `false`。运行 `cargo run -p gallery --bin confirm` 体验关闭前确认。

```bash
cargo doc -p elm-win32 --no-deps --open
```

## 已知限制

- **原生交互测试覆盖有限**：已有列表选中状态、焦点与键盘快捷键、原生文件选择及确认框的回归测试。需要桌面交互的用例默认跳过；实际渲染和 DPI 切换仍需手工验证。
- **单主窗口**：一个 `Program::run` 创建一个主窗口；支持原生打开、另存为和确认对话框，不支持应用管理多个主窗口或自定义对话框。
- **无分割条/WebView**：`ScrollView` 只支持垂直滚动；分割条与 WebView2 需要外部能力。
- **图片仅支持 BMP**：`Image` 使用 `LoadImage`/`LR_SHARED`，不负责 PNG/JPEG 解码。
- **原生控件错误直接 panic**：HWND 创建失败时 `expect`，适合玩具项目，不适合需要降级路径的产品。

## 许可证

[UNLICENSE](UNLICENSE)。
