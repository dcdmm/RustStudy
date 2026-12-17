// 用Flex布局把标题和任务从上到下排列
// 试一试: 去掉flex_col(),观察两行文字变成什么排列方式

use gpui::{App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size};

struct Lesson;

impl Render for Lesson {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full() // 占满窗口,给居中排列留出空间
            .flex() // 使用Flex布局,默认从左到右排列
            .flex_col() // 改为从上到下排列
            .justify_center() // 沿主轴居中,这里是竖直方向
            .items_center() // 沿交叉轴居中,这里是水平方向
            .gap_4() // 两个子元素之间留出间距
            .child("学习清单")
            .child("创建窗口")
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
