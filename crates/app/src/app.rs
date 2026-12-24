use gpui_kit::{
    Context, Entity, Window,
    base::StyledExt as _,
    component::{TitleBar, v_flex},
    div,
    prelude::*,
};
use masterlist::CsvViewer;

pub struct MainApp {
    masterlist: Entity<CsvViewer>,
}

impl MainApp {
    pub fn new(win: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            masterlist: cx.new(move |cx| CsvViewer::new(None, win, cx)),
        }
    }
}

impl Render for MainApp {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .child(
                TitleBar::new().child(
                    div()
                        .text_xs()
                        .font_medium()
                        .child("Main App with GPUI Kit"),
                ),
            )
            .child(div().flex().flex_1().child(self.masterlist.clone()))
    }
}
