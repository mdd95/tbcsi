use csv::ReaderBuilder;
use gpui_kit::{
    component::{ActiveTheme, button::Button, separator::Separator, toolbar::Toolbar},
    *,
};
use rfd::AsyncFileDialog;

struct ListRow {
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
}

pub struct MasterList {
    data: Option<ListRow>,
    error: Option<String>,
}

impl MasterList {
    pub fn new() -> Self {
        Self {
            data: None,
            error: None,
        }
    }

    fn open_csv(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let file = AsyncFileDialog::new()
                .add_filter("CSV File", &["csv"])
                .set_title("Select a CSV File")
                .pick_file()
                .await;

            let Some(file_handle) = file else {
                return;
            };

            let path = file_handle.path().to_path_buf();

            let result = (|| -> Result<ListRow, csv::Error> {
                let mut reader = ReaderBuilder::new().has_headers(true).from_path(path)?;

                let headers = reader.headers()?.iter().map(ToString::to_string).collect();

                let mut rows = Vec::new();

                for record in reader.records() {
                    let record = record?;
                    rows.push(record.iter().map(ToString::to_string).collect())
                }
                Ok(ListRow { headers, rows })
            })();

            this.update(cx, |this, cx| {
                match result {
                    Ok(data) => {
                        this.data = Some(data);
                    }
                    Err(err) => {
                        this.error = Some(err.to_string());
                    }
                }

                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

impl Render for MasterList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .child(
                Toolbar::new("toolbar")
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(
                        Button::new("btn-import")
                            .label("Import")
                            .on_click(cx.listener(|this, _, _, cx| this.open_csv(cx))),
                    )
                    .child(Button::new("btn-export").label("Export"))
                    .content(Separator::vertical().h_5()),
            )
            .child(div().w_full().p_4().child(match &self.error {
                Some(error) => div().child(format!("Error: {}", error)),
                None => div().child(match &self.data {
                    Some(data) => format!(
                        "Loaded {} rows and {} columns",
                        data.rows.len(),
                        data.headers.len()
                    ),
                    None => "No CSV loaded".to_string(),
                }),
            }))
    }
}
