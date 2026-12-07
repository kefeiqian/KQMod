#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    kqmod_controller_lib::run()
}
