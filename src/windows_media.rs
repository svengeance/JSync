//! Read-only Windows media session adapter. No player commands or audio access.
use crate::timing::Clock;
use iced::futures::{SinkExt, Stream};
use std::time::{Duration, SystemTime};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::core::Result;

#[derive(Debug, Clone, Copy)]
pub enum Observation {
    Waiting(&'static str),
    Matched(Clock),
}

fn corrected_position(position: i64, updated: i64, now: i64, rate: f64, length: i64) -> i64 {
    let delta = if updated > 0 {
        now.saturating_sub(updated).max(0)
    } else {
        0
    };
    position
        .saturating_add((delta as f64 * rate) as i64)
        .clamp(0, length)
}

#[derive(Default)]
struct Selection {
    // Preserve the first title in memory only, so changing tabs or episodes
    // cannot put the last file's captions over a different program.
    bound: Option<(String, String, i64)>,
}

impl Selection {
    fn accepts(&mut self, app: String, title: String, length: i64) -> bool {
        if title.trim().is_empty() || app.is_empty() {
            return false;
        }
        if let Some((id, name, duration)) = &self.bound {
            *id == app && *name == title && duration.abs_diff(length) < 2000
        } else {
            self.bound = Some((app, title, length));
            true
        }
    }
}

async fn read(manager: &Manager, selection: &mut Selection) -> Result<Observation> {
    let Ok(session) = manager.GetCurrentSession() else {
        return Ok(Observation::Waiting("Waiting for a Windows media session"));
    };
    let meta = session.TryGetMediaPropertiesAsync()?.await?;
    let timeline = session.GetTimelineProperties()?;
    let length = timeline.EndTime()?.Duration / 10_000;
    if length <= 0 {
        return Ok(Observation::Waiting("Waiting for track timing"));
    }
    let title = meta.Title()?.to_string();
    if !selection.accepts(session.SourceAppUserModelId()?.to_string(), title, length) {
        return Ok(Observation::Waiting("Player changed or title unavailable"));
    }
    let info = session.GetPlaybackInfo()?;
    let rate = if info.PlaybackStatus()? == Status::Playing {
        info.PlaybackRate()
            .and_then(|rate| rate.Value())
            .ok()
            .filter(|n| n.is_finite() && *n > 0.)
            .unwrap_or(1.)
    } else {
        0.
    };
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;
    let updated = timeline.LastUpdatedTime()?.UniversalTime / 10_000 - 11_644_473_600_000;
    let position = corrected_position(
        timeline.Position()?.Duration / 10_000,
        updated,
        now,
        rate,
        length,
    );
    Ok(Observation::Matched(Clock::new(position, length, rate)))
}

async fn observe(manager: &mut Option<Manager>, selection: &mut Selection) -> Result<Observation> {
    if manager.is_none() {
        *manager = Some(Manager::RequestAsync()?.await?)
    }
    read(manager.as_ref().unwrap(), selection).await
}

pub fn listen() -> impl Stream<Item = Observation> {
    let mut selection = Selection::default();
    iced::stream::channel(1, async move |mut output| {
        let mut manager = None;
        let mut previous = None;
        loop {
            let sample = observe(&mut manager, &mut selection)
                .await
                .unwrap_or_else(|_| {
                    manager = None;
                    Observation::Waiting("Windows media timing unavailable")
                });
            let (key, interval) = match sample {
                Observation::Waiting(reason) => ((reason, 0), 2000),
                Observation::Matched(c) if c.rate == 0. => (("paused", c.position), 1000),
                Observation::Matched(c) => (("playing", c.position), 750),
            };
            if (previous != Some(key) || key.0 == "playing") && output.send(sample).await.is_err() {
                break;
            }
            previous = Some(key);
            smol::Timer::after(Duration::from_millis(interval)).await;
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_changed_episode_or_player_hides_the_old_captions() {
        let mut s = Selection::default();
        assert!(!s.accepts("Browser".into(), String::new(), 100_000));
        assert!(s.accepts("Browser".into(), "Episode 1".into(), 100_000));
        assert!(!s.accepts("Browser".into(), "Episode 2".into(), 100_000));
        assert!(!s.accepts("Other".into(), "Episode 1".into(), 100_000));
        assert!(!s.accepts("Browser".into(), "Episode 1".into(), 108_000));
        assert!(s.accepts("Browser".into(), "Episode 1".into(), 100_100));
    }
    #[test]
    fn playing_paused_seek_and_clock_skew() {
        assert_eq!(corrected_position(200, 1000, 1200, 1.5, 8000), 500);
        assert_eq!(corrected_position(200, 1000, 1200, 0., 8000), 200);
        assert_eq!(corrected_position(100, 1200, 1100, 1., 8000), 100);
        assert_eq!(corrected_position(100, 0, 10000, 1., 8000), 100);
        assert_eq!(corrected_position(7999, 1000, 1200, 1., 8000), 8000);
    }
}
