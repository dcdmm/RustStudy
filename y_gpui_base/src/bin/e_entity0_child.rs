// 把每一行拆成独立的子视图,父视图通过Entity句柄显示和修改它们
// 试一试: 先点击两行切换状态,再点击"全部重置",观察终端输出

use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb,
    size,
};

// 子视图: 每一行自己保存done,点击时只修改自己
struct Item {
    title: &'static str,
    done: bool,
}

impl Render for Item {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let status = if self.done { "已完成" } else { "待完成" };

        div()
            .id(self.title)
            .w(px(260.))
            .px_4()
            .py_2()
            .flex()
            .justify_between()
            .rounded_lg()
            .bg(gpui::white())
            .cursor_pointer()
            .hover(|style| style.bg(rgb(0xe1ebff)))
            .child(self.title)
            .child(status)
            // 这里的this是&mut Item,cx是Context<Item>
            .on_click(cx.listener(|this, _, _, cx| {
                this.done = !this.done;
                println!("{}: {}", this.title, this.done);
                cx.notify();
            }))
    }
}

// 父视图: 只保存子视图的句柄,不直接保存每一行的状态
struct Lesson {
    items: Vec<Entity<Item>>,
}

impl Lesson {
    fn new(cx: &mut Context<Self>) -> Self {
        // 和创建根视图一样,用cx.new创建子视图,得到Entity<Item>
        let items = ["创建窗口", "监听点击", "刷新界面"]
            .into_iter()
            .map(|title| cx.new(|_| Item { title, done: false }))
            .collect();
        Self { items }
    }
}

impl Render for Lesson {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let reset = div()
            .id("reset")
            .px_4()
            .py_2()
            .rounded_lg()
            .bg(rgb(0x245acb))
            .text_color(gpui::white())
            .cursor_pointer()
            .child("全部重置")
            .on_click(cx.listener(|this, _, _, cx| {
                for item in &this.items {
                    // update借出&mut Item,闭包里的cx变成了子视图的Context<Item>
                    item.update(cx, |item, cx| {
                        item.done = false;
                        cx.notify(); // 状态属于子视图,所以由子视图的cx通知刷新
                    });
                }
                println!("已全部重置");
            }));

        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_center()
            .items_center()
            .gap_4()
            .bg(rgb(0xf4f7fb))
            .text_color(rgb(0x192c49))
            .child(div().text_xl().child("学习清单"))
            // Entity<Item>可以直接作为子元素,显示时GPUI会调用Item的render
            .child(div().flex().flex_col().gap_2().children(self.items.clone()))
            .child(reset)
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(380.), px(300.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };

        cx.open_window(options, |window, cx| {
            window.set_window_title("GPUI 子视图");
            cx.new(Lesson::new)
        })
        .detach_and_log_err(cx);
    });
}
