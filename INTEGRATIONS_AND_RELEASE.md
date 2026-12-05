# Integrations and release readiness

This document separates working local integrations from services that require credentials or infrastructure.

## Calendar interoperability

CTRL currently supports an iCalendar (`.ics`) export of generated schedule blocks. This imports into Google Calendar, Outlook and Apple Calendar as a snapshot. It is **not two-way sync**: recurring OAuth sync requires registering OAuth applications, redirect URIs, client IDs, consent screens and secure token storage. Do not commit OAuth secrets. The recommended production path is Microsoft Graph + Google Calendar APIs behind an explicit user-consent flow, with refresh tokens stored in the OS credential vault (never SQLite plaintext).

## Chrome Website Guard

Load `extension/` as an unpacked extension at `chrome://extensions` with Developer mode enabled. Configure blocked domains in its options page. Focus integration uses a deliberate manual hand-off: export the current focus policy from CTRL and import it in the extension options. This avoids pretending a browser extension can read a desktop app's private SQLite database. Automatic live control requires installing a signed Native Messaging host and registering its manifest in the Windows registry; see `docs/NATIVE_MESSAGING.md`.

## Online Arena

The local Arena remains offline and local. `backend/arena-schema.sql` defines a Supabase/Postgres starting schema with row-level security. A real leaderboard requires a deployed API, user authentication, anti-cheat validation and privacy controls. Do not expose Supabase service-role keys in the desktop app. The schema is a deployment foundation, not a live online service.

## Timer recovery and notifications

Focus state is persisted with an absolute end timestamp. On relaunch CTRL recalculates remaining time rather than trusting a stale interval counter. Browser/desktop notifications are best-effort while the app is running; guaranteed Windows background notifications after app exit require a native background process/service and installer configuration.

## Adaptive prediction

Category-level calibration reports sample count, mean estimate, mean recorded focus time, drift and a confidence band. Focus duration is not wall-clock completion time. Small samples must remain low-confidence. This is a transparent heuristic baseline, not a trained ML model.

## Signed Windows ARM64 release

Build on a Windows ARM64 runner or ARM64 Windows machine with the matching Rust target and MSVC toolchain. Unsigned local installers can be produced with `npm run tauri build`. Signing requires an organisation-owned code-signing certificate or a trusted cloud signing service. Store certificate credentials in GitHub Actions secrets, never in the repository. Auto-update additionally requires publishing signed update artifacts and a stable update endpoint; do not enable updater verification with placeholder public keys.

## Calendar, Arena and release status

| Capability | Current status |
|---|---|
| `.ics` calendar export | Local snapshot export |
| Google/Outlook two-way sync | Requires OAuth app registration and consent |
| Chrome domain blocking | Working extension with manual policy hand-off |
| Focus-to-extension live bridge | Requires Native Messaging host installation |
| Online Arena | SQL schema foundation only; requires hosted backend/auth |
| Timer recovery | Absolute-time recovery on app relaunch |
| Notifications after app exit | Not guaranteed; requires background host |
| Adaptive confidence | Heuristic confidence from sample count and variance |
| Signed ARM64 installer | Build workflow foundation; certificate required |
| Automatic updates | Not enabled until signed update keys/endpoint exist |
