use gpui_kit::SharedString;

#[derive(Default)]
pub struct Sheet {
    pub headers: Vec<SharedString>,
    pub rows: Vec<Vec<SharedString>>,
}
