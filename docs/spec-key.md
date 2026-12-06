# Spec: `elm-win32` 声明式组件 Key

## 状态

已实现并合入 main：`KeyExt::key`、keyed sibling reconciliation 与相应回归测试
（见 `crates/elm-win32/src/reconciler.rs`）。本文保留为 key 身份语义的参考文档；
下面 “Current Behavior” 一节记录的是引入 key 之前的旧行为。

## Objective

为 `elm-win32` 的保留式声明式 UI 增加稳定的声明式组件身份，使动态子列表在插入、删除、重排时能够按业务身份复用原生控件，而不是仅按位置复用 HWND。

目标用户是使用 `Program::view` 构建动态 Win32 UI 的 Rust 开发者。成功标准：开发者可以为列表项提供稳定 key；列表顺序变化后，原生控件、焦点、编辑内容、选中状态等可保留状态跟随对应 key 的逻辑项。

## Current Behavior（引入 key 之前，历史记录）

当前实现位于 `crates/elm-win32/src/widget.rs` 和 `crates/elm-win32/src/reconciler.rs`：

- `Widget<Msg>` 是声明式树；`Column`/`Row` 的 children 是 `Vec<Widget<Msg>>`。
- reconciler 以 preorder 扁平顺序保存 `NodeInfo { hwnd }`。
- 旧新节点只有在相同位置且 `variant_eq`（仅比较 enum discriminant）时复用 HWND。
- 子节点严格按 index 匹配。
- 同类型节点复用 HWND 后，由控件专属 `update_*_hwnd` 更新属性。
- 当前没有声明式 key；`runtime::HwndKey` 仅是 HWND HashMap 查找键，不属于组件身份。

## Proposed Public API

为 Widget 提供稳定身份 API：

```rust
let row = TextEdit::new(&item.text)
    .on_change(Msg::Edit(item.id))
    .key(item.id.to_string());
```

约定：

- 方法名：`key`。
- 参数：`impl Into<String>`，内部保存 `String`。
- key 只在同一父节点的兄弟节点中要求唯一；重复 key 始终 panic。
- 未提供 key 的节点保持现有位置匹配行为。
- key 是逻辑身份，不是 Win32 控件 ID，也不是事件 HashMap key。
- key 不参与业务消息内容；业务消息仍应携带稳定业务 ID，而非列表 index。

### API 覆盖范围

首版应支持所有可进入 `Widget` 树的节点，包括：

- `Column`/`Row` 容器；
- 所有叶子 Widget；
- `Widget::None` 允许设置 key，并参与兄弟身份校验，但始终不创建 HWND。

推荐用统一的 `Widget`/builder 接口暴露 key，避免要求用户手动构造 enum。不得新增第二套与现有 builder 不一致的 key API。

## Identity and Reconciliation Semantics

### Match precedence

同一父节点下，新旧 children 的匹配规则：

1. 新旧节点都有 key：key 相等且 Widget 类型可原地更新时，匹配并复用旧 native node；
2. 新旧节点无 key：保持当前 index 匹配语义；
3. 一侧有 key、另一侧无 key：不进行跨身份匹配；新节点按新增处理，旧节点按删除处理；
4. key 相同但 Widget 类型不兼容：不原地更新，销毁旧节点并创建新节点；
5. 同一父节点出现重复 key：在任何构建模式下都立即 panic，且校验必须发生在原生树变更之前。

### Reordering

当同一父节点的 keyed children 发生重排：

```text
旧：[A(key=a), B(key=b), C(key=c)]
新：[C(key=c), A(key=a), B(key=b)]
```

预期：复用 A/B/C 原有 native nodes，并将它们的逻辑/视觉顺序调整为 C/A/B。焦点、光标、选中状态等 native state 跟随 key，而不是跟随旧位置。

### Insert and remove

```text
旧：[A(key=a), B(key=b)]
新：[X(key=x), A(key=a)]
```

预期：创建 X 的新 native node；复用并移动 A；销毁 B。

删除 keyed node 时必须销毁其 native subtree，并清除对应的动作、颜色和其他 runtime 映射，不能留下 stale HWND 关联。

### Type changes

相同 key 但 Widget 类型变化时，key 不能强制跨类型复用：

```text
Label(key="item") → TextEdit(key="item")
```

预期是销毁旧 HWND、创建新 HWND；这是类型替换，不是原地属性更新。

## Unkeyed Compatibility

未使用 key 的现有代码必须继续编译并保持当前位置匹配行为。首版不把未 keyed 列表自动转换成 keyed 列表，也不根据文本、回调或 HWND 猜测身份。

这是兼容性边界：

- 现有静态布局行为不应改变；
- 现有 unkeyed 动态列表仍可能有位置状态错配；
- 文档和示例应明确动态、有状态列表使用 key。

## Implementation Shape

实现方案需要在编码前确认，但必须满足以下结构约束：

1. Widget 身份与 native HWND 身份分离；不能复用 `runtime::HwndKey` 作为声明式 key。
2. Reconciler 必须能够获得同一父节点下旧 children 的完整边界，不能仅依赖全局扁平 `old_idx` 而误匹配不同子树。
3. keyed 匹配需要保留旧节点的 native node 和逻辑 child 顺序，并支持移动，而不是通过销毁/重建模拟重排。
4. 更新动作映射必须在 reconcile 完成后继续基于当前新树构建。
5. 首版不引入虚拟列表、异步 diff、动画过渡、跨父节点移动或自动 key 推导。

推荐先将保留节点从“仅 HWND 的扁平记录”提升为能够表达父子边界、key、Widget 类型和 HWND 的内部结构，再实现 keyed sibling reconciliation；不要通过全局 index 的临时偏移修补来模拟 key。

## Testing Strategy

测试必须覆盖可观察行为，而不只检查源码字段：

### Widget/API tests

- builder 可以设置 key，并在转换后的 Widget 中取回 key；
- 未设置 key 的 Widget 行为保持兼容；
- key 不影响 Widget 类型判断；
- 重复 key 的行为符合最终选定的契约。

### Reconciler tests

使用可观察的 fake backend/窗口句柄或现有测试替身验证：

- 相同 key、相同类型：复用同一 native handle；
- 相同 key、不同类型：销毁并创建；
- keyed 插入：只创建新增项，旧项 handle 保持；
- keyed 删除：只销毁删除项；
- keyed reorder：旧 handles 按 key 重新排列，非 keyed 位置不被错误匹配；
- 嵌套 Column/Row：key 只在同一父节点作用，不跨父节点匹配；
- 未 keyed children：仍按 index 匹配；
- 删除后 runtime action/color 映射没有 stale entry。

### Example/manual smoke

扩展示例或添加最小动态列表场景：

- 首行插入；
- 中间项删除；
- 反转列表；
- 至少一个带 TextEdit 的 keyed 行，确认焦点/原生句柄跟随 key。

建议命令：

```bash
cargo test -p elm-win32
cargo run --bin gallery
```

在 Windows 原生 UI 场景下，必须额外进行实际交互 smoke test；单元测试不能证明焦点和 Win32 native state 的行为。

## Boundaries

### Always

- 保持未 keyed API 的兼容行为；
- 使用稳定业务 ID 作为动态列表 key；
- key 只在兄弟节点范围内比较；
- 同 key 不跨 Widget 类型强制复用；
- 为插入、删除、重排和嵌套树增加行为测试。

### Confirmed Decisions

- 公开方法使用 `.key(...)`；
- key 输入类型使用 `impl Into<String>`，内部保存 `String`；
- 同一父节点的重复 key 始终 panic；
- key 变化代表身份变化，旧节点卸载并挂载新节点；
- 首版只支持同一 `Column`/`Row` 内的兄弟节点重排，不支持跨父节点移动。

### Never

- 不把 `HwndKey` 当作声明式 key；
- 不通过 HWND 地址或文本内容自动推导业务身份；
- 不静默把 unkeyed children 当作 keyed children；
- 不为实现 key 顺手引入虚拟列表、动画或无关控件重构；
- 不以“全部销毁再重建”冒充 keyed reorder。

## Success Criteria

1. 现有未使用 key 的 examples 和 API 编译不回归。
2. 动态列表可通过稳定 key 声明身份。
3. keyed 插入、删除、重排时，未变化项的 native handle 不被无故销毁。
4. keyed reorder 后，native child 顺序与新 Widget 顺序一致。
5. 同 key 类型变化会安全重建，不发生错误类型复用。
6. key 不跨父节点匹配。
7. 重复 key 行为有测试、有文档、无未定义的 silent ambiguity。
8. 实际 Windows smoke test 验证至少一个有状态 keyed 控件列表。

## Open Questions

无。新增范围或语义变化必须先更新本规格并重新评审。

## Non-Goals

- 不实现 React 风格完整 Component/props/memo/hooks 系统；
- 不重写整个布局引擎；
- 不改变 TEA 的 Model/Msg/Update/View 架构；
- 不解决所有控件 updater 的属性 diff 缺口；
- 不提供跨渲染自动持久化的业务状态存储。
