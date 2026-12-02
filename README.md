# Membrane81: Sinclair ZX81 Emulator for Linux and Windows

<img src="assets/repository-banner.png" alt="Membrane81 Sinclair ZX81 emulator with CRT display, virtual keyboard and ZX81 BASIC" width="100%">

**Membrane81 is a free, open-source Sinclair ZX81 emulator written in Rust with
Macroquad.** It runs natively on Linux (AppImage and Flatpak) and also targets
Windows. Use it to explore ZX81 BASIC, load `.p` and `.p81` programs
and WAV tape recordings, and experience the classic 8-bit home computer with a
CRT display, a virtual ZX81 keyboard and optional RAM Pack wobble.

Keywords: ZX81 emulator, Sinclair ZX81, ZX81 BASIC, Z80, retro computing,
8-bit home computer, `.p` and `.p81` files, ZX81 WAV tape, Rust, Macroquad,
AppImage, Flatpak.

The emulator loads `rom/zx81.rom` automatically when available. Without a ROM,
it displays a visual simulation but cannot run programs. Emulation is not
cycle-accurate, and software compatibility is not guaranteed. The ZX81 ROM is
copyrighted and is not distributed with this project; supply a legally obtained
8 KB ROM.

Membrane81 was conceived, designed and developed by Neil Feltham using
Microsoft Copilot AI, with architectural planning, testing and iterative
refinement.

## Contents

- [Features](#features)
- [Build and run](#build-and-run)
- [Release packages](#release-packages)
- [Using the emulator](#using-the-emulator)
- [Compatibility and limitations](#compatibility-and-limitations)
- [Development](#development)
- [License](#license)

## Features

- Z80-based Sinclair ZX81 emulation with the original ROM and ZX81 BASIC.
- Selectable 1K or 16K RAM and an optional RAM Pack wobble simulation.
- Standard or instant loading of `.p` and `.p81` programs.
- WAV tape import and export, with optional sound during standard loading.
- A virtual keyboard, CRT effects, fullscreen mode and CRT screenshots.
- Pause, single-step, reset and a CPU debug overlay.

Historical CRT development notes and test plans are in the
[CRT documentation folder](Project%20Documentation/CRT/).
The full [project documentation](Project%20Documentation/README.md) includes
usage, architecture, emulation, rendering, tape formats, configuration,
building and compatibility details.

## Build and run

Install a current stable Rust toolchain and run from the project directory:

```sh
cargo run --release
```

To select a different legally obtained 8 KB ZX81 ROM:

```sh
cargo run --release -- --rom /path/to/zx81.rom
```

Linux builds require X11/XCB development libraries, ALSA development libraries
(`libasound2-dev`) and a graphical session. File dialogs use the XDG desktop
portal, with Zenity as a fallback.

## Release packages

The `Emulator-81` packages in `dist/archive/` are historical releases. The
`Membrane81` package names below refer to builds from the rebranded source.

### Linux AppImage

```sh
chmod +x dist/Membrane81-x86_64.AppImage
./dist/Membrane81-x86_64.AppImage
```

The AppImage requires a graphical session, compatible graphics and X11/XCB or
Wayland libraries, ALSA, and a compatible glibc. The supplied build requires
glibc 2.39 or newer; other builds may require a newer version depending on
the build host. If FUSE is unavailable, pass `--appimage-extract-and-run`
before other arguments.

On Wayland, install a matching desktop entry to associate the taskbar icon with
the application. For example, with `desktop-file-install` installed:

```sh
mkdir -p "$HOME/Applications" "$HOME/.local/share/applications"
install -m 755 dist/Membrane81-x86_64.AppImage "$HOME/Applications/Membrane81.AppImage"
(
  temp_dir=$(mktemp -d)
  cd "$temp_dir"
  "$HOME/Applications/Membrane81.AppImage" --appimage-extract Membrane81.desktop
  "$HOME/Applications/Membrane81.AppImage" --appimage-extract Membrane81.png
  install -Dm644 squashfs-root/Membrane81.png "$HOME/.local/share/icons/hicolor/512x512/apps/Membrane81.png"
  desktop-file-install --dir="$HOME/.local/share/applications" \
    --set-key=Exec --set-value="\"$HOME/Applications/Membrane81.AppImage\"" \
    squashfs-root/Membrane81.desktop
  rm squashfs-root/Membrane81.desktop squashfs-root/Membrane81.png
  rmdir squashfs-root
  cd /
  rmdir "$temp_dir"
)
```

Launch Membrane81 from the application menu. Alternatively, use an AppImage
integration tool that installs a `Membrane81.desktop` entry. Remove the entry,
icon and AppImage from the paths above to undo this integration.

### Linux Flatpak

Install the bundle and its GNOME 51 runtime from Flathub:

```sh
flatpak remote-add --user --if-not-exists flathub https://flathub.org/repo/flathub.flatpakrepo
flatpak install --user dist/Membrane81-x86_64.flatpak
flatpak run io.github.felthamn136.Membrane81
```

Uninstall the application with:

```sh
flatpak uninstall --user io.github.felthamn136.Membrane81
```

Add `--delete-data` to also remove its saved sandbox data and preferences.
The shared runtime and Flathub remote are not removed by this command.

### Windows installer

Run `dist/Membrane81-Setup.msi`. The unsigned installer may trigger a Windows
warning. An optional desktop shortcut is available during setup and is removed
on uninstall. Uninstall using the Membrane81 **Uninstall** Start menu shortcut
or Windows **Settings > Apps > Installed apps**.

Uninstall any older NSIS-based installation first; the WiX installer does not
replace it automatically. The default installation folder is
`C:\Program Files\Membrane81`. To choose another folder:

```powershell
msiexec /i dist\Membrane81-Setup.msi INSTALLFOLDER="C:\Membrane81"
```

### Windows portable

Extract `dist/Membrane81-Windows-Portable-x86_64.zip` and run
`membrane81.exe`. Keep the `assets`, `rom` and `licenses` folders alongside
the executable.

Alternatively, `dist/Membrane81-Portable-Setup.msi` installs a separate
per-user copy under `%LOCALAPPDATA%\Membrane81 Portable`, with the same
optional desktop shortcut. Set `INSTALLFOLDER` with `msiexec` to choose another
location. Uninstall it using the Membrane81 Portable **Uninstall** Start menu
shortcut or Windows **Settings > Apps > Installed apps**. The MSI registers an
installation with Windows; use the ZIP if you do not want an installation.

Windows builds do not open a console, so diagnostics written only to stderr
may not be visible when launched from the desktop.

## Using the emulator

### Loading and saving programs

With a ROM loaded, choose **File > Load Program (.p/.p81)** and select a
`.p` or `.p81` file. A `.p81` may contain multiple named programs; the first
program is loaded, and each filename terminator and program boundary is
validated using `E_LINE`. **File > Open File Instantly** skips tape timing and
requires a compatible ROM.

Loading resets the machine and discards the current program. Files too large
for the selected RAM are rejected before reset; select 16K for larger
programs. Programs with a self-start line can start automatically; otherwise,
the emulator enters `RUN` after loading. The machine pauses while a file dialog
is open.

**Settings > Tape loading sound** enables audio during standard loading. It is
off by default; enabling it runs standard loading at tape speed. Instant loads
remain silent. Audio initialization failures are reported and loading continues
without sound.

To save a BASIC program, finish entering the current line, return to the K
prompt and choose **File > Save Program (.p)**. This saves the program and
system variables, not a complete emulator save state. Loading it resets the
machine and runs the program.

**File > Save Program as WAV...** exports the same SAVE memory range as mono
44.1 kHz, 16-bit PCM, adding `.wav` if the filename has no extension. It uses
an unnamed tape header for `LOAD ""`, with a five-second tone, one second of
silence and a one-second trailing tone. The tones are for playback convenience;
the original ZX81 ROM uses a silent leader.

**File > Load WAV Tape...** decodes mono or stereo 8- or 16-bit PCM at 22.05,
44.1 or 48 kHz, including WAV files exported by the emulator. Decoding runs in
the background; successful decoding then resets the machine and uses the
ROM-assisted instant loader. A compatible ROM and sufficient RAM are required.
Decoding errors are reported without resetting the machine.

### Controls

| Key | Action |
| --- | --- |
| F1 | Open or close settings |
| F2 | Toggle scanlines |
| F3 | Toggle reflections |
| F4 | Toggle curvature shading |
| F6 | Toggle flicker |
| F7 | Toggle the status panel |
| F8 | Pause or resume the machine |
| F9 | Single-step while paused, or trigger RAM Pack wobble when enabled |
| F10 | Reset the machine or cancel loading |
| F11 | Toggle fullscreen |
| F12 | Toggle the viewport outline and debug information |
| Ctrl+R | Power cycle |
| Esc | Close a menu, settings, About or the memorial; cancel fullscreen confirmation; or leave fullscreen |

Use the **Machine** menu to select RAM, pause, step or reset. Changing RAM
size resets the machine. The **Hardware** menu enables RAM Pack Wobble and
sets its severity. Wobble is off by default, affects only the 16K expansion and
can corrupt unsaved programs. When wobble is enabled, single-step is still
available from the Machine menu.

### Settings and display

The **Settings** menu and panel control CRT effects, tape sound and
fullscreen confirmation. These preferences, the windowed size, fullscreen,
screen-focused view and background selection are remembered between runs.
They are stored in `membrane81/preferences.json` under the user's
configuration directory (for example `~/.config` on Linux). If the file
cannot be read, the emulator reports the error and does not overwrite it.
If the new file is absent, preferences from the previous
`emulator-81/preferences.json` location are used; changes are saved in the
new location. Flatpak uses a separate per-application sandbox, so preferences
from its old package identity must be copied into the new package's
configuration directory manually. If tape sound cannot be restored, the
emulator reports the audio error and tries the saved preference again on the
next launch.

In the settings panel, use Up/Down to select an option and Enter, Space or
Left/Right to change it. Fullscreen confirmation is on by default. Scanlines
default to 60% strength and can be adjusted in the panel.

The complete 4:3 image sits inside a slightly larger rounded CRT border, so
edge characters remain visible without cropping or warping the image. The
surround follows the display's brightest pixel and darkens when the screen is
blank or powered off.

The **View > Red grid background** toggle switches between the softened grid
(the default) and a plain dark background. The grid fills the window, cropping
at the edges when necessary without stretching. **View > Screen-focused view**
hides the cabinet and logo and enlarges the 4:3 display while retaining the
enabled CRT effects. Toggle it again to return to the cabinet view. The cabinet
controls and labels are decorative; use the menus and keyboard shortcuts to
operate the emulator.

The resizable window starts at 800 × 600 until a size is saved. The cabinet is
centered and scaled to fit, while the display keeps its 4:3 proportions. The
window manager may override sizing, positioning or fullscreen requests.

### Virtual keyboard and screenshots

The **View** menu opens the virtual keyboard in a separate window. Click SHIFT
to latch it for the next key, or click it again to cancel. Click the red
FUNCTION label on NEW LINE, then the desired function key, to enter function
mode. **File > Save CRT Screenshot** saves the CRT with its visual effects,
excluding the cabinet and interface overlays.

**Help > In Memory** displays the memorial artwork for Sir Clive Sinclair and
Rick Dickinson. Close it with Escape or the window's close button.

## Compatibility and limitations

- The release packages include an 8 KB ZX81 ROM. The
  [ZX80/ZX81 ROM archive](https://github.com/spectrumforeveryone/zx-roms/tree/main/zx80-81)
  reports that its ROMs are used with permission from Nine Tiles. The precise
  scope of that permission has not been independently confirmed; see the
  [ZX81 ROM distribution notice](The%20ZX81%20ROM%20remains%20copyrighted%20material%20and%20is%20not%20covered%20by%20this%20project.md).
- The ZX81 550 and 649 ROMs have been tested through boot, BASIC entry and
  generated `.p` tape loading. Other ROMs and programs have not been
  comprehensively tested. Rocket Man currently loads but displays a blank
  screen in the automated check.
- Display-file rendering and timing are approximations, not beam-accurate ULA
  emulation. FAST mode blanks the display after a period without a display-file
  fetch. A persistent display decoding warning during an active signal includes
  the `D_FILE` address and unexpected marker where applicable; programs using
  custom display layouts may not work with the display-file renderer.
  Curvature currently shades the edges rather than warping the image.
- `.p` files are validated against their BASIC pointers. A single trailing byte
  beyond `E_LINE` is ignored with a diagnostic. `.p81` records are validated
  using their high-bit filename terminator and `E_LINE` length; the first
  program is loaded. Standard `.tap` blocks are validated for length and XOR
  checksum, then rejected with an explanation because the common TAP format is
  used for ZX Spectrum tapes rather than raw ZX81 `.p` images. Use `.p`,
  `.p81`, or a ZX81 WAV tape recording instead. See the
  [P81 format reference](https://k1.spdns.de/Develop/Projects/zasm/Info/O80%20and%20P81%20Format.txt)
  and [TAP format reference](https://sinclair.wiki.zxnet.co.uk/wiki/TAP_format).
- X11 file drops have been tested; Wayland file-manager drops have not been
  verified. Apart from optional tape loading sound, sound is not emulated.

## Development

### Tests

Run the unit tests and static checks with:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```

Opt-in ROM tests require a legally obtained original ROM:

```sh
ZX81_ROM=/path/to/zx81.rom cargo test original_rom -- --ignored
ZX81_ROM=/path/to/zx81.rom ZX81_PROGRAM=/path/to/program.p cargo test --release supplied_program_loads_and_runs -- --ignored
```

### Rebuilding packages

Run `sh packaging/build-release.sh` to rebuild the AppImage, Windows WiX
installers and portable ZIP. It requires `appimagetool`, `zip`, WiX 5, the
`x86_64-pc-windows-gnu` Rust target, and a MinGW-w64 cross-compiler and
resource compiler (`x86_64-w64-mingw32-windres`). Windows MSVC builds require
`rc.exe` from the Windows SDK. On Linux, `WIX` may point to a wrapper that runs
WiX under Wine and translates paths; Wine is not an officially supported WiX
host.

To build only the AppImage or Windows packages, respectively:

```sh
sh packaging/build-release.sh --appimage-only
sh packaging/build-release.sh --windows-only
```

To rebuild the Flatpak on an x86-64 Ubuntu 26.04 host, install Cargo, Flatpak
and the Flatpak `org.gnome.Platform//51` runtime, then run:

```sh
sh packaging/build-linux-bundles.sh /path/to/a/new/build-directory --flatpak-only
```

The Flatpak stages a host-built binary rather than compiling inside the
runtime; its host libraries must be compatible with GNOME Platform 51. The
platform is also used as the build SDK because no SDK tools are run. Both
release scripts respect `CARGO_TARGET_DIR`. The Flatpak build leaves
intermediate files in the build directory.

### Artwork and dependencies

Artwork is found in `MEMBRANE81_ASSETS_DIR` when set (or the legacy
`ZX81_ASSETS_DIR`), or in an `assets` directory in the working directory,
beside the executable or in the project directory.
Missing or invalid artwork is reported and uses a procedural fallback.
Replacement bezel layers must be square, transparent and aligned to the
bundled layers. Rendering order and screen calibration are defined in
`src/config.rs`.

The vendored `z80` core provides CPU execution; its license is in
`vendor/z80/LICENSE`. Linux file drops use the patched Miniquad in
`vendor/miniquad`, with MIT and Apache licenses included there.

## License

The project's original source code is licensed under the [MIT License](LICENCE.mb).
That license does not cover the ZX81 ROM or other third-party material. See
[Third-party notices](THIRD_PARTY_NOTICES.md) and the
[ZX81 ROM distribution notice](The%20ZX81%20ROM%20remains%20copyrighted%20material%20and%20is%20not%20covered%20by%20this%20project.md)
for details. Builds made with the current packaging scripts include project
and vendored-code license texts and notices in their `licenses` directory.
The Roboto font's license and notice are included under `assets/fonts`.
The bundled portrait and memorial images listed in the third-party notices
are copyright (c) Neil Feltham, the repository maintainer.
