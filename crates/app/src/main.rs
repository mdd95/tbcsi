#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod win;

use crate::win::run_app;

fn main() {
    run_app();
}
