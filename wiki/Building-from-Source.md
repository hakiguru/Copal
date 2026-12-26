
## Requirements
- Rust (stable) — install with [rustup](https://rustup.rs)
- Linux: a C toolchain (`sudo apt install build-essential`). Graphics and window libraries are
  loaded at runtime, nothing else to install.
- Windows: Visual Studio Build Tools (C++)

## Build

```sh
git clone https://github.com/hakiguru/Copal
cd copal
cargo build --release -p copal        # full app
cargo build --release -p copal-lite   # Lite
cargo build --release -p copal-cli    # CLI
```

Binaries land in `target/release/`.

## Test

```sh
cargo test --workspace
```

## Checking the interface

`tools/ui-shot.sh target/debug/copal shot.png [project.copal] [--interact]` starts an app in a virtual
display and saves a screenshot. Needs `xvfb`, `imagemagick` and, for `--interact`, `xdotool`.

## Packages
The packages are built by scripts in `packaging/`, not by cargo plugins: there is no `cargo deb`
and no `cargo generate-rpm`. `packaging/linux/build-packages.sh` builds the deb, rpm, AppImage,
tar.gz and AUR files, `packaging/flatpak/io.github.hakiguru.Copal.yml` is the Flatpak manifest and
`packaging/windows/copal.iss` the Inno Setup installer. CI builds all of them in the release
workflow: it runs when `Cargo.toml` or `CHANGELOG.md` changes on `main`, or when a `v*` tag is
pushed, and builds the packages when the version in `Cargo.toml` is not released yet and
`CHANGELOG.md` has a `## <version>` section.
