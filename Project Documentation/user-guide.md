# User Guide

## Starting the emulator

Run a source build with:

```sh
cargo run --release
```

The emulator looks for `rom/zx81.rom`. It can also be started with an explicit
ROM path:

```sh
cargo run --release -- --rom /path/to/zx81.rom
```

An original or licensed ZX81 ROM is required for program execution. The project
does not distribute ROM contents.

## Main menus

### File

- Load a `.p` or `.p81` program.
- Open a program instantly.
- Save the current BASIC program and system variables as `.p`.
- Load a WAV tape recording.
- Export the SAVE memory range as a 44.1 kHz, 16-bit mono WAV file.
- Save a CRT screenshot.

Loading resets the machine and discards the current program. Programs larger
than the selected RAM are rejected before reset.

### Machine

- Select 1K or 16K RAM.
- Pause or resume execution.
- Single-step one instruction while paused.
- Reset or power-cycle the machine.

Changing RAM size resets the emulator.

### Hardware

- Enable or disable RAM Pack Wobble.
- Choose the wobble severity.

Wobble affects 16K RAM expansion and can corrupt unsaved program data. It is
disabled by default.

### View

- Open or close the virtual keyboard in a separate window.
- Toggle screen-focused view.
- Toggle the red-grid or plain dark background.

### Settings

- Enable or disable fullscreen confirmation.
- Control scanlines, reflections, curvature, bloom, glow and flicker.
- Adjust scanline strength.
- Enable tape loading sound.

### Help

- Open the About information.
- Display the in-memory memorial artwork.

## Keyboard controls

| Key | Action |
| --- | --- |
| F1 | Open or close settings |
| F2 | Toggle scanlines |
| F3 | Toggle reflections |
| F4 | Toggle curvature shading |
| F6 | Toggle flicker |
| F7 | Toggle the status panel |
| F8 | Pause or resume |
| F9 | Single-step while paused or trigger wobble |
| F10 | Reset or cancel loading |
| F11 | Toggle fullscreen |
| F12 | Toggle viewport/debug information |
| Ctrl+R | Power cycle |
| Esc | Close a panel or leave fullscreen |

## Loading and saving programs

### Standard `.p` loading

1. Choose **File > Load Program (.p/.p81)**.
2. Select a compatible `.p` or `.p81` file.
3. The emulator inserts a tape image and lets the ROM perform the load.

This retains tape timing and requires the ROM to recognize the tape image.

### Instant loading

**File > Open File Instantly** bypasses tape timing. It requires a compatible
ROM and sufficient selected RAM.

### Saving

Finish entering a line and return to the ZX81 `K` prompt before saving. The
saved `.p` file contains BASIC program data and system variables, not a complete
emulator state.

### WAV tapes

- Load mono or stereo WAV data containing 8- or 16-bit PCM.
- Supported sample rates are 22.05, 44.1 and 48 kHz.
- Successful WAV decoding resets the machine and uses the ROM-assisted loader.
- Loading sound can optionally reproduce standard tape loading when enabled.

Instant loads are silent.

## Virtual keyboard

The virtual keyboard opens in a separate window. Click a key to press or latch
it. Click SHIFT to latch Shift for the next key, or click it again to cancel.

To enter function mode, click the red **FUNCTION** label on NEW LINE, then
select the desired function key.

## CRT display

The complete ZX81 256 x 192 logical framebuffer is rendered inside a 4:3
display. CRT options include:

- Scanlines
- Reflections
- Curvature shading
- Bloom and glow
- Flicker
- Warm-up effects

CRT curvature currently shades the edges rather than geometrically warping the
full image. Fullscreen and display preferences are remembered between runs.

