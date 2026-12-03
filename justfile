set shell := ["bash", "-euo", "pipefail", "-c"]

app_id := "me.herjuus.gtk-audioplayback"
prefix := env("PREFIX", home_directory() / ".local")

# List recipes
default:
    @just --list

# Debug build
build:
    cargo build

# Release build
release:
    cargo build --release

# Run the app
run *args:
    cargo run -- {{args}}

# Format check, clippy and tests
check:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test

# Validate desktop entry (needs desktop-file-utils)
lint-desktop:
    desktop-file-validate data/{{app_id}}.desktop

# Build .deb with binary, desktop entry and icons (needs: cargo install cargo-deb)
deb:
    cargo deb
    @ls -1 target/debian/*.deb

# Build and install the .deb system-wide
install-deb: deb
    sudo apt install --reinstall "./$(ls -t target/debian/*.deb | head -1)"

# Show contents of the newest built .deb
deb-info:
    f="$(ls -t target/debian/*.deb | head -1)"; dpkg-deb --info "$f"; dpkg-deb --contents "$f"

# Install into PREFIX (default ~/.local) without packaging
install: release
    install -Dm755 target/release/gtk-audioplayback "{{prefix}}/bin/gtk-audioplayback"
    install -Dm644 data/{{app_id}}.desktop "{{prefix}}/share/applications/{{app_id}}.desktop"
    install -Dm644 data/icons/hicolor/scalable/apps/{{app_id}}.svg "{{prefix}}/share/icons/hicolor/scalable/apps/{{app_id}}.svg"
    install -Dm644 data/icons/hicolor/symbolic/apps/{{app_id}}-symbolic.svg "{{prefix}}/share/icons/hicolor/symbolic/apps/{{app_id}}-symbolic.svg"

# Remove files installed by `just install`
uninstall:
    rm -f "{{prefix}}/bin/gtk-audioplayback" \
          "{{prefix}}/share/applications/{{app_id}}.desktop" \
          "{{prefix}}/share/icons/hicolor/scalable/apps/{{app_id}}.svg" \
          "{{prefix}}/share/icons/hicolor/symbolic/apps/{{app_id}}-symbolic.svg"

clean:
    cargo clean
