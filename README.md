# JSync

Read Japanese and English subtitles together while listening to music or watching video. JSync follows the playback clock and shows the current line, its translation and the next Japanese line. The desktop app and browser version share a Rust and [Iced](https://iced.rs/) interface.

**Try the demo** using the website link in this repository’s About section. Press play to start the silent practice clock, or tap a word to jump to it. The original lesson includes rōmaji, short definitions and word timings.

## Samples playlist

Open **Samples** in the browser or append `?playlist=samples` to the site URL. Each entry shows its duration and the timing and translations available in this browser. **A walk to the sea** includes six translated lines with word timing. **Suzume** includes a lyric video and timed vocabulary, and supports a private sentence guide.

### Study with Suzume

Choose **Samples** → **Official lyric video** to open [RADWIMPS’ Suzume feat. Toaka](https://www.youtube.com/watch?v=Xs0Lxif1u9E). Press play in the video. Japanese lyrics appear in the video and JSync shows a related word or grammar point below, with kana, rōmaji and an English explanation. Use **EN** to hide or reveal the explanation. Pause or seek in YouTube to review a passage.

Choose **Upload guide** in the playlist or drop a [`.jsync` guide](docs/guides.md) below the player. The reader shows the complete Japanese line, an English translation and each word or phrase with kana, rōmaji and a meaning. Select **Notes** or **Lines** to change views without restarting the video. In **Guide settings and paste**, you can paste a guide, remember it in this browser or remove it.

Four introductory cards lead into 37 notes timed to the changes in the on-screen text. The [lesson data](samples/suzume.tsv) uses frame numbers from the 24 fps lyric video. The first lyric screen begins at 0:37.750. These timings follow whole screens. A word may be sung later in the same screen.

To link directly, append `?sample=suzume` to the site URL. This link and the video button load YouTube’s privacy-enhanced player with autoplay off. **Silent preview** and `?sample=suzume&silent` use a local practice clock without loading YouTube. On desktop, choose **Suzume** from the practice lesson or run `cargo run --locked -- --suzume`.

The repository contains original study notes and timings. The video, music and lyrics remain with their respective rights holders and are excluded from the MIT license.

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
