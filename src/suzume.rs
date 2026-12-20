//! Study notes aligned to the official lyric video, measured at 24 frames/s.
//! One-column rows clear the card and the corresponding sentence.
mod sentences;
use crate::timing::{Cue, Track};
pub use sentences::{Sentence, Sentences};

pub const LENGTH_MS: i64 = 236_380;
pub const TITLE: &str = "Suzume · RADWIMPS feat. Toaka";
pub const GUIDE: &str = include_str!("../samples/suzume.jsync");
const DATA: &str = include_str!("../samples/suzume.tsv");

#[derive(Debug)]
pub struct Card {
    pub kana: &'static str,
    pub romanization: &'static str,
    pub gloss: &'static str,
    pub note: &'static str,
}

pub struct Study {
    // The card index is the cue index, including blanks between sections.
    pub cards: Vec<Option<Card>>,
    pub sentences: Sentences,
    pub show_lines: bool,
}

pub fn lesson() -> (Track, Study) {
    let mut cues = vec![];
    let mut cards = vec![];
    for line in DATA.lines().skip(1) {
        let mut cols = line.split('\t');
        let frame = cols
            .next()
            .unwrap()
            .parse::<i64>()
            .expect("sample frame number");
        let term = cols.next().unwrap_or("");
        let card = (!term.is_empty()).then(|| Card {
            kana: cols.next().expect("kana"),
            romanization: cols.next().expect("romanization"),
            gloss: cols.next().expect("gloss"),
            note: cols.next().expect("usage note"),
        });
        // Round up to the first millisecond inside the new video frame.
        cues.push(Cue {
            at: (frame * 1000 + 23) / 24,
            end: None,
            line: term.into(),
        });
        cards.push(card);
    }
    (
        Track {
            cues,
            length: LENGTH_MS,
        },
        Study {
            cards,
            sentences: Sentences::parse(GUIDE).expect("valid bundled Suzume guide"),
            show_lines: true,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_screen_has_a_reading_and_an_explanation() {
        let (jp, study) = lesson();
        assert!(study.show_lines);
        assert_eq!(jp.cues.len(), study.cards.len());
        assert_eq!(study.cards.iter().flatten().count(), 4 + 37);
        assert!(jp.cues.windows(2).all(|pair| pair[0].at < pair[1].at));
        for (i, c) in jp.cues.iter().enumerate() {
            assert!(c.at < jp.length);
            assert_eq!(study.sentences.at(i).is_some(), study.cards[i].is_some());
            if let Some(card) = &study.cards[i] {
                assert_eq!(jp.index(c.at), Some(i));
                assert!(
                    !card.kana.is_empty()
                        && !card.romanization.is_empty()
                        && !card.gloss.is_empty()
                        && !card.note.is_empty()
                );
            } else {
                assert_eq!(jp.index(c.at), None);
            }
        }
    }

    #[test]
    fn cuts_and_gaps_follow_the_video_edition() {
        let (jp, _) = lesson();
        for (end, start) in [
            (26_334, 37_750),
            (123_084, 129_584),
            (170_125, 184_000),
            (231_000, LENGTH_MS),
        ] {
            assert!(jp.line(end - 1).is_some());
            assert!(jp.line(end).is_none());
            assert!(jp.line(start - 1).is_none());
            if start < LENGTH_MS {
                assert!(jp.line(start).is_some());
            }
        }
        assert_eq!(jp.line(37_750), Some("線"));
        assert_eq!(jp.line(224_625), Some("生きる"));
    }
}
