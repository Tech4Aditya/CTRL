# CTRL Windows integrations

## Live Chrome policy sync

CTRL packages `ctrl-native-host.exe` as a Tauri sidecar. In Focus, enter the 32-character extension ID shown on `chrome://extensions` after loading the repository's `extension` directory with Developer mode and **Load unpacked**. Choose **Connect live sync** once. CTRL writes a Chrome Native Messaging manifest under its per-user application data directory and registers it under `HKCU\Software\Google\Chrome\NativeMessagingHosts\com.caldrith.ctrl`.

The host uses Chrome's four-byte little-endian message framing and accepts only `get_policy` and `set_policy` messages. It validates domains, caps the list at 400, and reads/writes the same `blocked_domains` JSON array in CTRL's SQLite settings. While connected, it polls that setting once per second and sends policy changes to the extension; extension edits are written back to CTRL. The extension applies Chrome declarative network rules to top-level navigation.

To connect: (1) load `extension/` as unpacked, (2) copy its ID, (3) paste it in CTRL Focus and connect, then (4) reload the extension in `chrome://extensions`. Chrome may show a native-host error until both CTRL registration and extension reload are complete. Only the exact extension ID entered in CTRL is allowed by the host manifest.

## Windows process guard

CTRL packages `ctrl-app-guard.exe`. In Focus, enter executable basenames such as `game.exe`, save the list, and enable App Guard. CTRL first tries a per-user Task Scheduler task. If Windows denies task creation, CTRL falls back to this user's Run startup key and starts the helper directly. It checks process names approximately every 100 milliseconds and ends matches while running. The UI reports active only while the helper process is present. Stop guard removes the startup entry/task and ends its current run. `settings.exe` is an alias for the Windows Settings process `SystemSettings.exe`.

This is a user-mode process terminator, not a launch prevention mechanism or tamper-proof security boundary. A matching app can briefly start before the next scan, elevated/protected processes may resist termination, and users with access to Task Scheduler can stop it. CTRL rejects core Windows process names and its own executables. Do not use this to enforce security policy or protect a managed device.

## Build

Use `npm run tauri -- dev` or `npm run tauri -- build`. The wrapper builds the two Rust helper executables for the active Windows target before invoking Tauri so the bundle contains both sidecars. A complete signed installer still requires a configured signing identity and appropriate Windows build tools.
