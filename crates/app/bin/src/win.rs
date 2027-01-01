use std::{fs, path::PathBuf};

use directories::ProjectDirs;
use gpui_kit::{
    Bounds, WindowBounds, WindowOptions, application, assets, component::TitleBar, init,
    open_window, prelude::*, px, size,
};
use masterlist::db::Db;

use crate::{app::MainApp, err::AppErr};

const DB_FILENAME: &str = "records.sqlite3";

pub fn run_app() -> Result<(), AppErr> {
    let db_path = get_db_path(DB_FILENAME)?;
    let db = Db::open(&db_path).map_err(|e| AppErr::Db(e.to_string()))?;

    application().with_assets(assets::Assets).run(|cx| {
        let win_s = size(px(960.), px(640.));
        let bounds = Bounds::centered(None, win_s.clone(), cx);

        init(cx);

        open_window(
            WindowOptions {
                app_owns_titlebar_drag: true,
                titlebar: Some(TitleBar::title_bar_options()),
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(win_s),
                ..Default::default()
            },
            cx,
            |win, cx| cx.new(|cx| MainApp::new(db, win, cx)),
        )
        .detach_and_log_err(cx);
    });

    Ok(())
}

fn get_db_path(filename: &str) -> Result<PathBuf, AppErr> {
    let proj_dir = ProjectDirs::from("com", "mjayar", "tbcsi").ok_or(AppErr::NoProjDir)?;
    let data_dir = proj_dir.data_local_dir();

    fs::create_dir_all(data_dir)?;
    Ok(data_dir.join(filename))
}
