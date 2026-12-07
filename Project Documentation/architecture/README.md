# Membrane81 Architecture

Membrane81 is a native Rust application built around a Z80 emulation core,
the Macroquad graphics framework, and a modular CRT/tape rendering pipeline.
This document describes the main runtime layers and their responsibilities.

![Membrane81 architecture diagram](membrane81-architecture.png)

## Application entry point

`src/main.rs` selects the normal application process or the separate virtual
keyboard process, then starts `app::run()`. The normal application owns the
event loop, menus, emulation state, display, dialogs and input handling.

## Core emulation

`src/emulator.rs` implements `EmulatorCore` and `CpuMachine`. The CPU machine
contains the vendored Z80 core, ZX81 memory, cycle counters, line timing state
and the tape interface.

Instructions execute against `src/memory.rs`, which provides ROM, RAM, memory
mapping and the selected 1K or 16K RAM configuration. `src/hardware/ram_pack.rs`
implements the optional RAM Pack wobble behavior.

The CPU timing loop advances Z80 T-states and emulates the ZX81 line/timing
signals closely enough for the approximate display renderer. It is not
cycle-accurate ULA emulation.

## State and configuration

`src/app.rs` coordinates the application, emulator and UI state. `src/experience.rs`
tracks screen-focused state and runtime experience behavior.

`src/config.rs` defines window, scaling and rendering configuration. User
preferences are serialized to `membrane81/preferences.json` under the platform
configuration directory. `src/crt_calibration.rs` provides optional CRT
calibration state and overlays.

## Input and file services

`src/ui.rs` and `src/menu.rs` implement menus and interface controls.
`src/virtual_keyboard.rs` provides the separate keyboard window and emulates
ZX81 key events.

Program, screenshot and tape file operations flow through:

- `src/autoload.rs` for startup program loading
- `src/tape/` for `.p`, `.p81`, TAP validation and tape image handling
- `src/tape/wav_loader.rs` and `src/tape/wav_writer.rs` for WAV import/export
- `src/tape_audio.rs` for loading sound

## Display pipeline

`src/video.rs` creates the display representation from memory and ZX81 display
signals. `src/viewport.rs` manages the 4:3 frame, scaling and rendering bounds.
`src/render_pipeline.rs` coordinates the active CRT stages.

The CRT implementation is split across:

- `src/crt.rs` for the core CRT rendering and effects
- `src/crt_composition.rs` for composed display passes
- `src/crt_polish.rs` for final visual polish
- `src/crt_shader.rs` for shader operations
- `src/bezel.rs` for the cabinet, CRT glass and bezel layers
- `src/scaling.rs` for window and display scaling

The final rendered frame is passed to Macroquad for drawing, windowing and
event-loop integration.

## Tape and audio

Tape loading and saving use a separate data path from CPU execution:

1. A `.p`, `.p81` or WAV source is read by the file/tape modules.
2. Program data is validated and converted into the expected ZX81 memory image.
3. The emulator resets and loads the image into memory.
4. Standard tape loading can emit tape pulse audio through `cpal`.

WAV decoding and encoding are implemented by the modules in `src/tape/`,
including pulse detection, signal processing and mono 16-bit PCM output.
The optional standard-load sound is separate from the rest of the emulation
and is silent for instant loads.

## Graphics and external dependencies

The main external components are:

| Component | Role |
| --- | --- |
| `vendor/z80` | Z80 CPU execution core |
| `vendor/miniquad` | Patched Miniquad backend used by Macroquad |
| Macroquad | Windowing, input, graphics and application loop |
| `cpal` | Cross-platform audio output |
| `hound` | WAV encoding and decoding support |
| `image` | PNG asset loading |
| `serde` / `serde_json` | Preference and configuration serialization |
| `rfd` | Native file dialogs |
