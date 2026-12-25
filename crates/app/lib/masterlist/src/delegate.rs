use gpui_kit::{
    App, ParentElement, SharedString, Styled, Window,
    component::table::{Column, TableDelegate, TableState},
    div,
    prelude::*,
    px,
};

use crate::sheet::Sheet;

struct Field {
    name: &'static str,
    width: f32,
}

const FIELDS: [Field; 5] = [
    Field {
        name: "Job Order",
        width: 90.,
    },
    Field {
        name: "Nature of Work",
        width: 120.,
    },
    Field {
        name: "Work Order",
        width: 120.,
    },
    Field {
        name: "Location",
        width: 180.,
    },
    Field {
        name: "Description",
        width: 180.,
    },
];

pub struct SheetDelegate {
    sheet: Option<Sheet>,
    columns: Vec<Column>,
    order: Vec<usize>,
}

impl SheetDelegate {
    pub fn new() -> Self {
        let columns = FIELDS
            .iter()
            .enumerate()
            .map(|(ix, field)| {
                Column::new(format!("col-{}", ix), field.name).width(px(field.width))
            })
            .collect();

        Self {
            sheet: None,
            columns,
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
            .child(match self.cell(self.order[row_ix], col_ix) {
                Some(e) => e.to_string(),
                None => "".to_string(),
            })
    }
}
