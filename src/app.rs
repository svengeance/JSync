//! Application state, clock subscriptions and input handling.
#[cfg(test)]
mod tests;
mod ui;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(windows)]
use crate::windows_media;
use crate::{
    lesson, suzume,
    timing::{Clock, Track},
};

use iced::{Font, Size, Subscription, Task, Theme, time::Instant, window};
use std::time::Duration;

pub fn run() -> iced::Result {
    #[cfg(target_arch = "wasm32")]
    console_error_panic_hook::set_once();
    #[cfg(windows)]
    let smoke = std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--smoke");
    iced::application(App::new, App::update, App::view)
        .title("JSync · Japanese reader")
        .window(window::Settings {
            size: Size::new(960., 520.),
            min_size: Some(Size::new(340., 290.)),
            position: window::Position::Centered,
            #[cfg(windows)]
            visible: !smoke,
            ..Default::default()
        })
        .default_font(Font::with_name("Fira Sans"))
        .font(include_bytes!("../assets/ZenKakuGothicNew-Medium.ttf").as_slice())
        .theme(Theme::Dark)
        .subscription(App::subscription)
        .run()
}

#[derive(Debug, Clone)]
enum Message {
    Tick,
    Play,
    Seek(i64),
    Step(bool),
    Offset(i64),
    Reset,
    English,
    Lesson,
    Suzume,
    Sentences(Option<suzume::Sentences>),
    Lines,
    Open(bool),
    Loaded(bool, String, String),
    Error(String),
    #[cfg(not(target_arch = "wasm32"))]
    Pin,
    #[cfg(windows)]
    Follow,
    #[cfg(windows)]
    Observe(windows_media::Observation),
    #[cfg(windows)]
    FinishSmoke,
    #[cfg(target_arch = "wasm32")]
    Browser(web::Event),
    #[cfg(target_arch = "wasm32")]
    Sources,
    #[cfg(target_arch = "wasm32")]
    Samples,
}

enum Material {
    Practice,
    Study(suzume::Study),
    Imported,
}

struct App {
    jp: Track,
    en: Option<Track>,
    title: String,
    material: Material,
    english: bool,
    clock: Clock,
    position: i64,
    offset: i64,
    external: Option<&'static str>,
    waiting: Option<String>,
    error: Option<String>,
    #[cfg(not(target_arch = "wasm32"))]
    pinned: bool,
    #[cfg(windows)]
    smoke: bool,
    #[cfg(target_arch = "wasm32")]
    remote: web::Remote,
}

#[cfg(not(target_arch = "wasm32"))]
fn load_file(path: &std::path::Path, english: bool) -> Message {
    if !path.is_file()
        || path
            .metadata()
            .is_ok_and(|m| m.len() > crate::timing::MAX_BYTES as u64)
    {
        return Message::Error("Choose a UTF-8 subtitle file under 4 MB.".into());
    }
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    match std::fs::read_to_string(path) {
        Ok(s) => Message::Loaded(english, name, s),
        Err(_) => Message::Error("Could not read this file. Save it as UTF-8.".into()),
    }
}

impl App {
    fn practice() -> Self {
        let (jp, en) = lesson::tracks();
        let clock = Clock::new(2100, jp.length, 0.);
        Self {
            jp,
            en: Some(en),
            title: "A walk to the sea".into(),
            material: Material::Practice,
            english: true,
            clock,
            position: 2100,
            offset: 0,
            external: None,
            waiting: None,
            error: None,
            #[cfg(not(target_arch = "wasm32"))]
            pinned: false,
            #[cfg(windows)]
            smoke: false,
            #[cfg(target_arch = "wasm32")]
            remote: Default::default(),
        }
    }

    fn new() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut app = Self::practice();
            let mut args = std::env::args_os().skip(1);
            let source = args.next();
            #[cfg(windows)]
            let source = source.filter(|arg| {
                app.smoke = arg == "--smoke";
                !app.smoke
            });
            match source {
                Some(path) if path == "--demo" => {}
                Some(path) if path == "--suzume" => {
                    let _ = app.update(Message::Suzume);
                }
                Some(path) => {
                    let _ = app.update(load_file(path.as_ref(), false));
                    if matches!(app.material, Material::Imported)
                        && let Some(en) = args.next()
                    {
                        let _ = app.update(load_file(en.as_ref(), true));
                    }
                }
                None => {}
            }
            app
        }
        #[cfg(target_arch = "wasm32")]
        Self::practice()
    }

    fn subscription(&self) -> Subscription<Message> {
        let mut subscriptions = Vec::new();
        if self.clock.rate > 0. {
            subscriptions.push(
                iced::time::every(Duration::from_millis(
                    if matches!(self.material, Material::Study(_)) {
                        40
                    } else {
                        100
                    },
                ))
                .map(|_| Message::Tick),
            );
        }
        #[cfg(windows)]
        if self.smoke {
            subscriptions.push(Subscription::run(|| {
                iced::futures::stream::once(async {
                    smol::Timer::after(Duration::from_secs(9)).await;
                    Message::FinishSmoke
                })
            }));
        }
        #[cfg(windows)]
        if self.external.is_some() {
            subscriptions.push(Subscription::run(windows_media::listen).map(Message::Observe));
        }
        #[cfg(target_arch = "wasm32")]
        subscriptions.push(Subscription::run(web::events));
        Subscription::batch(subscriptions)
    }

    fn set_clock(&mut self, c: Clock) {
        self.position = c.at(Instant::now());
        self.clock = c;
    }

    fn preview(&mut self, t: i64, play: bool) {
        self.external = None;
        self.waiting = None;
        self.set_clock(Clock::new(
            t.clamp(0, self.jp.length),
            self.jp.length,
            if play { 1. } else { 0. },
        ));
    }

    #[cfg(windows)]
    fn follow(&mut self) {
        self.preview(0, false);
        self.external = Some("Player");
        self.waiting = Some("Checking the active player".into());
    }

    fn cue_time(&self) -> i64 {
        self.position - self.offset
    }

    fn load(&mut self, english: bool, name: String, data: &str) {
        if !english && name.to_ascii_lowercase().ends_with(".jsync") {
            match suzume::Sentences::parse(data) {
                Ok(lines) => {
                    let _ = self.update(Message::Sentences(Some(lines)));
                }
                Err(reason) => self.error = Some(reason.into()),
            }
            return;
        }
        let track = match Track::parse(data) {
            Ok(t) => t,
            Err(e) => {
                self.error = Some(e.into());
                return;
            }
        };
        if english {
            self.en = Some(track);
            self.english = true;
            return;
        }
        self.material = Material::Imported;
        self.jp = track;
        self.en = None;
        self.offset = 0;
        self.title = name
            .rsplit_once('.')
            .map_or(name.as_str(), |(s, _)| s)
            .chars()
            .take(50)
            .collect();
        #[cfg(target_arch = "wasm32")]
        {
            self.remote.bound = self.remote.track.clone();
            if self.external.is_some() {
                self.refresh_remote();
                return;
            }
        }
        self.preview(
            self.jp
                .cues
                .iter()
                .find(|c| !c.line.is_empty())
                .map_or(0, |c| c.at),
            false,
        );
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        use Message::*;
        if !matches!(message, Tick) && !message.is_observation() {
            self.error = None
        }
        match message {
            #[cfg(windows)]
            FinishSmoke => {
                println!(
                    "Reader ready. Timed cues = {}, source = {}, state = {}",
                    self.jp.cues.len(),
                    self.external.unwrap_or("preview"),
                    self.waiting.as_deref().unwrap_or("ready")
                );
                return iced::exit();
            }
            Tick => {
                self.position = self.clock.at(Instant::now());
                if self.position >= self.clock.length {
                    self.clock.rate = 0.;
                }
            }
            Play if self.external.is_none() => {
                let start = if self.position >= self.clock.length {
                    0
                } else {
                    self.clock.at(Instant::now())
                };
                self.preview(start, self.clock.rate == 0.);
            }
            Seek(at) if self.external.is_none() => self.preview(at, self.clock.rate > 0.),
            Step(next) if self.external.is_none() => {
                let at = self
                    .jp
                    .adjacent(self.cue_time(), next)
                    .map_or(0, |c| c.at + self.offset);
                self.preview(at, self.clock.rate > 0.);
            }
            Play | Seek(_) | Step(_) => {}
            Offset(delta) => self.offset = (self.offset + delta).clamp(-5000, 5000),
            Reset => self.offset = 0,
            English => self.english = !self.english,
            Suzume => {
                let (track, study) = suzume::lesson();
                self.material = Material::Study(study);
                self.jp = track;
                self.en = None;
                self.title = suzume::TITLE.into();
                self.english = true;
                self.offset = 0;
                self.preview(0, false);
            }
            Sentences(lines) => {
                if lines.is_some() && !matches!(self.material, Material::Study(_)) {
                    let previous = (self.clock, self.position, self.external);
                    let _ = self.update(Suzume);
                    if previous.2 == Some("YouTube") {
                        (self.clock, self.position, self.external) = previous;
                    }
                }
                if let Material::Study(study) = &mut self.material {
                    study.show_lines = lines.is_some();
                    study.sentences = lines;
                    self.en = None;
                }
            }
            Lines => {
                if let Material::Study(study) = &mut self.material {
                    if study.sentences.is_some() {
                        study.show_lines = !study.show_lines;
                    } else {
                        #[cfg(target_arch = "wasm32")]
                        web::action("lines");
                        #[cfg(not(target_arch = "wasm32"))]
                        return self.update(Open(false));
                    }
                }
            }
            Lesson => {
                #[cfg(target_arch = "wasm32")]
                web::action("preview");
                #[cfg(not(target_arch = "wasm32"))]
                let pinned = self.pinned;
                *self = Self::practice();
                #[cfg(not(target_arch = "wasm32"))]
                {
                    self.pinned = pinned;
                }
            }
            Error(e) => self.error = Some(e),
            Open(english) => {
                #[cfg(not(target_arch = "wasm32"))]
                return Task::perform(
                    async move {
                        let picker = rfd::AsyncFileDialog::new()
                            .set_title(if english {
                                "Open English translations"
                            } else {
                                "Open Japanese subtitles"
                            })
                            .add_filter("Timed text", &["lrc", "vtt", "srt"]);
                        let picker = if english {
                            picker
                        } else {
                            picker.add_filter("Sentence lesson", &["jsync"])
                        };
                        let file = picker.pick_file().await?;
                        Some(load_file(file.path(), english))
                    },
                    |m| m,
                )
                .and_then(Task::done);
                #[cfg(target_arch = "wasm32")]
                web::action(if english { "english" } else { "japanese" });
            }
            Loaded(english, name, data) => self.load(english, name, &data),
            #[cfg(not(target_arch = "wasm32"))]
            Pin => {
                self.pinned = !self.pinned;
                let level = if self.pinned {
                    window::Level::AlwaysOnTop
                } else {
                    window::Level::Normal
                };
                return window::latest().and_then(move |id| window::set_level(id, level));
            }
            #[cfg(windows)]
            Follow => {
                if !matches!(self.material, Material::Practice) {
                    if self.external.is_some() {
                        let p = if self.waiting.is_some() {
                            self.jp.cues[0].at
                        } else {
                            self.position
                        };
                        self.preview(p, false);
                    } else {
                        self.follow()
                    }
                }
            }
            #[cfg(windows)]
            Observe(obs) if self.external.is_some() => match obs {
                windows_media::Observation::Waiting(reason) => {
                    self.waiting = Some(reason.into());
                    self.set_clock(Clock::new(0, self.jp.length, 0.));
                }
                windows_media::Observation::Matched(c) => {
                    self.waiting = None;
                    self.set_clock(c);
                }
            },
            #[cfg(windows)]
            Observe(_) => {}
            #[cfg(target_arch = "wasm32")]
            Sources => web::action("sources"),
            #[cfg(target_arch = "wasm32")]
            Samples => web::action("samples"),
            #[cfg(target_arch = "wasm32")]
            Browser(event) => self.browser(event),
        }
        Task::none()
    }
}

impl Message {
    fn is_observation(&self) -> bool {
        match self {
            #[cfg(windows)]
            Message::Observe(_) => true,
            #[cfg(target_arch = "wasm32")]
            Message::Browser(_) => true,
            _ => false,
        }
    }
}
