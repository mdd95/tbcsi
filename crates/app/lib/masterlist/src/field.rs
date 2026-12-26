use gpui_kit::{SharedString, component::table::Column, px};

pub struct Field {
    pub label: &'static str,
    pub token: &'static [&'static str],
    pub width: f32,
}

impl Field {
    pub const COLUMNS: &'static [Self] = &[
        Field {
            label: "Job Order",
            token: &["joborder", "jonumber"],
            width: 180.,
        },
        Field {
            label: "Nature of Work",
            token: &["natureofwork"],
            width: 120.,
        },
        Field {
            label: "Work Order",
            token: &["workorder", "monumber"],
            width: 120.,
        },
        Field {
            label: "Location",
            token: &["location", "address"],
            width: 240.,
        },
        Field {
            label: "Description",
            token: &["description"],
            width: 200.,
        },
        Field {
            label: "Date Awarded",
            token: &["dateawarded"],
            width: 120.,
        },
        Field {
            label: "Date Completed",
            token: &["datecompleted"],
            width: 120.,
        },
        Field {
            label: "Status",
            token: &["status", "implementationstatus"],
            width: 100.,
        },
    ];

    pub fn to_columns() -> Vec<Column> {
        Self::COLUMNS
            .iter()
            .enumerate()
            .map(|(i, f)| Column::new(format!("c_{}", i), f.label).width(px(f.width)))
            .collect()
    }

    pub fn headers() -> Vec<SharedString> {
        Self::COLUMNS
            .iter()
            .map(|f| SharedString::from(f.label))
            .collect()
    }
}
