#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod art;
mod lesson;
mod suzume;
mod timing;
#[cfg(windows)]
mod windows_media;

fn main() -> iced::Result {
    app::run()
}
