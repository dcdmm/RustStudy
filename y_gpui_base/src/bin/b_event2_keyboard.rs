// 用FocusHandle接收键盘输入,点击和按空格键都能切换状态
// 试一试: 先按空格键,再点击按钮,最后按其他键观察状态

use gpui::{
    App, Bounds, Context, FocusHandle, KeyDownEvent, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, rgb, size,
};

struct Lesson {
    done: bool,
    focus: FocusHandle, // 保留焦点句柄,供窗口把按键事件交给当前视图
}

impl Lesson {
    // 点击和按键共用同一段代码,修改状态后都要通知GPUI刷新
    fn toggle(&mut self, cx: &mut Context<Self>) {
        self.done = !self.done;
        cx.notify();
    }
}

impl Render for Lesson {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
            .on_click(cx.listener(|this, _, _, cx| this.toggle(cx)));

        div()
            .track_focus(&self.focus) // 把焦点句柄关联到外层元素
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                println!("按键: {}", event.keystroke.key);
                // 按住按键时系统可能重复发送事件,这里只处理第一次
                if event.keystroke.key == "space" && !event.is_held {
                    this.toggle(cx);
                }
            }))
            .size_full()
            .flex()
            .flex_col()
            .justify_center()
            .items_center()
            .gap_4()
            .bg(rgb(0xf4f7fb))
            .child(div().text_xl().text_color(rgb(0x192c49)).child("学习清单"))
            .child(item)
            .child("点击按钮或按空格键")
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
            let focus = cx.focus_handle();
            focus.focus(window, cx); // 窗口打开时请求焦点,可以直接按空格键
            cx.new(|_| Lesson { done: false, focus })
        })
        .detach_and_log_err(cx);
    });
}
