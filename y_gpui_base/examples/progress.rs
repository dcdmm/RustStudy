use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, relative, rgb,
    size,
};
use std::time::Duration;

struct Progress {
    percent: u8,
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(380.), px(240.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };

        cx.open_window(options, |window, cx| {
            window.set_window_title("GPUI 异步进度");
            cx.new(Progress::new)
        })
        .detach_and_log_err(cx);
    });
}

impl Progress {
    fn new(cx: &mut Context<Self>) -> Self {
        // 只在创建视图时启动一次,写在render里会导致每次刷新都启动新任务
        cx.spawn(async |this, cx| {
            for step in 1..=10 {
                // 等待期间窗口仍然可以响应操作
                cx.background_executor()
                    .timer(Duration::from_millis(300))
                    .await;

                // await后通过update修改视图,窗口已关闭时结束任务
                let result = this.update(cx, |progress, cx| {
                    progress.percent = step * 10;
                    cx.notify();
                });
                if result.is_err() {
                    break;
                }
            }
        })
        .detach(); // 让任务在new返回后继续执行

        Self { percent: 0 }
    }
}

impl Render for Progress {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // relative接收0到1之间的比例,例如0.5表示父元素宽度的一半
        let fill = div()
            .h_full()
            .w(relative(self.percent as f32 / 100.0))
            .rounded_full()
            .bg(rgb(0x245acb));

        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .bg(rgb(0xf4f7fb))
            .text_color(rgb(0x192c49))
            .text_xl()
            .child(format!("任务进度 {}%", self.percent))
            .child(
                div()
                    .w(px(240.))
                    .h_3()
                    .rounded_full()
                    .bg(rgb(0xdbe4f5))
                    .child(fill),
            )
    }
}
