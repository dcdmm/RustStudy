use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};

struct Item {
    title: &'static str,
    done: bool,
}

struct Checklist {
    items: Vec<Item>,
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(420.), px(320.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };

        cx.open_window(options, |window, cx| {
            window.set_window_title("GPUI 学习清单");
            let titles = ["创建窗口", "监听点击", "刷新界面"];
            let items = titles
                .into_iter()
                .map(|title| Item { title, done: false })
                .collect();
            cx.new(|_| Checklist { items })
        })
        .detach_and_log_err(cx);
    });
}

impl Render for Checklist {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // 每次根据列表重新统计,不用在点击时另外维护一个计数器
        let done = self.items.iter().filter(|item| item.done).count();
        let total = self.items.len();
        let mut list = div().flex().flex_col().gap_2();

        for (index, item) in self.items.iter().enumerate() {
            // 这里的列表顺序固定,可以用下标作为每一行的id
            let row = div()
                .id(index)
                .w(px(300.))
                .px_4()
                .py_2()
                .flex()
                .justify_between()
                .rounded_lg()
                .bg(gpui::white())
                .cursor_pointer()
                .hover(|style| style.bg(rgb(0xe1ebff)))
                .child(item.title)
                .child(if item.done {
                    div().text_color(rgb(0x087556)).child("已完成")
                } else {
                    div().text_color(rgb(0x546684)).child("待完成")
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    // move让每个回调记住自己的下标,点击时只修改这一项
                    let item = &mut this.items[index];
                    item.done = !item.done;
                    cx.notify();
                }));

            list = list.child(row);
        }

        let hint = if done == total {
            "全部完成！"
        } else {
            "点击任意一行，切换完成状态"
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .bg(rgb(0xf4f7fb))
            .text_color(rgb(0x192c49))
            .child(div().text_xl().child(format!("学习进度  {done} / {total}")))
            .child(list)
            .child(div().text_sm().text_color(rgb(0x546684)).child(hint))
    }
}
