# GTK-AudioPlayback
*A simple GTK4 GUI wrapper for PipeWire’s `pw-loopback`.*

![screenshot](images/screenshot.png)

## What

GTK-AudioPlayback is a tiny Rust/GTK4 application that lets you route an audio input device (like a microphone, capture device, or AV console input) to your system’s speakers via PipeWire.

## Why

I was setting up my Wii when i realized my capture card doesnt support linux. So i had to find another solution to get sound while talking on discord, listening to music etc. Which was pw-loopback. But i got tired of writing pw-loopback and changing default devices really fast so i made this.

## Features

- Pick the **input** (capture source) and **output** (playback sink, or the system default)
- Set the **latency** (`PIPEWIRE_LATENCY`, e.g. `128/48000`); leave empty for PipeWire's default
- Last selection is remembered in `~/.config/gtk-audioplayback/settings.json`, even while a device is unplugged
- *Refresh devices* picks up hot-plugged USB interfaces
- Changing input/output (or pressing Enter in the latency field) restarts the running loopback

The toggle is equivalent to:

```bash
PIPEWIRE_LATENCY="128/48000" pw-loopback -C <input node.name> -P <output node.name>
```

## Installation

### x86

```bash
bash <(curl -sL https://raw.githubusercontent.com/herjuus/gtk-audioplayback/main/install.sh)
```

Flags:

- `--minimal` - Install only the binary (No .desktop file)
- `-v` `--version <tag>` - Install a specific version (Default: latest)

### ARM

No prebuildt binary for ARM. Build yourself.

## Build from source

```bash
cargo build --release
cp target/release/gtk-audioplayback ~/.local/bin/
```

### Requirements

- PipeWire (with `pw-loopback`)
- Rust (to build)
- GTK4

## License

The changes made in this fork are licensed under the MIT License (see [LICENSE](LICENSE)).
The original code by [herjuus](https://github.com/herjuus/gtk-audioplayback) was published
without a license and remains under its author's terms.
