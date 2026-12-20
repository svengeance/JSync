# JSync

Read Japanese and English subtitles together while listening to music or watching video. JSync follows the playback clock and shows the current line, its translation and the next Japanese line. The desktop app and browser version share a Rust and [Iced](https://iced.rs/) interface.

**Open the website** using the link in this repository’s About section. The Samples playlist opens first. Select **Read guide** to see Suzume’s Japanese lyrics and English translations, or **Watch with guide** to follow the official lyric video. No sign-in or file is needed.

## Samples playlist

**A walk to the sea** is an original, silent dialogue with six translated lines. Start the practice clock or tap a word to jump to it.

**Suzume** pairs [RADWIMPS’ official video](https://www.youtube.com/watch?v=Xs0Lxif1u9E) with a timed study guide. Each Japanese line has an English translation. Expand a line to see kana, rōmaji and the meaning of each phrase. **Download .jsync** saves the assembled guide for local use.

Use the YouTube controls to play, pause or seek. The panel below the video follows the player. Select **Notes** to see vocabulary and grammar tips, **Lines** to resume the full guide, and **EN** to hide or show English. **Silent preview** uses a practice clock without opening YouTube.

The [bundled guide](samples/suzume.jsync) pairs Japanese text sourced from [LRCLIB record 23016204](https://lrclib.net/api/get/23016204) with translations, readings and phrase meanings. Both the desktop and web builds include the same snapshot. Reading and silent practice make no requests to LRCLIB. The guide follows [changes in the video text](samples/suzume.tsv) at 24 frames per second. The first verse starts at 0:37.750. Timing follows each screen, so a word can be sung later in the same screen.

On desktop, run `cargo run --locked -- --suzume` to open the built-in guide. To use a [custom guide](docs/guides.md), pass its path in place of `--suzume` or choose **Use a different guide** in the browser.

| Link suffix | Opens |
| --- | --- |
| `?guide=suzume` | Full bilingual guide |
| `?sample=suzume` | Official lyric video and synced guide, autoplay off |
| `?sample=suzume&silent` | Silent practice with the guide |
| `?playlist=samples` | Both lessons |

The repository contains study materials and timings. The video, music and lyrics remain with their respective rights holders and are excluded from the MIT license.

## Read your own captions

1. Choose **Open JP** to load Japanese timed text. Choose **+ English** to add a translation. In a narrow browser window, use **Sources** → **Import timed text**.
2. Use the timeline to practice silently or connect a playback source. Each language follows its own timestamps, so the files can have different line counts.
3. Use **−** if captions appear late or **+** if they appear early. Each step adjusts the timing by 100 ms. Select the offset to reset it.

JSync reads UTF-8 LRC, SRT and WebVTT files up to 4 MiB each. It uses line timing for imported files. Supply your own translations. Loading a new Japanese track clears the previous translation.

| Platform | Playback options |
| --- | --- |
| Desktop and mobile browsers | Open local video or audio under **Sources**, use the silent clock, or connect Spotify |
| Windows | Use **Follow player** with a compatible Windows media session, or practice silently |
| macOS and Linux | Practice with the silent clock or use the browser version for local media |

The desktop panel can stay **On top** of another window. Shorten it to hide the artwork and leave room for a video. A browser tab cannot directly read the playback clock of an unrelated streaming tab.

## Run locally

Install [stable Rust](https://rustup.rs/) and a native linker. From the repository root, run

```sh
cargo run --locked
```

To open a pair of caption files at launch, pass their paths after `--`.

```sh
cargo run --locked -- lesson.ja.srt lesson.en.vtt
```

For browser builds, development checks and deployment, see [Contributing](CONTRIBUTING.md).

## Privacy and Spotify

Imported media and subtitles stay on the device. The reader keeps them in memory for the session. If you enable **Remember this guide**, the browser stores the guide in this site's local storage until you remove it or clear site data. Other pages on the same origin can access this storage. The example lesson needs no sign-in.

Spotify is optional and requires a public Client ID. The browser uses read-only authorization to check the current song and position. It does not obtain lyrics or control playback. See [Spotify setup](docs/spotify.md) for configuration, timing limitations and platform policies.

## License

JSync is available under the [MIT License](LICENSE). [Zen Kaku Gothic New](assets/OFL.txt) and [Fira Sans](assets/FiraSans-OFL.txt) have their own SIL Open Font Licenses.
