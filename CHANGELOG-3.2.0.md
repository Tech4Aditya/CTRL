# CTRL 3.2.0 — Stability & Focus Guard

- Fixed React list-key warnings across task, schedule, rank, settings and AI result lists.
- Added a real favicon asset to remove the WebView 404.
- Added editable blocked-domain policy in Focus and exports the exact policy to JSON.
- Stores the Focus blocklist in CTRL's SQLite settings and validates domains before save.
- Hardened Chrome MV3 dynamic-rule replacement by removing actual existing rule IDs, validating domains and enforcing the supported 400-rule cap.
- Improved extension policy import validation and status messages.
- Added a Chrome Native Messaging sidecar with exact extension-ID registration and live two-way policy sync through CTRL's SQLite settings.
- Added a Windows user-mode process guard sidecar with a per-user sign-in task, process-list validation, and in-app start/stop controls.
- Kept local Ollama integration and recovery behaviour; Ollama must be running locally at the configured endpoint.

## Explicit limitations

- Chrome Website Guard remains a separately loaded unpacked extension. Connect it once from CTRL Focus after copying its Chrome extension ID; the extension then syncs policy while its Native Messaging port is connected.
- The Windows process guard is a user-mode monitor that terminates selected executable names after they start. It is not launch prevention, tamper-proof, or suitable as a security boundary.
- Website rules block top-level navigation in Chrome only. They do not cover other browsers.
- Google/Microsoft calendar sync, online Arena service, signed installer and auto-updater still require external OAuth/backend/signing infrastructure.
