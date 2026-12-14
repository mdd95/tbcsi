use gpui_kit::{
    component::{ActiveTheme, button::Button, separator::Separator, toolbar::Toolbar},
    *,
};
use rfd::AsyncFileDialog;

pub struct MasterList;

impl Render for MasterList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w_full().child(
            Toolbar::new("toolbar")
                .border_b_1()
                .border_color(cx.theme().border)
                .child(
                    Button::new("btn-import")
                        .label("Import")
                        .on_click(cx.listener(|_, _, _, cx| open_file(cx))),
                )
                .child(Button::new("btn-export").label("Export"))
                .content(Separator::vertical().h_5()),
        )
    }
}

fn open_file(cx: &mut Context<MasterList>) {
    cx.spawn(async move |this, cx| {
        let file = AsyncFileDialog::new()
            .add_filter("CSV File", &["csv"])
            .set_title("Select a CSV File")
            .pick_file()
            .await;

        if let Some(file_handle) = file {
            let path = file_handle.path().to_path_buf();
            this.update(cx, |_, cx| {
                let p = Some(path);
                println!("{:?}", p);
                cx.notify();
            })
            .ok();
        }
    })
    .detach();
}
