// 用actions!定义操作,用KeyBinding把按键绑定到操作,再用on_action处理
// 试一试: 把"enter"改成"ctrl-t",重新运行后按Ctrl+T切换状态

use gpui::{
    App, Bounds, Context, FocusHandle, KeyBinding, Window, WindowBounds, WindowOptions, actions,
    div, prelude::*, px, rgb, size,
};

// 定义一个名为Toggle的操作,lesson是命名空间,完整名称是lesson::Toggle
actions!(lesson, [Toggle]);

struct Lesson {
    done: bool,
    focus: FocusHandle,
}

impl Render for Lesson {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let status = if self.done { "已完成" } else { "待完成" };

        div()
            .track_focus(&self.focus) // 操作沿着获得焦点的元素分发,所以同样需要焦点
            // 和b_event2_keyboard相比,这里只关心Toggle操作,不用判断按下的是哪个键
            .on_action(cx.listener(|this, _: &Toggle, _, cx| {
                this.done = !this.done;
                println!("收到 Toggle, done: {}", this.done);
                cx.notify();
            }))
            .size_full()
            .flex()
            .flex_col()
            .justify_center()
            .items_center()
            .gap_4()
            .bg(rgb(0xf4f7fb))
            .text_color(rgb(0x192c49))
            .child(div().text_xl().child(format!("创建窗口  {status}")))
            .child("按空格键或回车键")
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        // 在应用级别登记按键和操作的对应关系,None表示不限制生效范围
        cx.bind_keys([
            KeyBinding::new("space", Toggle, None),
            KeyBinding::new("enter", Toggle, None),
        ]);

        let bounds = Bounds::centered(None, size(px(380.), px(240.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };

        cx.open_window(options, |window, cx| {
            window.set_window_title("GPUI 快捷键");
            let focus = cx.focus_handle();
            focus.focus(window, cx);
            cx.new(|_| Lesson { done: false, focus })
        })
        .detach_and_log_err(cx);
    });
}
