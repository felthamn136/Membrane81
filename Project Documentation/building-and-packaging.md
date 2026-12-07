# Building, Testing and Packaging

## Development prerequisites

Install a current stable Rust toolchain. Linux builds additionally require:

- X11/XCB development libraries
- ALSA development libraries
- A graphical session

File dialogs use XDG desktop portals when available and Zenity as a fallback.

## Build and run

Debug build:

```sh
cargo run
```

Release build:

```sh
cargo run --release
```

Run with an explicit ROM:

```sh
cargo run --release -- --rom /path/to/zx81.rom
```

## Tests and checks

Run unit tests:

```sh
cargo test
```

Run strict Clippy checks:

```sh
cargo clippy --all-targets -- -D warnings
```

ROM-dependent tests require a legally obtained ROM:

```sh
ZX81_ROM=/path/to/zx81.rom cargo test original_rom -- --ignored
```

A supplied program test can be run with:

```sh
ZX81_ROM=/path/to/zx81.rom \
ZX81_PROGRAM=/path/to/program.p \
cargo test --release supplied_program_loads_and_runs -- --ignored
```

## Package build script

The main packaging entry point is:

```sh
sh packaging/build-release.sh
```

It can build AppImage and Windows packages. Select one target with:

```sh
sh packaging/build-release.sh --appimage-only
sh packaging/build-release.sh --windows-only
```

## Linux bundles

AppImage and Flatpak support is in `packaging/`.

The Flatpak build script stages a host-built binary:

```sh
sh packaging/build-linux-bundles.sh /path/to/build-directory --flatpak-only
```

The host-built binary and platform libraries must be compatible with the GNOME
platform/runtime declared by the packaging files.

## Windows packages

Windows builds may use NSIS or WiX packaging. MSVC builds require Windows SDK
resource tooling. Cross builds use the `x86_64-pc-windows-gnu` target and
MinGW tools.

The Windows build sets `windows_subsystem = "windows"` and therefore does not
open a console window. Diagnostics written only to stderr may be hidden in
desktop-launched builds.

