# Build and verification status — CTRL 3.2.0

This source release contains the fixes listed in CHANGELOG-3.2.0.md.

## Verified in this packaging pass
- `npm run build` succeeds with the updated integration setup guidance and button validation.
- Rust helper binaries pass `cargo check --offline --bins` for the current Windows host toolchain.
- `npm run tauri -- build --no-bundle` produces the current Windows ARM64 desktop executable with both helper binaries.
- App Guard now falls back to a per-user Windows startup entry when Task Scheduler rejects the task, starts the helper immediately, and reads ACTIVE/OFF from the helper process.
- Chrome MV3 rule management uses installed dynamic rule IDs and validates the imported policy.
- The Chrome Native Messaging host reads and writes the same SQLite JSON array as CTRL's domain settings.
- The Windows process guard helper and Tauri start/stop commands are present in the application bundle configuration.

## Must be verified on the target Windows ARM64 machine
- `npm install` and `npm run build`
- `cargo fetch --manifest-path .\\src-tauri\\Cargo.toml`
- Run the desktop executable and verify the button flows on the target machine.
- Load unpacked `extension/` in Chrome; register its extension ID from CTRL Focus; verify two-way policy edits and navigation blocking.
- Verify the per-user Task Scheduler guard starts, stops, survives restart, and only targets selected process names.
- Ollama reachable at `http://127.0.0.1:11434`

The process guard terminates running matching processes on a polling interval; it does not prevent initial launch and is not tamper-proof. This pass did not install the task or register Chrome on the user's machine. No claim is made that this is a signed production installer.
