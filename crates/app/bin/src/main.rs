#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod err;
mod win;

use crate::win::run_app;

fn main() {
    if let Err(err) = run_app() {
        eprintln!("Fatal startup error: {}", err);
        std::process::exit(1);
    }
}
