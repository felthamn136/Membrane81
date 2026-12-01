# Bugs List

Bugs identified during recent investigation of the emulator.

## Fixed

### 1. "Cannot decode ZX81 display" on collapsed display files
- **Where:** `render_display_file` in `src/video.rs`
- **Description:** After a few BASIC lines are typed, the ZX81 ROM collapses the display file, so the bottom rows are absent from memory. The renderer read past the end of the display file into the variables area, treated that data as invalid characters, and returned an error that surfaced as the notification.
- **Fix:** Rendering now stops at the variables pointer (`VARS`, `$4010`) and leaves missing rows blank. Test added: `collapsed_display_file_leaves_missing_rows_blank`.

### 2. Spurious display-decode notification during ROM display updates
- **Where:** `refresh_emulator_display` in `src/app.rs`
- **Description:** The ROM rewrites the display file while the user types, and the emulator can read it mid-update. That produced short, harmless errors that were reported immediately.
- **Fix:** The notification is only shown after the error persists for 150 consecutive frames (`display_error_frames`). Not yet confirmed in live typing.

### 3. `.tap` loader test used a missing file
- **Where:** `autoload::tests::rejects_invalid_files_and_requires_a_rom` in `src/autoload.rs`
- **Description:** The loader now reads the file before validating the format, so the nonexistent `program.tap` returned `NotFound` instead of `Unsupported`.
- **Fix:** The test now writes a valid TAP file to a temp directory.

### 4. Menu test out of step with the File menu (fixed)
- **Where:** `menu::tests::hardware_precedes_help_and_wav_export_is_selectable` in `src/menu.rs`
- **Description:** The test clicks a row expecting `SaveWav` but gets `Exit`; the File menu has a "Save CRT Screenshot" item between WAV export and Exit that the test does not account for. Not caused by recent changes.
- **Fix:** The test now clicks rows 4 (`SaveWav`) and 6 (`Exit`), matching the current File menu layout.

### 5. Wobble test too sparse to reliably corrupt the program (fixed)
- **Where:** `emulator::tests::wobble_affects_loaded_basic_program` in `src/emulator.rs`
- **Description:** The test failed with "address glitches did not corrupt the loaded program". Only a few low-address writes (such as the frame counter) can alias into the program area under an address glitch, so 100 fixed-seed attempts were not enough. Unrelated to recent edits; this is test fragility, not an emulator defect.
- **Fix:** The test now makes 1000 glitch attempts (seed unchanged, so it is deterministic) and passes.

### 6. File dialog blocked the frame loop on first poll (fixed)
- **Where:** `PendingFileDialog` / `spawn_dialog` in `src/app.rs`; test `app::tests::async_file_dialog_keeps_polling_while_picker_is_open`
- **Description:** The first poll of the `rfd` dialog future ran synchronously on the main thread and blocked for over a second while the xdg-portal request failed or timed out, freezing the UI. This was a real defect, not only an environmental test failure.
- **Fix:** Native dialogs are now driven on a worker thread and polled through a channel, so every frame-loop poll returns immediately. The test passes.

## Open (not fixed)

None.

## Environment issues

### 7. Repository-wide `cargo fmt --check` differences (resolved for project code)
- **Description:** `cargo fmt --all -- --check` failed on formatting differences in several `src/` files and in `vendor/z80`.
- **Resolution:** `cargo fmt -p membrane81` was run and `cargo fmt -p membrane81 -- --check` is clean. The vendored `vendor/z80` crate is intentionally left unformatted, so `--all` still reports it; use `-p membrane81`.

### 8. Git could not read `Project Documentation/Future Enhancements.docx` (no longer reproduces)
- **Description:** Git reported "Permission denied" when indexing the file while it was open in LibreOffice, which broke `git diff --check` / `git stash` across the tree.
- **Status:** The LibreOffice lock file is gone and `git hash-object` reads the file successfully. Remaining caveat: a zero-byte `.git/index.lock` from 18:43 is present while editor `git status` processes are running, and `git diff --check` over the whole tree was very slow on this filesystem. The lock was not deleted because git processes were active; remove it only if no git process is running.

### 9. Windows MSI could not be rebuilt
- **Description:** The MinGW linker is absent and the available `wixl` does not support the WiX v4 project format. The Windows distributables have since been deleted at the user's request.
