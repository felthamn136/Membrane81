# Configuration and Assets

## Preferences

Preferences are stored as JSON under:

```text
<user configuration directory>/membrane81/preferences.json
```

Examples include:

- `~/.config/membrane81/preferences.json` on Linux
- A platform-specific application configuration directory on Windows

The legacy `emulator-81/preferences.json` location is used as a fallback only
when the new preferences file is absent.

Flatpak applications use their own sandbox configuration directory.

## Persisted settings

The preferences file contains:

- Window width and height
- Fullscreen state
- Fullscreen confirmation
- Grid background selection
- Screen-focused view
- CRT warm-up
- Scanlines and strength
- Reflections
- Curvature
- Bloom
- Glow
- Flicker
- Tape loading sound

Window dimensions must be between 160 and 16384 pixels in each axis.
Scanline strength must be between 0.0 and 1.0.

Preferences are written atomically through a temporary file. If a file cannot
be read or is invalid, the emulator reports the error instead of silently
overwriting it.

## Assets

The asset manager supports the following environment variables:

- `MEMBRANE81_ASSETS_DIR`
- `ZX81_ASSETS_DIR` (legacy fallback)

If no override is set, it searches:

1. `assets` in the working directory
2. `assets` beside the executable
3. `assets` in the Cargo project directory

Missing or invalid artwork uses procedural fallback graphics and an error
notification.

## Bezel artwork

Bezel layers are under `assets/bezel/`. Replacement textures must:

- Be square
- Use transparent PNG content where appropriate
- Match the coordinate alignment of the bundled artwork
- Match the project calibration for the 4096-square television canvas

The cabinet and CRT calibration coordinates are defined in `src/config.rs`.

