#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if std::env::args().any(|a| a == "--self-test") {
        std::process::exit(voice_type_lib::self_test());
    }
    voice_type_lib::run()
}
