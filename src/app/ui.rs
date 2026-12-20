use super::{App, Material, Message};
use crate::{art::Art, lesson, timing::time};
use iced::widget::{
    Space, button, canvas, column, container, progress_bar, responsive, row, slider, stack, text,
};
use iced::{Border, Center, Color, Element, Fill, Font, Right, Size, color};

const BG: Color = color!(0x151620);
const PANEL: Color = color!(0x252735);
const MUTED: Color = color!(0xa7acc4);
const FG: Color = color!(0xf6f3f3);
const ACCENT: Color = color!(0xffa58b);
const JA: Font = Font::with_name("Zen Kaku Gothic New");
type View<'a> = Element<'a, Message>;

fn chip(label: &str, msg: Message, on: bool) -> View<'_> {
    button(text(label).size(14))
        .padding([9, 12])
        .on_press(msg)
        .style(move |_, status| button::Style {
            background: Some(
                if status == button::Status::Hovered {
                    color!(0x424253)
                } else if on {
                    color!(0x493032)
                } else {
                    PANEL
                }
                .into(),
            ),
            border: Border::default().rounded(10),
            text_color: if on { ACCENT } else { FG },
            ..Default::default()
        })
        .into()
}

fn control(art: Art, msg: Message, main: bool) -> View<'static> {
    button(canvas(art).width(20).height(20))
        .on_press(msg)
        .padding(if main { 14 } else { 10 })
        .style(move |_, s| {
            let hover = s == button::Status::Hovered;
            button::Style {
                background: Some(
                    match (main, hover) {
                        (true, true) => color!(0xffc1a3),
                        (true, false) => ACCENT,
                        (false, true) => PANEL,
                        _ => Color::TRANSPARENT,
                    }
                    .into(),
                ),
                border: Border::default().rounded(32),
                ..Default::default()
            }
        })
        .into()
}

impl App {
    pub fn view(&self) -> View<'_> {
        responsive(|size| self.layout(size)).into()
    }

    fn header(&self, narrow: bool) -> View<'_> {
        let brand = row![
            canvas(Art::Book).width(26).height(26),
            text("JSync").size(23).color(FG)
        ]
        .spacing(9)
        .align_y(Center);
        let mut tools = row![].spacing(6);
        #[cfg(target_arch = "wasm32")]
        {
            tools = tools.push(chip(
                "Samples",
                Message::Samples,
                matches!(self.material, Material::Study(_)),
            ));
        }
        if !narrow || !cfg!(target_arch = "wasm32") {
            tools = tools.push(chip(
                if narrow { "JP" } else { "Open JP" },
                Message::Open(false),
                false,
            ));
        }
        if let Material::Study(study) = &self.material {
            tools = tools.push(chip(
                match (&study.sentences, study.show_lines) {
                    (None, _) if narrow => "Guide",
                    (None, _) => "Open guide",
                    (_, true) => "Notes",
                    (_, false) => "Lines",
                },
                Message::Lines,
                study.show_lines,
            ));
        } else if !narrow || !cfg!(target_arch = "wasm32") {
            tools = tools.push(chip(
                if narrow { "+ EN" } else { "+ English" },
                Message::Open(true),
                false,
            ));
        }
        #[cfg(target_arch = "wasm32")]
        let tools = tools.push(chip("Sources", Message::Sources, self.external.is_some()));
        #[cfg(not(target_arch = "wasm32"))]
        let tools = tools.push(chip(
            if narrow { "Pin" } else { "On top" },
            Message::Pin,
            self.pinned,
        ));
        row![brand, Space::new().width(Fill), tools]
            .align_y(Center)
            .into()
    }

    fn banner(&self, height: f32, narrow: bool) -> View<'_> {
        let source = match self.external {
            Some("File") => "LOCAL MEDIA",
            Some("YouTube") => "YOUTUBE  /  OFFICIAL LYRIC VIDEO",
            Some("Player") => "WINDOWS PLAYER",
            Some(_) => "SPOTIFY",
            None if matches!(self.material, Material::Practice) => "PRACTICE  /  01",
            None if matches!(self.material, Material::Study(_)) => "SUZUME  /  SILENT PREVIEW",
            _ => "SILENT PREVIEW",
        };
        let title = &self.title;
        #[cfg(target_arch = "wasm32")]
        let title = if !self.remote.name.is_empty() {
            &self.remote.name
        } else {
            title
        };
        let max = if narrow { 21 } else { 49 };
        let mut label: String = title.chars().take(max).collect();
        if title.chars().count() > max {
            label.push('…');
        }
        let caption = container(
            column![
                text(source).size(12).color(ACCENT),
                text(label).size(if narrow { 19 } else { 24 }).color(FG)
            ]
            .spacing(5),
        )
        .padding([0, if narrow { 15 } else { 25 }])
        .center_y(height)
        .width(Fill);
        if height < 75. {
            return caption.into();
        }
        container(stack![
            canvas(Art::Coast).width(Fill).height(height),
            caption
        ])
        .style(|_| container::Style {
            border: Border::default().rounded(12),
            ..Default::default()
        })
        .clip(true)
        .into()
    }

    fn words(&self, i: usize, width: f32, short: bool) -> View<'_> {
        let t = self.cue_time() - self.jp.cues[i].at;
        let words = lesson::WORDS[i];
        let active = words.partition_point(|w| w.0 <= t).saturating_sub(1);
        let mobile = width < 550.;
        let jp = if mobile {
            (width / 17.).clamp(16., 28.)
        } else if short {
            28.
        } else {
            39.
        };
        let mut line = row![].spacing(if mobile { 2 } else { 10 }).align_y(Center);
        for (n, word) in words.iter().enumerate() {
            let lit = n == active;
            let tone = if lit { ACCENT } else { MUTED };
            let mut item = column![
                text(word.2).size(if mobile { 12 } else { 16 }).color(tone),
                text(word.1)
                    .font(JA)
                    .size(jp)
                    .color(if lit { ACCENT } else { FG })
            ]
            .spacing(3)
            .align_x(Center);
            if self.english && !short {
                item = item.push(text(word.3).size(if mobile { 12 } else { 15 }).color(tone))
            }
            line = line.push(
                button(item)
                    .padding([if short { 4 } else { 10 }, if mobile { 6 } else { 15 }])
                    .on_press(Message::Seek(self.jp.cues[i].at + word.0 + self.offset))
                    .style(move |_, status| button::Style {
                        background: Some(
                            if lit {
                                color!(0x412d32)
                            } else if status == button::Status::Hovered {
                                PANEL
                            } else {
                                Color::TRANSPARENT
                            }
                            .into(),
                        ),
                        border: Border {
                            color: if lit {
                                color!(0xb87163)
                            } else {
                                Color::TRANSPARENT
                            },
                            width: 1.,
                            radius: 12.into(),
                        },
                        ..Default::default()
                    }),
            );
        }
        line.into()
    }

    fn sentence<'a>(&self, line: &'a crate::suzume::Sentence, size: Size) -> View<'a> {
        let compact = size.width < 720. || size.height < 340.;
        let mut parts = row![].spacing(if compact { 5 } else { 10 });
        for part in &line.parts {
            let mut chunk = column![
                text(&part.kana)
                    .font(JA)
                    .size(if compact { 12 } else { 15 })
                    .color(ACCENT),
                text(&part.text)
                    .font(JA)
                    .size(if compact { 18 } else { 24 })
                    .color(FG),
                text(&part.romaji)
                    .size(if compact { 12 } else { 15 })
                    .color(MUTED),
            ]
            .align_x(Center);
            if self.english {
                chunk = chunk.push(
                    text(&part.gloss)
                        .size(if compact { 13 } else { 16 })
                        .color(FG)
                        .center(),
                );
            }
            parts = parts.push(
                container(chunk)
                    .padding(if compact { [3, 5] } else { [6, 12] })
                    .style(|_| container::Style {
                        background: Some(PANEL.into()),
                        border: Border::default().rounded(9),
                        ..Default::default()
                    }),
            );
        }
        let mut content = column![
            text(&line.japanese)
                .font(JA)
                .center()
                .size(if compact { 20 } else { 28 })
                .color(FG)
        ]
        .width(Fill)
        .spacing(if compact { 5 } else { 10 })
        .align_x(Center);
        if self.english {
            content = content.push(
                text(&line.translation)
                    .size(if compact { 16 } else { 19 })
                    .center()
                    .color(ACCENT),
            );
        }
        content = content.push(parts.wrap().align_x(Center));
        container(iced::widget::scrollable(content))
            .center(Fill)
            .into()
    }

    fn reader(&self, size: Size, short: bool) -> View<'_> {
        let t = self.cue_time();
        let waiting = self.error.as_ref().or(self.waiting.as_ref());
        let current = self.jp.index(t);
        let narrow = size.width < 560.;
        let mut reader = column![]
            .align_x(Center)
            .spacing(if short { 5 } else { 14 });
        if let Some(status) = waiting {
            reader = reader.push(
                text(status.as_str())
                    .size(if narrow { 18 } else { 23 })
                    .center()
                    .color(ACCENT),
            );
            if !short && self.error.is_none() {
                reader = reader.push(
                    text(if self.external == Some("Player") {
                        "Make the video active, then choose Preview and Follow player to reconnect."
                    } else if status.starts_with("Open ") {
                        "Choose a timed LRC, SRT or VTT file."
                    } else {
                        "Check your connection under Sources."
                    })
                    .center()
                    .color(MUTED)
                    .size(15),
                );
            }
        } else {
            if let Some(i) = current {
                if let Material::Study(study) = &self.material {
                    if study.show_lines
                        && let Some(line) = study.sentences.as_ref().and_then(|lines| lines.at(i))
                    {
                        return self.sentence(line, size);
                    }
                    if let Some(card) = &study.cards[i] {
                        let readings = row![
                            text(card.kana)
                                .font(JA)
                                .size(if narrow { 15 } else { 17 })
                                .color(ACCENT),
                            text(card.romanization)
                                .size(if narrow { 15 } else { 17 })
                                .color(MUTED)
                        ]
                        .spacing(12)
                        .align_y(Center);
                        let mut focus = column![
                            readings,
                            text(self.jp.cues[i].line.as_str())
                                .font(JA)
                                .size(if short {
                                    26
                                } else if narrow {
                                    34
                                } else {
                                    40
                                })
                                .color(FG)
                        ]
                        .align_x(Center)
                        .spacing(if short { 1 } else { 4 });
                        if self.english {
                            focus = focus
                                .push(
                                    text(card.gloss)
                                        .size(if short { 16 } else { 20 })
                                        .color(ACCENT),
                                )
                                .push(
                                    text(card.note)
                                        .shaping(iced::widget::text::Shaping::Advanced)
                                        .center()
                                        .size(if narrow || short { 14 } else { 17 })
                                        .color(FG),
                                );
                        }
                        if !cfg!(target_arch = "wasm32")
                            && study.sentences.is_none()
                            && self.external != Some("YouTube")
                            && size.height > 335.
                        {
                            focus = focus.push(
                                text(if size.width < 720. {
                                    "Guide opens a .jsync file with full sentences"
                                } else {
                                    "For full sentences, choose Open guide and select a .jsync file"
                                })
                                .size(13)
                                .color(MUTED)
                                .center(),
                            );
                        }
                        reader = reader.push(focus);
                    }
                } else if matches!(self.material, Material::Practice) {
                    reader = reader.push(self.words(i, size.width, short))
                } else {
                    let line = &self.jp.cues[i].line;
                    let length = line.chars().count().max(1) as f32;
                    let limit = if short {
                        27.
                    } else if narrow {
                        30.
                    } else {
                        40.
                    };
                    let font_size =
                        ((size.width - 50.) / length).clamp(if narrow { 18. } else { 22. }, limit);
                    reader = reader.push(
                        text(line.as_str())
                            .font(JA)
                            .size(font_size)
                            .color(FG)
                            .center(),
                    );
                }
            } else {
                reader = reader.push(
                    text(if matches!(self.material, Material::Study(_)) {
                        "Instrumental"
                    } else {
                        "…"
                    })
                    .color(MUTED)
                    .size(22),
                )
            }
            if self.english
                && let Some(line) = self.en.as_ref().and_then(|track| track.line(t))
            {
                reader = reader.push(
                    text(line)
                        .size(if narrow || short { 17 } else { 22 })
                        .center()
                        .color(FG),
                )
            }
            if !short
                && (!matches!(self.material, Material::Study(_)) || size.height > 560.)
                && let Some(next) = self.jp.adjacent(t, true)
            {
                let preview = row![
                    text("NEXT").size(11).color(ACCENT),
                    text(next.line.as_str())
                        .size(if narrow { 15 } else { 17 })
                        .font(JA)
                        .color(MUTED)
                        .center()
                ]
                .align_y(Center)
                .spacing(10);
                reader = reader.push(container(preview).padding([4, 0]));
            }
        }
        container(reader).center(Fill).clip(true).into()
    }

    fn timeline(&self) -> View<'_> {
        let length = self.clock.length as f32;
        let position = self.position as f32;
        let bar: View<'_> = if self.external.is_some() {
            progress_bar(0.0..=length, position)
                .length(Fill)
                .girth(4)
                .style(|_| progress_bar::Style {
                    background: PANEL.into(),
                    bar: ACCENT.into(),
                    border: Border::default().rounded(2),
                })
                .into()
        } else {
            slider(0.0..=length, position, |s| Message::Seek(s as i64))
                .step(1_f32)
                .height(26)
                .style(|theme, status| {
                    let mut s = slider::default(theme, status).with_circular_handle(6.);
                    s.rail.backgrounds = (ACCENT.into(), color!(0x393b4d).into());
                    s.handle.background = ACCENT.into();
                    s.handle.border_width = 0.;
                    s
                })
                .into()
        };
        row![
            text(time(self.position)).size(14).color(MUTED),
            bar,
            text(time(self.clock.length)).size(14).color(MUTED)
        ]
        .spacing(13)
        .align_y(Center)
        .into()
    }

    fn controls(&self, narrow: bool) -> View<'_> {
        let nudge = row![
            chip("−", Message::Offset(-100), false),
            chip_value(self.offset),
            chip("+", Message::Offset(100), false)
        ]
        .spacing(4)
        .align_y(Center);
        let middle: View<'_> = if let Some(src) = self.external {
            let status = if self.waiting.is_some() {
                "Waiting"
            } else if self.clock.rate > 0. {
                "Playing"
            } else {
                "Paused"
            };
            text(format!("{src}  /  {status}"))
                .color(color!(0x98d7c4))
                .size(15)
                .into()
        } else {
            row![
                control(Art::Prev, Message::Step(false), false),
                control(
                    if self.clock.rate > 0. {
                        Art::Pause
                    } else {
                        Art::Play
                    },
                    Message::Play,
                    true
                ),
                control(Art::Next, Message::Step(true), false)
            ]
            .spacing(12)
            .align_y(Center)
            .into()
        };
        let mut options = row![].spacing(6);
        if self.en.is_some() || matches!(self.material, Material::Study(_)) {
            options = options.push(chip("EN", Message::English, self.english))
        }
        #[cfg(windows)]
        if !matches!(self.material, Material::Practice) {
            options = options.push(chip(
                if self.external.is_some() {
                    "Preview"
                } else if narrow {
                    "Player"
                } else {
                    "Follow player"
                },
                Message::Follow,
                self.external.is_some(),
            ));
        }
        #[cfg(not(target_arch = "wasm32"))]
        if matches!(self.material, Material::Practice) {
            options = options.push(chip("Suzume", Message::Suzume, false));
        }
        if !matches!(self.material, Material::Practice)
            && (!cfg!(windows) || !narrow || matches!(self.material, Material::Study(_)))
        {
            options = options.push(chip("Demo", Message::Lesson, false));
        }
        if narrow {
            column![
                middle,
                row![nudge, Space::new().width(Fill), options].align_y(Center)
            ]
            .align_x(Center)
            .spacing(12)
            .into()
        } else {
            row![
                container(nudge).width(Fill),
                middle,
                container(options).width(Fill).align_x(Right)
            ]
            .align_y(Center)
            .into()
        }
    }

    fn layout(&self, size: Size) -> View<'_> {
        let narrow = size.width < 720.;
        let short = size.height < if narrow { 465. } else { 390. };
        let pad = if narrow { 12 } else { 24 };
        let mut body = column![self.header(narrow)].spacing(if short { 5 } else { 13 });
        let lines = matches!(&self.material, Material::Study(study) if study.show_lines);
        if !short && !lines && !(self.external == Some("YouTube") && size.height < 540.) {
            let h = if matches!(self.external, Some("File" | "YouTube")) {
                56.
            } else {
                ((size.height - if narrow { 430. } else { 370. }) * 0.78).clamp(76., 238.)
            };
            body = body.push(self.banner(h, narrow));
        }
        body = body
            .push(self.reader(size, short))
            .push(self.timeline())
            .push(self.controls(narrow));
        container(
            container(body)
                .max_width(1120)
                .padding([if short { 6 } else { 16 }, pad]),
        )
        .center(Fill)
        .style(|_| container::Style {
            background: Some(BG.into()),
            ..Default::default()
        })
        .into()
    }
}

fn chip_value(offset: i64) -> View<'static> {
    button(
        text(if offset == 0 {
            "0 ms".into()
        } else {
            format!("{offset:+} ms")
        })
        .size(14)
        .center()
        .width(68),
    )
    .padding([9, 2])
    .style(move |_, _| button::Style {
        text_color: if offset == 0 { MUTED } else { ACCENT },
        ..Default::default()
    })
    .on_press(Message::Reset)
    .into()
}
