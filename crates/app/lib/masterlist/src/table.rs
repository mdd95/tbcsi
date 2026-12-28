use calamine::{Reader, open_workbook_auto};
use gpui_kit::{
    ClickEvent, Entity, SharedString, Window,
    base::{IndexPath, h_flex, v_flex},
    component::{
        ActiveTheme as _, WindowExt,
        button::{Button, ButtonVariants as _},
        dialog::{DialogFooter, DialogHeader, DialogTitle},
        select::{Select, SelectState},
        table::{DataTable, TableState},
    },
    div,
    prelude::*,
    px,
};
use rfd::AsyncFileDialog;
use std::{error::Error, ffi::OsStr, rc::Rc};

use crate::{colspec::ColumnSpec, delegate::SheetDelegate, rw::read_csv, sheet::Sheet};

macro_rules! eq_ci {
    ($ext:expr, $($pat:literal)|+) => {
        $($ext.eq_ignore_ascii_case($pat))||+
    };
}

macro_rules! clone {
    () => {};
    ($($old:ident $(=> $new:ident)?),+ $(,)?) => {
        $(
            clone!(@single $old $(=> $new)?);
        )+
    };
    (@single $old:ident => $new:ident) => {
        let $new = $old.clone();
    };
    (@single $var:ident) => {
        let $var = $var.clone();
    };
}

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
                .add_filter("Excel Workbook", &["xlsx", "xlsm", "xls"])
                .set_title("Select a file to import")
                .pick_file()
                .await;

            let Some(file) = handle else {
                return;
            };

            let path = file.path().to_path_buf();
            let ext = file.path().extension().and_then(OsStr::to_str);

            let result: Result<Option<Sheet>, Box<dyn Error + Send + Sync>> = match ext {
                Some(e) if eq_ci!(e, "csv") => {
                    clone!(path);
                    cx.background_executor()
                        .spawn(async move { read_csv(&path, b',') })
                        .await
                        .map(Some)
                        .map_err(Into::into)
                }
                Some(e) if eq_ci!(e, "tsv") => {
                    clone!(path);
                    cx.background_executor()
                        .spawn(async move { read_csv(&path, b'\t') })
                        .await
                        .map(Some)
                        .map_err(Into::into)
                }
                Some(e) if eq_ci!(e, "xlsx" | "xlsm" | "xls") => {
                    clone!(path);

                    let workbook = open_workbook_auto(&path).ok().unwrap();
                    let worksheets = workbook.sheet_names();

                    println!("{:?}", worksheets);

                    Ok(Some(Sheet::default()))
                }
                _ => todo!(),
            };

            this.update_in(cx, |this, win, cx| match result {
                Ok(Some(sheet)) => this.map_columns(sheet, win, cx),
                _ => todo!(),
            })
            .ok();
        })
        .detach();
    }

    fn map_columns(&mut self, sheet: Sheet, win: &mut Window, cx: &mut Context<Self>) {
        let mut options = vec![SharedString::from("(no selected column)")];

        options.extend(
            sheet
                .headers
                .iter()
                .enumerate()
                .map(|(i, h)| SharedString::from(format!("{}. {}", i + 1, h))),
        );

        let selects: Vec<_> = ColumnSpec::ALL
            .iter()
            .map(|field| {
                let found = sheet
                    .headers
                    .iter()
                    .position(|v| field.aliases.iter().any(|t| normalize(v) == normalize(t)))
                    .map_or(0, |i| i + 1);

                let items = options.clone();
                cx.new(|cx| SelectState::new(items, Some(IndexPath::default().row(found)), win, cx))
            })
            .collect();

        let view = cx.entity();
        let sheet = Rc::new(sheet);

        win.open_dialog(cx, move |dialog, _, _| {
            clone!(selects, view, sheet);

            dialog.w(px(520.)).content(move |ctn, _, _| {
                clone!(selects => chosen, view, sheet);

                ctn.child(DialogHeader::new().child(DialogTitle::new().child("Match columns")))
                    .child(
                        v_flex()
                            .gap_2()
                            .children(ColumnSpec::ALL.iter().zip(&selects).map(|(f, s)| {
                                h_flex()
                                    .gap_3()
                                    .child(div().w(px(120.)).child(f.label.to_string()))
                                    .child(div().flex_1().child(Select::new(s)))
                            })),
                    )
                    .child(
                        DialogFooter::new()
                            .child(
                                Button::new("btnCancel")
                                    .label("Cancel")
                                    .on_click(|_, win, cx| win.close_dialog(cx)),
                            )
                            .child(Button::new("btnApply").label("Import").on_click(
                                move |_, win, cx| {
                                    let mapping = chosen
                                        .iter()
                                        .map(|s| {
                                            s.read(cx)
                                                .selected_index(cx)
                                                .and_then(|i| i.row.checked_sub(1))
                                        })
                                        .collect::<Vec<_>>();

                                    view.update(cx, |this, cx| this.apply(&sheet, &mapping, cx));
                                    win.close_dialog(cx);
                                },
                            )),
                    )
            })
        });
    }

    fn apply(&mut self, sheet: &Sheet, mapping: &[Option<usize>], cx: &mut Context<Self>) {
        let rows = sheet
            .rows
            .iter()
            .map(|r| {
                mapping
                    .iter()
                    .map(|s| s.and_then(|i| r.get(i)).cloned().unwrap_or_default())
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();

        let count = rows.len();

        self.table.update(cx, |table, cx| {
            let delegate = table.delegate_mut();

            delegate.sheet = Some(Sheet {
                headers: ColumnSpec::headers(),
                rows,
            });

            table.refresh(cx);
        });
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

fn normalize(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase()
}
