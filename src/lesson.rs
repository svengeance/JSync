//! Original practice dialogue. Only this fixture supplies word-level cues.
use crate::timing::Track;

pub struct Word(
    pub i64,
    pub &'static str,
    pub &'static str,
    pub &'static str,
);

pub const WORDS: &[&[Word]] = &[
    &[
        Word(0, "海", "umi", "sea"),
        Word(1050, "まで", "made", "as far as"),
        Word(1980, "一緒に", "issho ni", "together"),
        Word(3560, "歩こう", "arukō", "let’s walk"),
    ],
    &[
        Word(0, "もう", "mō", "already"),
        Word(1100, "夕方", "yūgata", "evening"),
        Word(2950, "だね", "da ne", "isn’t it?"),
    ],
    &[
        Word(0, "空が", "sora ga", "the sky"),
        Word(1400, "赤く", "akaku", "red"),
        Word(2820, "なってきた", "natte kita", "has turned"),
    ],
    &[
        Word(0, "あの", "ano", "that"),
        Word(880, "電車に", "densha ni", "train"),
        Word(2500, "乗ろう", "norō", "let’s take"),
    ],
    &[
        Word(0, "駅は", "eki wa", "the station"),
        Word(1480, "すぐ", "sugu", "right"),
        Word(2510, "そこだよ", "soko da yo", "over there"),
    ],
    &[
        Word(0, "じゃあ", "jā", "well then"),
        Word(1500, "急ごう", "isogō", "let’s hurry"),
    ],
];

pub fn tracks() -> (Track, Track) {
    let jp = "[00:00]海まで一緒に歩こう\n[00:06]もう夕方だね\n[00:11]空が赤くなってきた\n[00:16]あの電車に乗ろう\n[00:20]駅はすぐそこだよ\n[00:25]じゃあ、急ごう";
    let en = "[00:00]Let’s walk to the sea together.\n[00:06]It’s evening already, isn’t it?\n[00:11]The sky’s turning red.\n[00:16]Let’s take that train.\n[00:20]The station’s right over there.\n[00:25]Well then, let’s hurry!";
    (Track::parse(jp).unwrap(), Track::parse(en).unwrap())
}
