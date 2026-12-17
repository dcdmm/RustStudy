use gpui::{
    App, Bounds, Context, FocusHandle, KeyDownEvent, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, rgb, size,
};

// 用枚举表示当前选中的页面,同一时间只会选中一个
#[derive(Clone, Copy, PartialEq)]
enum Page {
    Mouse,
    Keyboard,
}

struct Tabs {
    page: Page,
    focus: FocusHandle,
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(420.), px(260.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };

        cx.open_window(options, |window, cx| {
            window.set_window_title("GPUI 标签页");
            // 打开窗口时就让页面获得焦点,这样可以直接按方向键
            let focus = cx.focus_handle();
            focus.focus(window, cx);
            cx.new(|_| Tabs {
                page: Page::Mouse,
                focus,
            })
        })
        .detach_and_log_err(cx);
    });
}

impl Render for Tabs {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // 两个标签共用同一段样式和点击逻辑,只传入不同的页面和标题
        let tab = |page: Page, title: &'static str| {
            div()
                .id(title)
                .px_5()
                .py_2()
                .rounded_lg()
                .bg(gpui::white())
                .cursor_pointer()
                .when(self.page == page, |style| {
                    style.bg(rgb(0x245acb)).text_color(gpui::white())
                })
                .child(title)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.page = page;
                    cx.notify();
                }))
        };

        // 标签颜色和正文都由同一个page决定
        let content = match self.page {
            Page::Mouse => "on_click 处理鼠标点击",
            Page::Keyboard => "on_key_down 处理键盘按键",
        };
        let bar = div()
            .flex()
            .gap_2()
            .child(tab(Page::Mouse, "鼠标"))
            .child(tab(Page::Keyboard, "键盘"));

        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                this.page = match event.keystroke.key.as_str() {
                    "left" => Page::Mouse,
                    "right" => Page::Keyboard,
                    _ => return,
                };
                cx.notify();
            }))
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .bg(rgb(0xf4f7fb))
            .text_color(rgb(0x192c49))
            .child(bar)
            .child(div().text_xl().child(content))
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0x546684))
                    .child("点击标签，或按左右方向键切换"),
            )
    }
}
