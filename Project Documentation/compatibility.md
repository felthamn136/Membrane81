# Compatibility and Limitations

## Emulation scope

Membrane81 provides Z80 execution and an approximate ZX81 video/tape
implementation. It does not promise full hardware or cycle accuracy.

Known areas of approximation include:

- ULA display timing
- FAST/SLOW display behavior
- Custom display layouts
- Video edge and cursor behavior
- Hardware timing outside normal BASIC and program execution
- Audio, which is currently implemented mainly for tape loading

## ROM compatibility

The emulator requires an exactly sized 8 KB ZX81 ROM. ROM 550 and ROM 649
representations have been exercised for:

- Boot
- BASIC entry
- Program loading

Other ROM revisions have not been comprehensively validated.

The ZX81 ROM remains copyrighted third-party material. The project does not
distribute it and does not grant a ROM license.

## Program compatibility

Supported:

- ZX81 `.p` program images
- `.p81` multi-program containers
- WAV tape recordings generated or recorded as compatible ZX81 tapes

Not supported:

- Direct ZX Spectrum `.tap` loading
- Complete emulator save-state snapshots
- Hardware-perfect timing for every program

Program loading validates BASIC pointers and E_LINE. A single trailing byte
beyond E_LINE may be ignored with a diagnostic.

## Display compatibility

The normal display uses a 256 x 192 logical framebuffer. This should preserve
the complete ZX81 image, but custom display layouts can fail or produce warnings
where the emulator cannot find an expected marker.

FAST mode approximates display blanking after a period without a display-file
fetch. The implementation is not a beam-accurate ULA model.

## Platform compatibility

Windows and Linux are supported. Package-specific requirements include:

- Linux: X11/XCB or compatible desktop integration, graphics and ALSA libraries
- Flatpak: the declared GNOME runtime and compatible host-built binary libraries
- Windows: the portable package or installer must keep `assets`, `rom` and
  `licenses` adjacent where required

X11 file drops have been tested. Wayland file-manager drops have not been
fully verified.

