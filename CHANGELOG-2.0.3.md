# CTRL 2.0.3

## Critical database repair
- Added automatic, forward-only SQLite schema migration when the app opens the database.
- Existing installations created by earlier CTRL builds now gain missing task columns (including `due_time`) without deleting task records.
- This fixes the `no such column: due_time` error affecting dashboard, schedule, task creation and other task views.

## Interface updates
- Reworked Arena with division tiers, rank progress, XP and a local rating.
- Reworked Profile into a stats dossier with rank progress, focus hours, task completion and custom logo/avatar upload.
- Updated Focus with a progress-ring presentation and stronger visual hierarchy.

## Honesty / scope
- XP and rating are local gamification metrics derived from completed tasks.
- Arena opponents remain simulated; this is not online multiplayer or a verified global leaderboard.
- The AI assistant remains offline and rule-based.
