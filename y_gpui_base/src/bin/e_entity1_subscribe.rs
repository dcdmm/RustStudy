// 子视图用emit发出事件,父视图用subscribe接收,再更新标题里的进度
// 试一试: 点击任意一行,观察终端里父视图收到的事件和标题里的数字

use gpui::{
    App, Bounds, Context, Entity, EventEmitter, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, rgb, size,
};

// 事件类型: 子视图用它告诉父视图发生了什么
struct Toggled {
    done: bool,
}

struct Item {
    title: &'static str,
    done: bool,
}

// 声明Item会发出Toggled事件,不需要实现任何方法
impl EventEmitter<Toggled> for Item {}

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
            .on_click(cx.listener(|this, _, _, cx| {
                this.done = !this.done;
                // 子视图不需要知道谁在订阅,只负责发出事件
                cx.emit(Toggled { done: this.done });
                cx.notify();
            }))
    }
}

struct Lesson {
    items: Vec<Entity<Item>>,
    finished: usize,
}

impl Lesson {
    fn new(cx: &mut Context<Self>) -> Self {
        let items = ["创建窗口", "监听点击", "刷新界面"]
            .into_iter()
            .map(|title| {
                let item = cx.new(|_| Item { title, done: false });

                // 订阅item发出的Toggled事件,this是父视图&mut Lesson,emitter就是item
                cx.subscribe(&item, |this, emitter, event: &Toggled, cx| {
                    println!("收到事件: {} -> {}", emitter.read(cx).title, event.done);
                    if event.done {
                        this.finished += 1;
                    } else {
                        this.finished -= 1;
                    }
                    cx.notify(); // 父视图自己的状态变了,同样需要通知刷新
                })
                .detach(); // subscribe返回Subscription,丢弃会取消订阅,detach让它一直有效

                item
            })
            .collect();

        Self { items, finished: 0 }
    }
}

impl Render for Lesson {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let title = format!("学习进度  {} / {}", self.finished, self.items.len());

        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_center()
            .items_center()
            .gap_4()
            .bg(rgb(0xf4f7fb))
            .text_color(rgb(0x192c49))
            .child(div().text_xl().child(title))
            .child(div().flex().flex_col().gap_2().children(self.items.clone()))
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
            window.set_window_title("GPUI 订阅事件");
            cx.new(Lesson::new)
        })
        .detach_and_log_err(cx);
    });
}
