# SG-01 Baseline Report

**Repository / project:** `felthamn136/Emulator--81` / Membrane81  
**Branch:** `feature/ca01-z80-timing`

## Repository state

**Git status at baseline (before creating this report):** On branch `feature/ca01-z80-timing`; up to date with `origin/feature/ca01-z80-timing`; working tree clean.  
**Modified files at baseline:** None  
**Untracked files at baseline:** None

## Build and tests

| Check | Result |
|---|---|
| `cargo build` | **PASS** — exit code 0; completed in 4m 53s |
| `cargo test` | **PASS** — exit code 0; completed in 5m 27s |

**Test summary:** 153 passed, 0 failed, 9 ignored. The `src/main.rs` unit-test target and doc-tests each ran 0 tests.

### Ignored tests

The following 9 tests were ignored and are not counted as passed:

- Four UI tests require an X11 graphical display.
- Two original-ROM tests require `ZX81_ROM` to point to a legally obtained original ROM.
- One program-loading test requires `ZX81_ROM` and `ZX81_PROGRAM`.
- One audio test requires an audio output device.
- One audio test requires an intentionally unavailable audio output device.

## Failures and observations

**Failures:** None.

**Previously passing regressions:** None observed; no tests failed. No prior baseline results were supplied for historical comparison.

**Unexpected observations:** Rust emitted incremental-compilation garbage-collection warnings (`Directory not empty`, OS error 39) during both commands. The build and test commands nevertheless completed successfully with exit code 0.

## Gate decision

| Check | Result |
|---|---|
| `cargo build` | PASS |
| `cargo test` | PASS |
| Unexpected previous regression | NONE observed |
| **FINAL SG-01 GATE** | **PASS** |

SG-01 is ready for review. Stop here; do not begin CA01-P01 automatically.

## Review sign-off

**Baseline reviewed by:** Neil Feltham / Copilot review  
**Review date:** 7 December 2026  
**Decision:** PASS  
**Notes:** Baseline established successfully. `cargo build` and `cargo test` completed with exit code 0. 153 tests passed, 0 failed and 9 were ignored with reasons documented. No previously passing regressions observed. Incremental-compilation garbage-collection warnings were non-blocking. **CA01-P01 AUTHORISED.**
