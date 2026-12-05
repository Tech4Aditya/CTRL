# CTRL 2.1.0 — Intelligence & Execution Engine

## Added
- Focus sessions can be linked to an open task; the task ID is stored with the session record.
- Launcher shortcuts are now persisted in SQLite and loaded when CTRL starts.
- Launcher shortcuts can be removed from the UI.
- Focus page includes a task selector and improved session context.
- SQLite startup migration now also validates legacy launcher columns and creates indexes for task due dates and task-linked focus sessions.

## Existing capabilities carried forward
- Local task creation, editing, completion, deletion, due dates, due times, recurrence and descriptions.
- Offline task analysis and editable duration estimates.
- Operator rank, XP, profile identity and local theme settings.

## Honest limitations
- Task analysis is a local heuristic planner, not an LLM. It does not send data to a cloud AI provider.
- Arena rivals remain simulated; there is no online leaderboard or matchmaking.
- Focus sessions are recorded when the user completes and saves a timer session. Paused or reset sessions are not automatically recorded.
- Launcher requires a valid executable path and launches through the desktop OS.
- No automatic calendar sync or drag-and-drop timetable yet.
