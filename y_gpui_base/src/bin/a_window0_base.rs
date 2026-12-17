// 用open_window创建窗口,用Render显示一行文字
// 先看main,再看render,试着把"创建窗口"改成自己的名字

use gpui::{App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, size};

struct Lesson;

fn main() {
    // application创建应用,run启动事件循环,cx是应用的上下文
    gpui_platform::application().run(|cx: &mut App| {
        // 窗口宽380像素,高240像素,初始位置在屏幕中央
        let bounds = Bounds::centered(None, size(px(380.), px(240.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default() // 其余窗口选项使用默认值
        };

        // open_window创建窗口,闭包返回窗口中要显示的根视图
        cx.open_window(options, |window, cx| {
            window.set_window_title("GPUI 学习清单");
            cx.new(|_| Lesson) // 创建Lesson实例,由GPUI管理
        })
        .detach_and_log_err(cx); // 让打开窗口的任务继续执行,失败时记录错误
    });
}

// 给Lesson实现Render,GPUI就知道如何绘制它
impl Render for Lesson {
    // _window代表当前窗口,_cx代表当前视图的上下文,显示静态文字时用不到
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // div创建容器,child把文字放进容器
        div().child("创建窗口")
    }
}
