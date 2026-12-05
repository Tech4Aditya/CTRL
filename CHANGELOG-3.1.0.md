# CTRL 3.1.0 — Integration foundations

- Added iCalendar export for generated schedule blocks, compatible with Google Calendar and Outlook import.
- Added focus timer recovery using persisted remaining time and absolute end timestamps.
- Added best-effort focus completion notifications while the app is running.
- Added Chrome Website Guard options UI and JSON focus-policy import/export hand-off.
- Added Supabase/Postgres Arena schema foundation with RLS policies; no live online service is deployed.
- Added integration and release documentation, Native Messaging bridge design, ARM64 self-hosted build workflow, and disabled signing template.
- Clarified integration boundaries: OAuth calendar sync, live extension bridge, hosted Arena, guaranteed background notifications, signing and auto-update require external setup.
