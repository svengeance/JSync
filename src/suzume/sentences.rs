//! A private sentence can span several consecutive screens of the same video.
use std::sync::Arc;

use super::DATA;

const HEADER: &str = "JSync/1\tXs0Lxif1u9E";
const INVALID: &str = "Choose a valid Suzume .jsync lesson with readings and translations.";
const TIMING: &str = "Lesson frames must match the official Suzume video in order.";

#[derive(Debug)]
pub struct Part {
    pub text: String,
    pub kana: String,
    pub romaji: String,
    pub gloss: String,
}

#[derive(Debug)]
pub struct Sentence {
    pub japanese: String,
    pub translation: String,
    pub parts: Vec<Part>,
}

#[derive(Debug, Clone)]
pub struct Sentences(Vec<Option<Arc<Sentence>>>);

fn field(value: Option<&str>) -> Result<String, &'static str> {
    value
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 384 && !s.chars().any(char::is_control))
        .map(str::to_owned)
        .ok_or(INVALID)
}

fn part(value: &str) -> Result<Part, &'static str> {
    let mut fields = value.split('|');
    let result = Part {
        text: field(fields.next())?,
        kana: field(fields.next())?,
        romaji: field(fields.next())?,
        gloss: field(fields.next())?,
    };
    if fields.next().is_some() {
        return Err(INVALID);
    }
    Ok(result)
}

impl Sentences {
    pub fn parse(input: &str) -> Result<Self, &'static str> {
        let mut rows = input.trim_start_matches('\u{feff}').lines();
        if input.len() > 256 * 1024 || rows.next() != Some(HEADER) {
            return Err(INVALID);
        }
        let mut screens = DATA
            .lines()
            .skip(1)
            .enumerate()
            .filter_map(|(index, row)| row.split_once('\t').map(|(frame, _)| (index, frame)));
        let mut lines = vec![None; DATA.lines().count() - 1];
        for row in rows {
            let mut columns = row.split('\t');
            let frames = columns.next().ok_or(INVALID)?;
            let translation = field(columns.next())?;
            let parts = columns.take(17).map(part).collect::<Result<Vec<_>, _>>()?;
            if parts.is_empty() || parts.len() > 16 {
                return Err(INVALID);
            }
            let japanese = parts.iter().map(|p| p.text.as_str()).collect::<String>();
            if japanese.chars().count() > 90 {
                return Err(INVALID);
            }
            let sentence = Arc::new(Sentence {
                japanese,
                translation,
                parts,
            });
            let mut previous = None;
            for frame in frames.split(',') {
                let (i, expected) = screens.next().ok_or(TIMING)?;
                if frame != expected || previous.is_some_and(|prev| prev + 1 != i) {
                    return Err(TIMING);
                }
                lines[i] = Some(Arc::clone(&sentence));
                previous = Some(i);
            }
        }
        if screens.next().is_some() {
            return Err(TIMING);
        }
        Ok(Self(lines))
    }

    pub fn at(&self, index: usize) -> Option<&Sentence> {
        self.0.get(index)?.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> String {
        let mut data = HEADER.to_owned();
        for frame in DATA
            .lines()
            .skip(1)
            .filter_map(|s| s.split_once('\t').map(|p| p.0))
        {
            data.push_str(&format!(
                "\n{frame}\tThe sea is blue.\t海は|うみは|umi wa|sea\t青い|あおい|aoi|blue"
            ));
        }
        data
    }

    #[test]
    fn sentences_span_screens_but_never_instrumental_gaps() {
        let sample = sample();
        let data = sample.replace(
            "906\tThe sea is blue.\t海は|うみは|umi wa|sea\t青い|あおい|aoi|blue\n1053\t",
            "906,1053\t",
        );
        let parsed = Sentences::parse(&data).unwrap();
        assert!(parsed.at(4).is_none());
        assert!(std::ptr::eq(parsed.at(5).unwrap(), parsed.at(6).unwrap()));
        assert_eq!(parsed.at(5).unwrap().japanese, "海は青い");
        assert_eq!(parsed.at(5).unwrap().parts[1].romaji, "aoi");
        let bad = sample.replace(
            "504\tThe sea is blue.\t海は|うみは|umi wa|sea\t青い|あおい|aoi|blue\n906\t",
            "504,906\t",
        );
        assert!(Sentences::parse(&bad).is_err());
    }

    #[test]
    fn malformed_or_mismatched_files_are_rejected() {
        let sample = sample();
        for bad in [
            sample.replace(HEADER, "unrelated"),
            sample.replace("906\t", "900\t"),
            sample.replace("|aoi|", "||"),
            sample.replace("|aoi|", "|"),
            sample.lines().take(10).collect::<Vec<_>>().join("\n"),
        ] {
            assert!(Sentences::parse(&bad).is_err());
        }
    }
}
