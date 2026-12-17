// 用on_click监听点击,在终端输出一行文字
// 试一试: 连续点击3次,观察终端里输出了几行文字

use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};

struct Lesson;

impl Render for Lesson {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let title = div().text_xl().text_color(rgb(0x192c49)).child("学习清单");

        let item = div()
            .id("task") // 给这个可以交互的元素一个固定的标识
            .px_6()
            .py_2()
            .rounded_lg()
            .bg(rgb(0x245acb))
            .text_color(gpui::white())
            .cursor_pointer() // 鼠标移入时显示手形光标
            .hover(|style| style.bg(rgb(0x1947a5))) // 鼠标悬停时加深背景色
            .child("创建窗口")
            .on_click(|_event, _window, _cx| {
                // 注册回调时不会执行这里的代码,每次点击时才执行
                println!("点击了创建窗口");
            });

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
