use gpui_kit::{
    base::{StyledExt, v_flex},
    component::{ActiveTheme, TitleBar},
    *,
};

pub(crate) struct MainApp;

impl Render for MainApp {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .child(
                TitleBar::new().bg(cx.theme().title_bar).child(
                    div()
                        .text_xs()
                        .font_medium()
                        .child("Main App with GPUI Kit"),
                ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .child("MAIN APP CONTENT"),
            )
    }
}
