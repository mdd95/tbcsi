use gpui_kit::prelude::*;
use gpui_kit::{
    Bounds, WindowBounds, WindowOptions, application, assets, component::TitleBar, init,
    open_window, px, size,
};

use crate::app::MainApp;

pub fn run_app() {
    application().with_assets(assets::Assets).run(|cx| {
        let win_size = size(px(960.), px(640.));
        let bounds = Bounds::centered(None, win_size.clone(), cx);

        init(cx);

        open_window(
            WindowOptions {
                app_owns_titlebar_drag: true,
                titlebar: Some(TitleBar::title_bar_options()),
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(win_size),
                ..Default::default()
            },
            cx,
            |_, cx| cx.new(|cx| MainApp::new(cx)),
        )
        .detach_and_log_err(cx);
    })
}
