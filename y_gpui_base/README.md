# 用一个计数器认识 GPUI

在仓库根目录运行下面两条命令。打开 [src/main.rs](src/main.rs)，点击窗口里的“点我 +1”，同时看终端输出。

```sh
cd y_gpui_base
cargo run
```

先记住一件事。**把会变化的数据放进 Rust 结构体，`render` 根据这些数据描述界面。** 按钮只负责修改数据并通知 GPUI 刷新。

## 点一次按钮，发生了什么？

下面是第一次点击前后的终端输出，省略了重复的 `render` 行。

```text
创建 Counter
render 读取 count = 0
点击后 count = 1
render 读取 count = 1
```

试着把鼠标移入、移出按钮，但先别点。悬停样式变化也可能让 `render` 再次执行。只要没点击，`count` 就不变。

### 窗口里为什么能看到数字？

[Cargo.toml](Cargo.toml) 里有两个界面相关的依赖。`gpui` 提供视图、元素和事件等类型，`gpui_platform` 负责对接操作系统。

在 `main` 里，`gpui_platform::application().run(...)` 启动应用。参数 `app` 的类型是 `&mut App`，用它可以打开窗口、创建视图。

打开窗口时，`window.set_window_title(...)` 设置标题栏。窗口里面显示什么，由回调返回的根视图决定。

- `Counter` 是我们写的 Rust 结构体，`count` 就存在这里。
- `app.new(...)` 创建一个由 GPUI 管理的 `Counter`，返回 `Entity<Counter>`。窗口通过这个句柄找到同一个计数器。
- `Counter` 实现了 `Render`，所以 GPUI 可以调用它的 `render` 方法来显示内容。

**为什么数字不会归零？** 初始值 `count: 0` 写在创建视图的地方。刷新时，GPUI 在已有的计数器上调用 `render`，重新生成显示文字。

### 界面是怎么拼出来的？

先跳过颜色和间距，只看 `render` 返回的结构。

```text
外层 div()                 把两个子元素竖直居中排列
├── .child(label)          显示“已点击 0 次”
└── .child(button)         可以点击的 div()
    └── .child("点我 +1")   按钮里的文字
```

`div()` 是 GPUI 提供的容器，`child()` 往里面添加内容。`impl IntoElement` 表示返回值可以转换成 GPUI 能显示的元素。外层的 `flex_col()` 决定上下排列，`gap_4()` 决定间距。

### 点击为什么能改变数字？

找到 `.on_click(increment)`。它把点击事件交给 `increment`，这个回调在上方用 `cx.listener(...)` 创建。

- `self` 是当前正在渲染的计数器。回调里的 `counter` 指向同一个计数器，所以按钮修改的值，下一次渲染就能读到。
- `cx` 是当前视图的上下文。这里的 `Context<Self>` 就是 `Context<Counter>`。它可以帮这个视图注册事件回调、通知 GPUI 状态有变化。
- `counter.count += 1` 修改数据。`cx.notify()` 请求刷新。GPUI 接下来调用 `render`，新的 `label` 就显示“已点击 1 次”。

## 自己改一行试试

在 `.child(label)` 后面加一行，保留原来的 `.child(button)`。

```rust
.child(format!("两倍是 {}", self.count * 2))
```

关掉窗口，重新执行 `cargo run`。点三次，检查两行文字是否分别显示 3 和 6。两行文字都来自同一个 `count`，所以点击回调完全不用改。

需要查 API 时，可以对照 GPUI 官方的[实体与数据流](https://gpui.rs/docs/concepts/entities/)、[上下文](https://gpui.rs/docs/concepts/contexts/)、[视图与元素](https://gpui.rs/docs/concepts/views-elements/)和[Action 与快捷键](https://gpui.rs/docs/concepts/actions/)。

<details>
<summary>按主题查看其他独立示例</summary>

下面的例子可以独立运行。命令都在 `y_gpui_base` 目录下执行。

| 想了解什么 | 源码 | 命令 |
| --- | --- | --- |
| 只打开窗口并显示文字 | [最小窗口](src/bin/a_window0_base.rs) | `cargo run --bin a_window0_base` |
| 怎样把元素排成一行或一列 | [Flex 布局](src/bin/a_window1_layout.rs) | `cargo run --bin a_window1_layout` |
| 怎样设置颜色、圆角和内边距 | [样式](src/bin/a_window2_style.rs) | `cargo run --bin a_window2_style` |
| 怎样只监听点击 | [点击事件](src/bin/b_event0_click.rs) | `cargo run --bin b_event0_click` |
| 怎样切换两种状态 | [状态更新](src/bin/b_event1_state.rs) | `cargo run --bin b_event1_state` |
| 怎样让空格键和点击共用逻辑 | [键盘焦点](src/bin/b_event2_keyboard.rs) | `cargo run --bin b_event2_keyboard` |
| 怎样用同一个字段控制标签颜色和正文 | [标签页](examples/tabs.rs) | `cargo run --example tabs` |
| 怎样给每一行绑定点击事件 | [列表](src/bin/c_list0_base.rs) | `cargo run --bin c_list0_base` |
| 怎样根据列表状态统计完成数 | [学习清单](examples/checklist.rs) | `cargo run --example checklist` |
| 怎样等待一段时间再刷新 | [定时器](src/bin/d_async0_timer.rs) | `cargo run --bin d_async0_timer` |
| 怎样连续更新进度 | [进度条](examples/progress.rs) | `cargo run --example progress` |
| 怎样在后台做耗时计算 | [质数统计](examples/primes.rs) | `cargo run --example primes` |
| 怎样把界面拆成多个视图 | [子视图](src/bin/e_entity0_child.rs) | `cargo run --bin e_entity0_child` |
| 怎样让子视图通知父视图 | [订阅事件](src/bin/e_entity1_subscribe.rs) | `cargo run --bin e_entity1_subscribe` |
| 怎样给操作绑定快捷键 | [Action](src/bin/f_action0_base.rs) | `cargo run --bin f_action0_base` |

</details>
