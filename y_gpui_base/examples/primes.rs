use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};
use std::time::Instant;

const LIMIT: u64 = 1_000_000;

struct Primes {
    message: String,
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(460.), px(240.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };

        cx.open_window(options, |window, cx| {
            window.set_window_title("GPUI 后台计算");
            cx.new(Primes::new)
        })
        .detach_and_log_err(cx);
    });
}

impl Primes {
    fn new(cx: &mut Context<Self>) -> Self {
        // CPU密集的计算放到后台线程,避免窗口卡住
        let task = cx.background_spawn(async {
            let start = Instant::now();
            let count = heavy::count_primes_seq(LIMIT);
            let single_ms = start.elapsed().as_millis();

            let start = Instant::now();
            let parallel_count = heavy::count_primes_par(LIMIT);
            let parallel_ms = start.elapsed().as_millis();

            assert_eq!(count, parallel_count);
            format!("共 {count} 个质数, 单线程 {single_ms} ms, 多线程 {parallel_ms} ms")
        });

        // 在界面线程等待结果,再更新文字
        cx.spawn(async move |this, cx| {
            let message = task.await;
            let _ = this.update(cx, |view, cx| {
                view.message = message;
                cx.notify();
            });
        })
        .detach();

        Self {
            message: "计算中...".into(),
        }
    }
}

impl Render for Primes {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .bg(rgb(0xf4f7fb))
            .text_color(rgb(0x192c49))
            .child(format!("统计 2 到 {LIMIT} 之间的质数"))
            .child(self.message.clone())
    }
}
