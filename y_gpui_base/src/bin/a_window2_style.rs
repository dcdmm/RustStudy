// 用不同的div分别设置标题和任务的样式
// 试一试: 把px_6()改为px_2(),观察蓝色区域的宽度

use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};

struct Lesson;

impl Render for Lesson {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // 文字也可以放在单独的div里,这样能分别设置样式
        let title = div().text_xl().text_color(rgb(0x192c49)).child("学习清单");

        let item = div()
            .px_6() // 左右内边距
            .py_2() // 上下内边距
            .rounded_lg() // 圆角
            .bg(rgb(0x245acb)) // 背景色,按红绿蓝三个分量书写
            .text_color(gpui::white())
            .child("创建窗口");

        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_center()
            .items_center()
            .gap_4()
            .bg(rgb(0xf4f7fb))
            .child(title)
            .child(item)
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
            window.set_window_title("GPUI 学习清单");
            cx.new(|_| Lesson)
        })
        .detach_and_log_err(cx);
    });
}
