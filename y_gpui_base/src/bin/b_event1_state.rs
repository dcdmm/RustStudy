// 在点击回调里修改状态,调用cx.notify()通知GPUI刷新
// 试一试: 连续点击2次,观察终端里的bool值和窗口里的文字

use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};

// 把状态保存在结构体里,每次调用render时都能读到上一次点击的结果
struct Lesson {
    done: bool,
}

impl Lesson {
    fn toggle(&mut self) {
        self.done = !self.done;
    }
}

impl Render for Lesson {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = div().text_xl().text_color(rgb(0x192c49)).child("学习清单");
        let status = if self.done { "已完成" } else { "待完成" };

        let item = div()
            .id("task")
            .px_6()
            .py_2()
            .rounded_lg()
            .bg(rgb(0x245acb))
            .text_color(gpui::white())
            .cursor_pointer()
            .hover(|style| style.bg(rgb(0x1947a5)))
            .child(format!("创建窗口  {status}"))
            // cx.listener把当前视图作为第一个参数传进来,this的类型是&mut Lesson
            .on_click(cx.listener(|this, _event, _window, cx| {
                this.toggle();
                println!("done: {}", this.done);
                cx.notify(); // 通知GPUI刷新,下次render会根据新的done生成文字
            }));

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
            cx.new(|_| Lesson { done: false })
        })
        .detach_and_log_err(cx);
    });
}

// 单独验证状态变化,运行这个测试不需要打开窗口
#[test]
fn test01_toggle() {
    let mut lesson = Lesson { done: false };
    lesson.toggle();
    assert!(lesson.done);
    lesson.toggle();
    assert!(!lesson.done);
}
