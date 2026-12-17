// 循环创建子元素,每一行都有自己的点击回调
// 试一试: 在titles中增加一项,再点击最后一行查看终端输出

use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};

struct Lesson;

impl Render for Lesson {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let titles = ["创建窗口", "监听点击", "刷新界面"];
        let mut list = div().flex().flex_col().gap_2();

        // enumerate同时给出从0开始的下标和对应的标题
        for (index, title) in titles.into_iter().enumerate() {
            let row = div()
                .id(index) // 这组任务顺序固定,用下标区分每一行
                .w(px(260.))
                .px_4()
                .py_2()
                .rounded_lg()
                .bg(gpui::white())
                .cursor_pointer()
                .hover(|style| style.bg(rgb(0xe1ebff)))
                .child(format!("{}. {title}", index + 1))
                .on_click(move |_, _, _| {
                    // 回调在循环结束后才执行,用move让它记住本次循环的值
                    println!("下标: {index}, 标题: {title}");
                });

            // child接收原来的容器,返回添加了子元素的容器
            list = list.child(row);
        }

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
            .child(list)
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
            window.set_window_title("GPUI 学习清单");
            cx.new(|_| Lesson)
        })
        .detach_and_log_err(cx);
    });
}
