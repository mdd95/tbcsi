use gpui_kit::{
    App, ParentElement, SharedString, Styled, Window,
    component::table::{Column, TableDelegate, TableState},
    div,
    prelude::*,
};

use crate::field::Field;
use crate::sheet::Sheet;

pub struct SheetDelegate {
    columns: Vec<Column>,
    pub order: Vec<usize>,
    pub sheet: Option<Sheet>,
}

impl SheetDelegate {
    pub fn new() -> Self {
        Self {
            sheet: None,
            columns: Field::to_columns(),
            order: Vec::new(),
        }
    }

    fn cell(&self, row_ix: usize, col_ix: usize) -> Option<&str> {
        self.sheet
            .as_ref()?
            .rows
            .get(row_ix)?
            .get(col_ix)
            .map(SharedString::as_str)
    }
}

impl TableDelegate for SheetDelegate {
    fn columns_count(&self, _: &App) -> usize {
        self.columns.len()
    }

    fn rows_count(&self, _: &App) -> usize {
        self.sheet.as_ref().map_or(0, |s| s.rows.len())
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
            .child(self.cell(row_ix, col_ix).unwrap_or("").to_string())
    }
}
