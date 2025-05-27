# GTK-AudioPlayback
*A simple GTK4 GUI wrapper for PipeWire’s `pw-loopback`.*

![screenshot](images/screenshot.png)

## What

GTK-AudioPlayback is a tiny Rust/GTK4 application that lets you route an audio input device (like a microphone, capture device, or AV console input) to your system’s speakers via PipeWire.

## Why

I was setting up my Wii when i realized my capture card doesnt support linux. So i had to find another solution to get sound while talking on discord, listening to music etc. Which was pw-loopback. But i got tired of writing pw-loopback and changing default devices really fast so i made this.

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
