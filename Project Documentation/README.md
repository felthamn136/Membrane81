# Membrane81 Project Documentation

Membrane81 is a cross-platform Sinclair ZX81 emulator written in Rust with
Macroquad. It combines a Z80 execution core, approximate ZX81 video and timing,
tape loading, CRT presentation, a virtual keyboard and native packaging.

## Documentation set

- [User Guide](user-guide.md)
- [Architecture](architecture/README.md)
- [Emulation Core](emulation-core.md)
- [Rendering Pipeline](rendering.md)
- [Tape and Program Files](tape-and-files.md)
- [Configuration and Assets](configuration-and-assets.md)
- [Building, Testing and Packaging](building-and-packaging.md)
- [Compatibility and Limitations](compatibility.md)
- [CRT development notes](CRT/)

## Quick start

```sh
cargo run --release
```

To select a legally obtained 8 KB ZX81 ROM:

```sh
cargo run --release -- --rom /path/to/zx81.rom
```

The ROM is never embedded in this repository. Without a ROM, the application
can show fallback display behavior but cannot execute ZX81 programs.

## Documentation conventions

- Paths are relative to the project root unless stated otherwise.
- "ZX81 memory" refers to the 8 KB ROM area and the selectable 1K or 16K RAM
  area implemented by the emulator.
- "Instant load" means memory loading bypasses tape timing and requires a
  compatible ROM.
- "Standard load" means the inserted tape is supplied to the emulated ROM
  through tape edges and timing.

