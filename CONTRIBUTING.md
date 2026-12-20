# Contributing to JSync

Use stable Rust with rustfmt and Clippy. Browser development also needs Node.js 24 and the WebAssembly target. The application tracks `Cargo.lock`. Keep dependency changes focused and include the updated lockfile.

## Project layout

| Path | Responsibility |
| --- | --- |
| `src/timing.rs` | Timed text parsing, cue lookup and the playback clock |
| `src/app.rs` and `src/app/` | Shared Iced state, user interface, tests and browser messages |
| `src/art.rs` and `src/lesson.rs` | Original illustration and lesson |
| `src/suzume.rs` and `samples/` | Study cards, frame timing, bundled sentence guide and lesson checks |
| `src/windows_media.rs` | Read-only Windows media session adapter |
| `web/` | Browser entry point, local media, YouTube clock and Spotify authorization |
| `tests/` | Browser integration logic tested with simulated responses |
| `tools/` | Static build and loopback preview server |

## Desktop checks

```sh
rustup component add rustfmt clippy
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --locked --release
```

Use synthetic captions for tests. Include a regression test for timing or parsing changes. Keep personal media, tokens, environment files and generated builds out of patches.

## Web development

The build script checks the wasm-bindgen CLI version against the lockfile. Use a matching CLI on your PATH or set `WASM_BINDGEN` to the executable.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo clippy --locked --target wasm32-unknown-unknown -- -D warnings
node --test tests/*.test.mjs
node tools/build-web.mjs
node tools/serve.mjs
```

Open [the local preview](http://127.0.0.1:8765/). The server listens on loopback and serves the application files from `dist/web/`. Rebuild after changing the Rust or browser sources and reload the page. Test wide, short and phone-sized layouts. Verify the preview clock, line navigation, language toggle and caption delay.

For the Suzume lesson, record the first visible frame of each screen at 24 fps, starting from frame zero. Use a frame number alone to clear the card. Keep the first four introductory cards separate from the lyric screens. Verify paused seeks and speed changes using the player clock.

Both builds embed `samples/suzume.jsync`. Update this snapshot in the [sentence guide format](docs/guides.md) and check its frames against `samples/suzume.tsv`. Keep recordings, raw API responses and personal guides out of the repository.

When upgrading wasm-bindgen, update the Rust dependency, lockfile, CLI version, release checksum in the workflow and installation command together.

## Publishing

[The workflow](.github/workflows/ci.yml) checks the desktop targets on Windows, macOS and Linux and builds the browser package on Linux. Pull requests run checks without publishing. Successful pushes to `main` deploy only `dist/web/` to GitHub Pages. A manual run on `main` also deploys.

For a fork, choose **GitHub Actions** as the Pages source in repository settings. Keep all asset references relative to the project URL.
