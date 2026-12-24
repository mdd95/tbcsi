use csv::ReaderBuilder;
use gpui_kit::{
    App, ClickEvent, Context, Entity, PathPromptOptions, Render, SharedString, Window,
    component::{
        ActiveTheme as _,
        button::{Button, ButtonVariants as _},
        h_flex,
        table::{Column, DataTable, TableDelegate, TableState},
        v_flex,
    },
    div,
    prelude::*,
    px,
};
use std::path::PathBuf;

#[derive(Default)]
pub struct CsvDelegate {
    columns: Vec<Column>,
    rows: Vec<Vec<SharedString>>,
    order: Vec<usize>,
}

impl CsvDelegate {
    fn read(path: &PathBuf) -> Result<Self, csv::Error> {
        let is_tsv = path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("tsv"));

        let mut reader = ReaderBuilder::new()
            .delimiter(if is_tsv { b'\t' } else { b',' })
            .flexible(true)
            .from_path(path)?;

        let headers = reader.headers()?.clone();

        let mut rows = Vec::new();

        for record in reader.records() {
            rows.push(
                record?
                    .iter()
                    .map(|v| SharedString::from(v.to_string()))
                    .collect::<Vec<_>>(),
            );
        }

        let columns = headers
            .iter()
            .enumerate()
            .map(|(ix, name)| {
                let longest = rows
                    .iter()
                    .take(100)
                    .filter_map(|r| r.get(ix))
                    .map(|v| v.chars().count())
                    .chain([name.chars().count()])
                    .max()
                    .unwrap_or(0);

                let width = (longest as f32 * 8. + 40.).clamp(80., 360.);

                Column::new(
                    format!("col-{}", ix),
                    name.trim_start_matches('\u{feff}').to_string(),
                )
                .width(px(width))
                .sortable()
            })
            .collect();

        let order = (0..rows.len()).collect();

        Ok(Self {
            columns,
            rows,
            order,
        })
    }

    fn cell(&self, row_ix: usize, col_ix: usize) -> SharedString {
        self.rows[row_ix].get(col_ix).cloned().unwrap_or_default()
    }
}


impl TableDelegate for CsvDelegate {
    fn columns_count(&self, _: &App) -> usize {
        self.columns.len()
    }

    fn rows_count(&self, _: &App) -> usize {
        self.order.len()
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        self.columns[col_ix].clone()
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        div()
            .truncate()
            .child(self.cell(self.order[row_ix], col_ix))
    }
}

pub struct CsvViewer {
    table: Entity<TableState<CsvDelegate>>,
    status: SharedString,
}

impl CsvViewer {
    pub fn new(path: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let table = cx.new(|cx| TableState::new(CsvDelegate::default(), window, cx));

        let mut this = Self {
            table,
            status: "Open a file to get started".into(),
        };

        if let Some(path) = path {
            this.load(path, window, cx)
        };

        this
    }

    fn open(&mut self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });

        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = paths.await else {
                return;
            };

            if let Some(path) = paths.into_iter().next() {
                this.update_in(cx, |this, window, cx| this.load(path, window, cx))
                    .ok();
            }
        })
        .detach();
    }

    fn load(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.status = format!("Loading {}...", path.display()).into();
        cx.notify();

        cx.spawn_in(window, async move |this, cx| {
            let file = path.clone();
            let result = cx
                .background_executor()
                .spawn(async move { CsvDelegate::read(&file) })
                .await;

            this.update(cx, |this, cx| match result {
                Ok(data) => {
                    this.status = format!(
                        "{}: {} rows, {} columns",
                        path.display(),
                        data.rows.len(),
                        data.columns.len()
                    )
                    .into();

                    this.table.update(cx, |table, cx| {
                        *table.delegate_mut() = data;
                        table.refresh(cx);
                    });
                }
                Err(err) => this.status = format!("Couldn't read file: {}", err).into(),
            })
            .ok();
        })
        .detach();
    }
}

impl Render for CsvViewer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .p_3()
            .gap_3()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(
                h_flex()
                    .gap_3()
                    .child(
                        Button::new("open")
                            .primary()
                            .label("Open CSV")
                            .on_click(cx.listener(Self::open)),
                    )
                    .child(div().text_sm().child(self.status.clone())),
            )
            .child(DataTable::new(&self.table).stripe(true).bordered(true))
    }
}
