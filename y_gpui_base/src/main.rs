// prelude导入常用的trait,例如Render以及提供child方法的ParentElement
use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb,
    size,
};

// Counter是我们定义的视图,需要在多次渲染之间保留的数据放在这里
struct Counter {
    count: u32,
}

fn main() {
    // run启动事件循环,app负责创建窗口和管理应用里的数据
    gpui_platform::application().run(|app: &mut App| {
        let bounds = Bounds::centered(None, size(px(380.), px(240.)), app);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)), // 窗口大小和位置
            ..Default::default()
        };

        // app.new把Counter交给GPUI管理,返回的Entity<Counter>是访问它的句柄
        app.open_window(options, |window, app| -> Entity<Counter> {
            window.set_window_title("GPUI 计数器");
            app.new(|_| {
                println!("创建 Counter");
                Counter { count: 0 }
            })
        })
        .detach_and_log_err(app); // 让打开窗口的任务继续执行,失败时记录错误
    });
}

impl Render for Counter {
    // GPUI调用render来获取当前界面,这里的Context<Self>就是Context<Counter>
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        println!("render 读取 count = {}", self.count);
        let label = format!("已点击 {} 次", self.count);

        // 这里先创建回调,等用户点击时,cx.listener会把当前Counter传给回调
        let increment = cx.listener(|counter, _event, _window, cx| {
            counter.count += 1;
            println!("点击后 count = {}", counter.count);
            cx.notify(); // 告诉GPUI状态变了,下次渲染时label会根据新值生成
        });

        // div是容器,给它一个稳定的id就可以用on_click监听点击
        let button = div()
            .id("increment")
            .px_6()
            .py_2()
            .rounded_lg()
            .bg(rgb(0x245acb))
            .text_color(gpui::white())
            .cursor_pointer()
            .hover(|style| style.bg(rgb(0x1947a5)))
            .child("点我 +1")
            .on_click(increment);

        // 返回整棵元素树,外层div把文字和按钮从上到下居中排列
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .bg(rgb(0xf4f7fb))
            .text_color(rgb(0x192c49))
            .text_xl()
            .child(label)
            .child(button)
    }
}
