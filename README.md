<p align="center"><img src="icon-1024.png" width="128" alt="Harf icon"></p>

# Harf حَرْف

A small desktop app for learning Arabic in this order, one hour a day:

1. **Letters and sounds**: the alphabet, letter shapes, short and long vowels.
2. **Spoken Levantine Arabic**: 70 everyday phrases. Practise them out loud with a tutor or partner outside the app.
3. **Reading the Quran**: Quranic marks, first words, Al-Fātiḥa, short surahs and tajweed basics.

XP, levels, a streak, star ratings, a weak-spots warm-up and a daily study-time ring keep it moving.

Built with [Tauri](https://tauri.app): a Rust core and the system webview, so the installer is small and Arabic text shapes correctly. Fonts are bundled, so it works offline. Progress is saved in the app and also written to a `progress.json` file in your app data folder.

## Download
Grab the installer for your system from the [Releases](../../releases) page.

## Build it yourself
You need [Rust](https://rustup.rs) and the [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your OS.

```sh
cargo install tauri-cli --version "^2" --locked
cargo tauri dev      # run
cargo tauri build    # make an installer
```

## Publish a release
Push a tag. GitHub Actions builds macOS (Apple Silicon and Intel), Windows and Linux installers and attaches them to a draft release.

```sh
git tag v0.1.0 && git push --tags
```

## Layout
- `ui/index.html`: the whole app (HTML, CSS, JS). Add or edit lessons in the data arrays at the top of the script.
- `src-tauri/`: the Rust shell and config.
- `icon.svg`: icon source.

## Notes
- Audio uses your system's Arabic text-to-speech voice. It speaks Modern Standard Arabic, so Levantine lessons have no audio. Pair them with a native speaker.
- The tajweed and Levantine content was written without a teacher's review. Please check it with a qualified teacher and a native speaker.
- Linux needs an installed Arabic speech voice for audio.

MIT licensed. Fonts: Amiri and Amiri Quran (SIL OFL 1.1).
