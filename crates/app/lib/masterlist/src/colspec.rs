use gpui_kit::{SharedString, component::table::Column, px};

pub struct ColumnSpec {
    pub id: &'static str,
    pub label: &'static str,
    pub aliases: &'static [&'static str],
    pub width: f32,
}

impl ColumnSpec {
    pub const ALL: &'static [Self] = &[
        Self {
            id: "job_order",
            label: "Job Order",
            aliases: &["joborder", "jonumber", "jobordernumber"],
            width: 180.,
        },
        Self {
            id: "nature_of_work",
            label: "Nature of Work",
            aliases: &["natureofwork"],
            width: 120.,
        },
        Self {
            id: "work_order",
            label: "Work Order",
            aliases: &["workorder", "monumber"],
            width: 120.,
        },
        Self {
            id: "location",
            label: "Location",
            aliases: &["location", "address"],
            width: 240.,
        },
        Self {
            id: "description",
            label: "Description",
            aliases: &["description"],
            width: 200.,
        },
        Self {
            id: "date_awarded",
            label: "Date Awarded",
            aliases: &["dateawarded"],
            width: 120.,
        },
        Self {
            id: "date_completed",
            label: "Date Completed",
            aliases: &["datecompleted"],
            width: 120.,
        },
        Self {
            id: "status",
            label: "Status",
            aliases: &["status", "implementationstatus"],
            width: 100.,
        },
    ];

    pub fn to_column(&self) -> Column {
        Column::new(self.id, self.label).width(px(self.width))
    }

    pub fn columns() -> Vec<Column> {
        Self::ALL.iter().map(Self::to_column).collect()
    }

    pub fn headers() -> Vec<SharedString> {
        Self::ALL
            .iter()
            .map(|f| SharedString::from(f.label))
            .collect()
    }
}
