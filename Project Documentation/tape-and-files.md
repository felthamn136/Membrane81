# Tape and Program Files

## Supported formats

| Format | Operation | Notes |
| --- | --- | --- |
| `.p` | Load and save | ZX81 raw program image |
| `.p81` | Load | Container with one or more named program images |
| `.wav` | Load and export | Mono/stereo tape recordings |
| `.tap` | Rejected | ZX Spectrum container format, not raw ZX81 tape |

## `.p` programs

A `.p` file contains the memory range beginning at address `0x4009` and ending
at `E_LINE - 1`, and is validated with the emulator's ZX81 tape/file parser.
Loading verifies that required pointers and memory ranges are valid before
resetting the machine.

Saving captures the BASIC program and system variable range. It does not create
a complete emulator snapshot.

## `.p81` programs

A `.p81` file is a sequence of named program records. Each filename is
terminated by a byte with bit 7 set. The emulator validates all records and
loads only the first program.

Validation checks:

- Filename terminators
- Maximum filename length
- `E_LINE` address
- Program length
- Display-file pointer
- Complete program image boundaries

Malformed later entries cause the entire file to be rejected.

## TAP format

ZX81 `.p` and `.p81` files are distinct from ZX Spectrum `.tap` containers.
The emulator parses TAP block structure and checksum bytes, but direct TAP
loading is unsupported. Convert or obtain a raw ZX81 `.p/.p81` image or a
ZX81-compatible WAV recording instead.

## Standard tape loading

Standard loading:

1. Inserts the tape image.
2. Starts tape playback.
3. Advances tape edge timing as CPU cycles run.
4. Lets the ZX81 ROM perform the LOAD operation.

Standard loading can be slower and is the only tape mode that produces
optional tape-loading audio.

## Instant loading

Instant loading:

1. Validates the program and available RAM.
2. Resets the machine.
3. Writes or injects compatible program data.
4. Starts the program according to the loaded BASIC state.

It does not reproduce tape timing or produce loading sound.

## WAV loading

WAV loading supports:

- Mono or stereo input
- 8-bit or 16-bit PCM
- 22.05 kHz, 44.1 kHz or 48 kHz sample rates

The decoder runs in the background. Once decoding succeeds, the machine resets
and starts an ROM-assisted instant load. Decoding failures leave the current
machine state intact.

## WAV export

WAV export writes:

- Mono audio
- 44.1 kHz sample rate
- 16-bit PCM
- The named SAVE memory range

The emulator adds a `.wav` extension if needed and generates an unnamed tape
header for `LOAD ""`. It includes convenience tones and silence, while the
original ZX81 ROM leader is not represented as a copied commercial recording.

