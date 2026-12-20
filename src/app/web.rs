use super::{App, Clock, Material, Message};
use crate::timing::MAX_BYTES;
use iced::futures::channel::mpsc::{self, UnboundedReceiver, UnboundedSender};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

#[derive(Clone, Debug)]
pub enum Event {
    Disconnect,
    Update {
        id: String,
        name: String,
        clock: Clock,
        media: bool,
    },
    Waiting(String),
}

#[derive(Default)]
pub struct Remote {
    pub bound: Option<String>,
    pub track: Option<String>,
    pub name: String,
}

thread_local! {
    static SENDER:RefCell<Option<UnboundedSender<Message>>>=const {RefCell::new(None)};
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace=window, js_name=jsyncAction)]
    pub fn action(name: &str);
}

pub fn events() -> UnboundedReceiver<Message> {
    let (tx, rx) = mpsc::unbounded();
    SENDER.with_borrow_mut(|s| *s = Some(tx));
    action("ready");
    rx
}

fn send(msg: Message) {
    SENDER.with_borrow(|s| {
        if let Some(tx) = s {
            let _ = tx.unbounded_send(msg);
        }
    });
}

#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").into()
}

#[wasm_bindgen]
pub fn practice_lesson() {
    send(Message::Lesson);
}

#[wasm_bindgen]
pub fn suzume_lesson() {
    send(Message::Suzume);
}

#[wasm_bindgen]
pub fn suzume_guide() -> String {
    crate::suzume::GUIDE.into()
}

#[wasm_bindgen]
pub fn set_sentences(data: &str, activate: bool) -> Result<(), JsValue> {
    let lines = crate::suzume::Sentences::parse(data).map_err(JsValue::from_str)?;
    if activate {
        send(Message::Sentences(lines));
    }
    Ok(())
}

#[wasm_bindgen]
pub fn captions(english: bool, name: String, data: String) {
    if data.len() <= MAX_BYTES {
        send(Message::Loaded(english, name, data))
    } else {
        send(Message::Error("Choose a subtitle file under 4 MB.".into()))
    }
}

#[wasm_bindgen]
pub fn source_state(message: String) {
    send(Message::Browser(if message.is_empty() {
        Event::Disconnect
    } else {
        Event::Waiting(message)
    }))
}

#[wasm_bindgen]
pub fn observe(id: String, name: String, position: f64, length: f64, rate: f64, media: bool) {
    if !position.is_finite()
        || !length.is_finite()
        || !rate.is_finite()
        || length <= 0.
        || position < 0.
        || id.is_empty()
    {
        return;
    }
    send(Message::Browser(Event::Update {
        id,
        name,
        clock: Clock::new(position as i64, length as i64, rate.max(0.)),
        media,
    }))
}

impl App {
    pub fn refresh_remote(&mut self) {
        if self.remote.track.is_none() {
            return;
        }
        self.waiting = if matches!(self.material, Material::Practice) {
            Some("Open Japanese subtitles for this track".into())
        } else if self.external == Some("Spotify") && self.remote.track != self.remote.bound {
            Some("Open a matching Japanese track".into())
        } else {
            None
        };
    }

    pub fn browser(&mut self, event: Event) {
        match event {
            Event::Disconnect => {
                self.preview(self.position, false);
                self.remote = Remote::default();
            }
            Event::Waiting(s) => {
                self.remote.track = None;
                self.remote.name.clear();
                self.external = Some("Spotify");
                self.waiting = Some(s);
                self.set_clock(Clock::new(0, self.jp.length, 0.));
            }
            Event::Update {
                id,
                name,
                clock,
                media,
            } => {
                self.external = Some(if !media {
                    "Spotify"
                } else if id == "youtube" {
                    "YouTube"
                } else {
                    "File"
                });
                self.remote.track = Some(id);
                self.remote.name = name.chars().take(64).collect();
                self.set_clock(clock);
                self.refresh_remote();
            }
        }
    }
}
