# Rendering and CRT Pipeline

## Rendering stages

The rendering pipeline separates logical ZX81 video from presentation effects:

1. ZX81 display-file source
2. 256 x 192 monochrome framebuffer
3. Off-screen render target
4. 4:3 viewport scaling
5. CRT effects
6. CRT aperture
7. Cabinet and bezel artwork
8. Macroquad frame output

The logical framebuffer is always retained as a complete image. CRT effects and
cabinet placement must not crop or hide edge pixels.

## Main modules

| Module | Responsibility |
| --- | --- |
| `src/video.rs` | ZX81 display decoding and on-screen representation |
| `src/viewport.rs` | 4:3 bounds, safe area and scaling |
| `src/render_pipeline.rs` | Shared framebuffer and pipeline configuration |
| `src/crt.rs` | CRT presentation and visual effects |
| `src/crt_shader.rs` | Shader or shader-like display passes |
| `src/crt_composition.rs` | Multi-pass composition |
| `src/crt_polish.rs` | Final visual refinement |
| `src/crt_calibration.rs` | Calibration overlays and diagnostics |
| `src/bezel.rs` | Cabinet and bezel artwork |
| `src/scaling.rs` | Window and 4:3 scaling |

## Framebuffer

The base framebuffer size is 256 x 192, matching the configured ZX81 display
dimensions. It is generated independently from the physical window size.

The default rendering pipeline maintains:

- 4:3 logical presentation
- Configurable safe margins
- Maximum scaling factor of 4x
- A stable center position

## CRT effects

The following options are configurable:

- Scanlines
- Reflections
- Curvature shading
- Bloom
- Glow
- Flicker
- CRT warm-up

Scanline strength is a finite value between 0.0 and 1.0. Preferences enforce
window dimensions and validate the strength before saving.

The pipeline is designed so the normal display remains independent of optional
calibration and debug overlays.

## Bezel and assets

The default cabinet assets are under `assets/bezel/`:

- `tv_cabinet.png`
- `crt_glass.png`
- `crt_reflections.png`
- `crt_shadow_mask.png`
- `tv_shadow.png`

Bezel layers must be square, transparent and aligned to the bundled artwork.
Corrupt or incorrectly sized textures fall back to placeholders.

The asset manager searches in this order:

1. `MEMBRANE81_ASSETS_DIR`
2. `ZX81_ASSETS_DIR`
3. The working-directory `assets` folder
4. The executable-directory `assets` folder
5. The Cargo project-directory `assets` folder

## Screenshots

CRT screenshots capture the emulator display with the enabled visual effects.
Cabinet artwork and interface overlays are excluded from the CRT screenshot
operation.

