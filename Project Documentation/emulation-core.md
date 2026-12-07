# Emulation Core

## Runtime structure

The normal application entry point is `src/main.rs`. Macroquad calls
`app::run()` for the main application or `virtual_keyboard::run()` for the
separate keyboard process.

The central state is split between:

- `AppState`: visible UI and hardware options
- `EmulatorCore`: machine image, CPU state and frames
- `CpuMachine`: Z80 CPU, memory, timing, tape and RAM pack
- `Experience`: warm-up and transition behavior

## Z80 execution

`src/emulator.rs` owns `EmulatorCore` and creates a vendored Z80 CPU instance.
The CPU core reads and writes `src/memory.rs`, using the memory interface for
ROM, RAM and keyboard/tape hardware behavior.

Important core operations include:

- `load_rom_bytes`: initialize ROM and memory
- `set_ram_size`: rebuild memory with a different RAM size
- `step_instruction`: execute one instruction
- `run_cycles`: execute at least a requested T-state budget
- `reset`: reset machine state
- `refresh_display`: decode the current ZX81 display file
- `set_key`: update the keyboard matrix

## Memory map

`src/memory.rs` defines an 8 KB ROM area and selectable RAM:

| Range | Purpose |
| --- | --- |
| `0x0000-0x1FFF` | 8 KB ZX81 ROM |
| `0x2000-0x3FFF` | RAM mirror/empty address behavior where applicable |
| `0x4000-0x43FF` | Base 1K RAM |
| `0x4000-0x7FFF` | 16K RAM area |

The memory implementation masks addresses through `0x7FFF` and handles ROM
mirroring and keyboard/tape hardware reads. Selectable RAM is represented by
`RamSize::{OneK, SixteenK}`.

## Timing

The implementation uses:

- A nominal CPU clock of 3.25 MHz
- Approximate PAL/ZX81 line timing
- Instruction-boundary stepping
- CPU cycle budgeting for frame updates

This is a practical ZX81 timing implementation, not cycle-accurate ULA
emulation. Programs that depend on undocumented timing or custom display layouts
may differ from real hardware.

## Display data

The memory interface tracks display-file fetches and exposes display-signal
state to `EmulatorCore`. `refresh_display()` decodes the machine display file
into a 256 x 192 row-major monochrome buffer.

The decoded buffer is passed to the video/rendering pipeline. FAST mode,
display-file fetches and inactive display signals can blank or alter the
rendered frame approximately.

## Keyboard matrix

ZX81 input is represented as an active-low eight-row, five-column matrix.
Physical and virtual key events map to `(row, column)` positions and update
memory keyboard state.

SHIFT and function-key behavior are implemented by the application input layer;
the ROM sees the resulting keyboard matrix transitions.

## Tape interface

The tape interface supplies bit levels as CPU cycles advance. Standard loading
uses edge timing represented by `Tape::advance()`; instant loading bypasses
timing by injecting compatible loaded data.

Tape state exposes:

- Inserted/not inserted
- Playing/stopped
- Tape level
- Elapsed cycles
- Optional instant image bytes

## RAM Pack wobble

`src/hardware/ram_pack.rs` models optional memory corruption for a 16K RAM pack.
Wobble severity changes corruption behavior and can make unsaved program data
unreliable. Wobble has no emulated effect for 1K RAM.

