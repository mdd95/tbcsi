use gpui_kit::{
    ClickEvent, Entity, Window,
    base::{h_flex, v_flex},
    component::{
        ActiveTheme as _,
        button::{Button, ButtonVariants as _},
        table::{DataTable, TableState},
    },
    div,
    prelude::*,
};
use rfd::AsyncFileDialog;

use crate::delegate::SheetDelegate;
use crate::sheet::Sheet;

pub struct Viewer {
    table: Entity<TableState<SheetDelegate>>,
}

impl Viewer {
    pub fn new(win: &mut Window, cx: &mut Context<Self>) -> Self {
        let table = cx.new(|cx| TableState::new(SheetDelegate::new(), win, cx));

        Self { table }
    }

    fn import(&mut self, _: &ClickEvent, win: &mut Window, cx: &mut Context<Self>) {
        cx.spawn_in(win, async move |this, cx| {
            let handle = AsyncFileDialog::new()
                .add_filter("CSV File", &["csv"])
                .add_filter("TSV File", &["tsv"])
                .add_filter("Excel File", &["xlsx", "xlsm", "xls"])
                .set_title("Select a file to import")
                .pick_file()
                .await;

            let Some(file) = handle else {
                return;
            };

            let path = file.path().to_path_buf();

            let result = cx
                .background_executor()
                .spawn(async move { Sheet::read(&path) })
                .await;

            this.update_in(cx, |this, win, cx| match result {
                Ok(sheet) => todo!(),
                Err(err) => todo!(),
            })
            .ok();
        })
        .detach();
    }
}

impl Render for Viewer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .p_3()
            .gap_3()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(
                h_flex().gap_3().child(
                    Button::new("open")
                        .primary()
                        .label("Open CSV")
                        .on_click(cx.listener(Self::import)),
                ),
            )
            .child(DataTable::new(&self.table).stripe(true).bordered(true))
    }
}
