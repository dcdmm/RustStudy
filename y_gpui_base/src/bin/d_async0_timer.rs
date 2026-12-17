// 用cx.spawn启动异步任务,等待2秒后自动修改一次状态
// 试一试: 修改from_secs的参数,观察文字在几秒后变化

use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};
use std::time::Duration;

struct Lesson {
    done: bool,
}

impl Lesson {
    fn new(cx: &mut Context<Self>) -> Self {
        // 1. 创建视图时启动异步任务,new不用等任务结束就可以返回
        cx.spawn(async |this, cx| {
            // 2. 等待定时器期间,界面线程仍可以处理窗口事件
            cx.background_executor().timer(Duration::from_secs(2)).await;

            // 3. 这里的this是WeakEntity<Lesson>,通过update重新取得&mut Lesson
            // 等待期间如果视图已被释放,update会返回Err,这里忽略即可
            let _ = this.update(cx, |lesson, cx| {
                lesson.done = true;
                cx.notify();
            });
        })
        .detach(); // 让任务在new返回后继续运行

        Self { done: false }
    }
}

impl Render for Lesson {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // render只根据当前状态显示文字,避免每次刷新都启动新的定时器
        let message = if self.done {
            "等待结束"
        } else {
            "等待中..."
        };

        div()
            .size_full()
            .flex()
            .justify_center()
            .items_center()
            .bg(rgb(0xf4f7fb))
            .text_color(rgb(0x192c49))
            .text_xl()
            .child(message)
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(380.), px(240.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };

        cx.open_window(options, |window, cx| {
            window.set_window_title("GPUI 定时器");
            // cx.new(Lesson::new)等价于cx.new(|cx| Lesson::new(cx))
            cx.new(Lesson::new)
        })
        .detach_and_log_err(cx);
    });
}
