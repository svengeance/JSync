use super::*;

fn apply(app: &mut App, msg: Message) {
    let _ = app.update(msg);
}

#[test]
fn imports_pair_on_one_clock_and_discards_stale_translation() {
    let mut app = App::practice();
    app.load(false, "lesson.ja.lrc".into(), "[00:01]駅\n[00:02]海");
    assert!(app.en.is_none());
    assert!(matches!(app.material, Material::Imported));
    app.load(
        true,
        "lesson.en.vtt".into(),
        "WEBVTT\n\n00:01.000 --> 00:02.000\nStation\n\n00:02.000 --> 00:03.000\nSea",
    );
    assert_eq!(
        app.en.as_ref().unwrap().line(app.cue_time()),
        Some("Station")
    );
    apply(&mut app, Message::Offset(100));
    apply(&mut app, Message::Step(true));
    assert_eq!(app.position, 1100);
    apply(&mut app, Message::Step(true));
    assert_eq!(app.position, 2100);
    assert_eq!(app.jp.line(app.cue_time()), Some("海"));
    assert_eq!(app.en.as_ref().unwrap().line(app.cue_time()), Some("Sea"));
    apply(&mut app, Message::Step(false));
    assert_eq!(app.position, 1100);
    app.load(false, "new.lrc".into(), "[00:00]朝");
    assert!(app.en.is_none());
    assert_eq!(app.offset, 0);
}

#[test]
fn invalid_import_keeps_previous_lesson_and_clock() {
    let mut app = App::practice();
    let t = app.position;
    app.load(false, "bad.srt".into(), "invalid data");
    assert!(matches!(app.material, Material::Practice) && app.error.is_some());
    assert_eq!(app.position, t);
    apply(&mut app, Message::Reset);
    assert!(app.error.is_none());
}

#[test]
fn demo_words_reconstruct_their_cues_and_fit_before_the_next_line() {
    let (jp, en) = lesson::tracks();
    assert_eq!(lesson::WORDS.len(), jp.cues.len());
    for (i, words) in lesson::WORDS.iter().enumerate() {
        let at = jp.cues[i].at;
        assert_eq!(at, en.cues[i].at);
        assert_eq!(words[0].0, 0);
        assert!(words.windows(2).all(|pair| pair[0].0 < pair[1].0));
        assert_eq!(jp.index(at + words.last().unwrap().0), Some(i));
        assert_eq!(
            words.iter().map(|w| w.1).collect::<String>(),
            jp.cues[i].line.replace('、', "")
        );
    }
}

#[cfg(windows)]
#[test]
fn preview_disconnects_and_ignores_late_session_samples() {
    use windows_media::Observation;
    let mut app = App::practice();
    app.load(
        false,
        "reading.ja.lrc".into(),
        "[00:00.00]start\n[00:20.00]\n[00:40.00]line",
    );
    apply(&mut app, Message::Follow);
    assert!(app.waiting.is_some());
    let paused = Message::Observe(Observation::Matched(Clock::new(40_000, 60_000, 0.)));
    apply(&mut app, paused.clone());
    assert!(app.waiting.is_none());
    apply(&mut app, Message::Seek(500));
    assert_eq!(app.position, 40_000);
    apply(&mut app, Message::Follow);
    apply(&mut app, Message::Seek(30_000));
    apply(&mut app, paused);
    assert_eq!(app.position, 30_000);
    assert!(app.jp.index(app.cue_time()).is_none());
    assert_eq!(app.clock.rate, 0.);
}

#[test]
fn study_uses_a_video_clock_and_local_captions_replace_it() {
    let mut app = App::practice();
    apply(&mut app, Message::Suzume);
    assert_eq!(app.clock.length, suzume::LENGTH_MS);
    assert_eq!(app.clock.rate, 0.);
    apply(&mut app, Message::Seek(37_750));
    assert_eq!(app.jp.line(app.cue_time()), Some("線"));
    apply(&mut app, Message::Offset(100));
    assert!(app.jp.line(app.cue_time()).is_none());
    apply(&mut app, Message::Step(true));
    assert_eq!(app.position, 37_850);
    app.load(false, "test.lrc".into(), "[00:00]朝");
    assert!(matches!(app.material, Material::Imported));
    assert_eq!(app.offset, 0);
}

#[test]
fn loading_a_guide_and_switching_views_keeps_the_player_position() {
    let mut app = App::practice();
    apply(&mut app, Message::Suzume);
    app.external = Some("YouTube");
    app.set_clock(Clock::new(39_000, suzume::LENGTH_MS, 0.));
    app.offset = 100;
    let Material::Study(original) = &app.material else {
        panic!("missing built-in guide")
    };
    let i = app.jp.index(app.cue_time()).unwrap();
    let original_line = original.sentences.at(i).unwrap().japanese.clone();
    let mut file = String::from("JSync/1\tXs0Lxif1u9E");
    for row in include_str!("../../samples/suzume.tsv").lines().skip(1) {
        if let Some((frame, _)) = row.split_once('\t') {
            file.push_str(&format!("\n{frame}\tSea\t海|うみ|umi|sea"));
        }
    }
    app.load(false, "lesson.jsync".into(), &file);
    for expected in [true, false, true] {
        let Material::Study(study) = &app.material else {
            panic!("missing study")
        };
        assert_eq!(study.show_lines, expected);
        assert_eq!(study.sentences.at(i).unwrap().japanese, "海");
        assert_eq!(app.external, Some("YouTube"));
        assert_eq!(app.cue_time(), 38_900);
        apply(&mut app, Message::Lines);
    }
    app.load(false, "suzume.jsync".into(), suzume::GUIDE);
    let Material::Study(study) = &app.material else {
        panic!("missing study")
    };
    assert!(study.show_lines);
    assert_eq!(study.sentences.at(i).unwrap().japanese, original_line);
    assert_eq!(app.external, Some("YouTube"));
    assert_eq!(app.cue_time(), 38_900);
}
