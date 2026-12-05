# Shasha

**Shasha** (شاشة — "screen") is a fast, clean media player for Windows, macOS and Linux.

Website: https://mohseenjamall.github.io/shasha-player/

## Features

- Plays video and music with hardware decoding (Media Foundation on Windows, GStreamer on macOS and Linux)
- Seek bar with live scrubbing and hover time, jumps of 1 / 5 / 20 seconds, frame stepping
- Speed: double / halve (down to 1/16×) and a speed menu; volume in 5% steps, mute
- The window sizes itself to the video (up to 80% of the screen)
- Fullscreen with auto-hiding controls, always on top
- Repeat file, A-B repeat, play the next file in the folder when one ends
- Recent files, resume where you left off, favorites
- Save the picture on screen as PNG
- Drag and drop, keyboard shortcuts (Help → Keyboard shortcuts)
- The control bar adapts to small windows

## Download

Get the latest build from the [Releases](../../releases) page:

| System | File | Notes |
|---|---|---|
| Windows 10/11 (64-bit) | `shasha-windows-x64.zip` | Unzip and run `shasha.exe`. Nothing else to install. |
| macOS (Apple Silicon) | `shasha-macos-arm64.tar.gz` | Needs GStreamer: `brew install gstreamer`. The app isn't signed yet: right-click → Open the first time. |
| Linux (x86-64) | `shasha-linux-x64.tar.gz` | Needs GStreamer with its good/bad/libav plugins (e.g. `sudo apt install gstreamer1.0-plugins-good gstreamer1.0-plugins-bad gstreamer1.0-libav`). |

## Build from source

Install [Rust](https://rustup.rs), then:

```sh
cargo build --release
```

On macOS and Linux the GStreamer development files are needed too
(macOS: `brew install gstreamer pkgconf`; Debian/Ubuntu: `sudo apt install libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev`).

Pushing a tag like `v1.0.1` builds all three versions on GitHub and publishes them as a release.

## License

MIT — see [LICENSE](LICENSE).
