use gpui_kit::{
    Context, Entity, Window,
    base::StyledExt as _,
    component::{TitleBar, v_flex},
    div,
    prelude::*,
};
use masterlist::{db::Db, table::Viewer};

pub struct MainApp {
    masterlist: Entity<Viewer>,
}

impl MainApp {
    pub fn new(db: Db, win: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            masterlist: cx.new(move |cx| Viewer::new(db, win, cx)),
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
