use iced::time::Instant;

pub const MAX_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug)]
pub struct Cue {
    pub at: i64,
    pub(crate) end: Option<i64>,
    pub line: String,
}

#[derive(Debug)]
pub struct Track {
    pub cues: Vec<Cue>,
    pub length: i64,
}

fn stamp(s: &str) -> Option<i64> {
    let digits = |v: &str| {
        v.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| v.parse::<i64>().ok())
            .flatten()
    };
    let (whole, frac) = s.split_once(['.', ',']).unwrap_or((s, ""));
    let mut components = whole.rsplit(':');
    let sec = digits(components.next()?)?;
    let min = digits(components.next()?)?;
    let hours = components.next().map_or(Some(0), digits)?;
    if sec >= 60 || min > 9999 || hours > 999 || components.next().is_some() || frac.len() > 3 {
        return None;
    }
    let ms = if frac.is_empty() {
        0
    } else {
        digits(frac)? * 10i64.pow(3 - frac.len() as u32)
    };
    Some((hours * 3600 + min * 60 + sec) * 1000 + ms)
}

fn clean(line: &str) -> String {
    let mut tag = false;
    line.chars()
        .filter(|&c| match c {
            '<' => {
                tag = true;
                false
            }
            '>' if tag => {
                tag = false;
                false
            }
            _ => !tag,
        })
        .collect::<String>()
        .trim()
        .to_owned()
}

impl Track {
    pub fn parse(input: &str) -> Result<Self, &'static str> {
        if input.len() > MAX_BYTES {
            return Err("Choose a subtitle file under 4 MB.");
        }
        let text = input
            .trim_start_matches('\u{feff}')
            .replace("\r\n", "\n")
            .replace('\r', "\n");
        let mut cues = Vec::new();
        if text.lines().any(|line| line.contains(" --> ")) {
            for block in text.split("\n\n") {
                let mut lines = block.lines();
                let Some((a, b)) = lines.find_map(|l| l.split_once(" --> ")) else {
                    continue;
                };
                let (Some(at), Some(end)) =
                    (stamp(a.trim()), b.split_whitespace().next().and_then(stamp))
                else {
                    continue;
                };
                if end > at {
                    let line = clean(&lines.collect::<Vec<_>>().join(" "));
                    cues.push(Cue {
                        at,
                        end: Some(end),
                        line,
                    });
                }
            }
        } else {
            let mut offset = 0;
            let mut expanded = 0;
            for mut line in text.lines().map(str::trim) {
                let mut starts = Vec::new();
                while let Some((tag, rest)) = line.strip_prefix('[').and_then(|s| s.split_once(']'))
                {
                    if let Some(n) = tag
                        .strip_prefix("offset:")
                        .and_then(|v| v.trim().parse::<i32>().ok())
                    {
                        offset = i64::from(n);
                    } else if let Some(at) = stamp(tag) {
                        starts.push(at)
                    } else {
                        break;
                    }
                    line = rest.trim_start();
                }
                if starts.is_empty() {
                    continue;
                }
                let line = clean(line);
                expanded += (line.len() + 32).saturating_mul(starts.len());
                if expanded > MAX_BYTES * 3 {
                    return Err("Too many repeated timestamps.");
                }
                for at in starts {
                    cues.push(Cue {
                        at,
                        end: None,
                        line: line.clone(),
                    })
                }
            }
            // LRC's positive file offset advances lines. The UI's delay does the reverse.
            for cue in &mut cues {
                cue.at -= offset
            }
        }
        cues.sort_by_key(|c| c.at);
        if !cues.iter().any(|c| !c.line.is_empty()) {
            return Err("No timed text found. Try a UTF-8 LRC, SRT or VTT file.");
        }
        let length = cues
            .iter()
            .map(|c| c.end.unwrap_or(c.at + 5000))
            .max()
            .unwrap()
            .max(1000);
        Ok(Self { cues, length })
    }

    pub fn index(&self, t: i64) -> Option<usize> {
        let i = self.cues.partition_point(|c| c.at <= t).checked_sub(1)?;
        let c = &self.cues[i];
        (!c.line.is_empty() && c.end.is_none_or(|end| t < end)).then_some(i)
    }

    pub fn line(&self, t: i64) -> Option<&str> {
        self.index(t).map(|i| self.cues[i].line.as_str())
    }

    pub fn adjacent(&self, t: i64, forward: bool) -> Option<&Cue> {
        if forward {
            let next = self.cues.partition_point(|c| c.at <= t);
            self.cues[next..].iter().find(|c| !c.line.is_empty())
        } else {
            let end = self
                .index(t)
                .unwrap_or_else(|| self.cues.partition_point(|c| c.at <= t));
            self.cues[..end].iter().rev().find(|c| !c.line.is_empty())
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Clock {
    pub start: Instant,
    pub position: i64,
    pub length: i64,
    pub rate: f64,
}

impl Clock {
    pub fn new(position: i64, length: i64, rate: f64) -> Self {
        Self {
            start: Instant::now(),
            position,
            length,
            rate,
        }
    }
    pub fn at(&self, now: Instant) -> i64 {
        let elapsed = now.saturating_duration_since(self.start).as_secs_f64();
        self.position
            .saturating_add((elapsed * 1000. * self.rate).round() as i64)
            .clamp(0, self.length)
    }
}

pub fn time(t: i64) -> String {
    format!("{}:{:02}", t.max(0) / 60_000, t.max(0) / 1000 % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn multiple_times_clear_and_delay() {
        let track =
            Track::parse("\u{feff}[ar:someone]\n[00:04.2][00:01.02]朝\n[00:02.080]\n[offset:+20]")
                .unwrap();
        assert_eq!(track.index(999), None);
        assert_eq!(track.index(1000), Some(0));
        assert_eq!(track.index(2100 - 100), Some(0));
        assert_eq!(track.index(2060), None);
        assert_eq!(track.adjacent(1500, true).unwrap().at, 4180);
        assert_eq!(track.adjacent(4180, false).unwrap().at, 1000);
    }

    #[test]
    fn independent_subtitle_end_times() {
        let ja = Track::parse("1\r\n00:00:01,003 --> 00:00:04,000\r\n<i>海</i>\r\nへ\r\n\r\n2\r\n00:00:07,000 --> 00:00:08,000\r\n山").unwrap();
        let en =
            Track::parse("WEBVTT\n\n00:01.500 --> 00:03.000 align:center\nTo the sea").unwrap();
        assert_eq!(ja.line(1003), Some("海 へ"));
        assert_eq!(en.line(1003), None);
        assert_eq!(en.line(2000), Some("To the sea"));
        assert_eq!(en.line(3000), None);
        assert_eq!(ja.line(4000), None);
        assert_eq!(ja.length, 8000);
    }

    #[test]
    fn rejects_invalid_files() {
        for s in [
            "[00:01]",
            "[01:60]abc",
            "not timed",
            "[9999999999999999:01]bad",
            "01:02 --> 01:00\nx",
        ] {
            assert!(Track::parse(s).is_err())
        }
    }

    #[test]
    fn anchored_clock_stays_on_time() {
        use std::time::Duration;
        let mut c = Clock::new(2000, 6000, 1.5);
        assert_eq!(c.at(c.start + Duration::from_millis(500)), 2750);
        assert_eq!(c.at(c.start + Duration::from_secs(6)), 6000);
        c.rate = 0.;
        assert_eq!(c.at(c.start + Duration::from_secs(60)), 2000);
    }

    #[test]
    fn empty_cues_clear_until_the_next_line() {
        let track = Track::parse("[00:01]朝\n[00:03.75]\n[00:06]夜").unwrap();
        assert_eq!(track.line(3749), Some("朝"));
        assert_eq!(track.line(3750), None);
        assert_eq!(track.line(5999), None);
        assert_eq!(track.line(6000), Some("夜"));
    }
}
