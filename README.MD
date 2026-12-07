# elm-win32

[![CI](https://github.com/kouhe3/elm-win32/actions/workflows/ci.yml/badge.svg)](https://github.com/kouhe3/elm-win32/actions/workflows/ci.yml)

玩具项目：基于 The Elm Architecture (TEA) 的声明式 Win32 原生 GUI 框架。

![Widget Gallery](examples/screenshot.png)

## 特性

- 🦀 **The Elm Architecture (TEA)**：纯函数式状态管理（Model / Msg / Update / View）。
- 📐 **Taffy 布局引擎**：内置 `taffy` 现代 Flexbox 布局（支持 `Row`、`Column`、`spacing`、`padding`、`flex_grow`、`align_items` 等），告别手动绝对坐标计算。
- 📏 **固有尺寸测量 (Intrinsic Sizing)**：基于 GDI 字体文本测量，按钮、标签、复选框等未指定宽高时自动适配内容大小。
- 🪟 **Win32 原生控件**：Button, TextEdit, CheckBox, RadioButton, ListBox, ComboBox, ComboBoxEx, DateTime, Header, TabControl, Toolbar, Trackbar, GroupBox。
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

## 运行示例

```bash
cargo run --bin gallery
```

## 文档

```bash
cargo doc -p elm-win32 --no-deps --open
```

## 已知限制

- **UI 层没有自动化测试**：单元测试覆盖布局计算、reconciliation（含 key 语义）和 TEA 消息流；原生 HWND 的创建、控件状态同步与真实渲染只能靠 `gallery` 示例手工验证。
- **单窗口**：一个 `Program::run` 创建一个主窗口，没有多窗口或对话框支持。
- **无菜单/状态栏/滚动容器/图片控件**：控件集是上表列出的 13 种。
- **原生控件错误直接 panic**：HWND 创建失败时 `expect`，适合玩具项目，不适合需要降级路径的产品。

## 许可证

[UNLICENSE](UNLICENSE)。
