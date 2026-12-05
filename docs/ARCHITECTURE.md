# CTRL architecture

## Runtime flow

```text
React + TypeScript UI
        │ Tauri invoke commands
        ▼
Tauri 2 / Rust command layer
        ├── SQLite (tasks, settings, sessions, launcher, schedule blocks)
        └── Ollama HTTP API (configured local endpoint)
```

## Data ownership

SQLite is the source of truth for task, profile, session, launcher and schedule data. The frontend does not keep durable task state in browser storage. Each native command opens the app database, applies idempotent forward migrations, then executes its operation.

## Adaptive estimate flow

1. Focus sessions are stored with optional `task_id` and elapsed seconds.
2. Completed tasks with linked sessions contribute category-level estimates and actual focus duration.
3. Task analysis passes this aggregate context to the configured Ollama model.
4. The daily planner blends the task's entered estimate with the category's average observed focus time after a minimum sample threshold.

This is a heuristic calibration loop, not model training. It should remain explainable and easy to inspect.

## Daily planning algorithm

- Validate the selected date and `HH:MM` work window.
- Load incomplete tasks and order them by due-date presence/date/time, then priority and estimate.
- For each task, use its estimate; when at least two category history samples exist, blend 65% entered estimate with 35% category average actual focus duration.
- Clamp one task's planned work to four hours and split into blocks of at most 60 minutes.
- Insert configured breaks between blocks/tasks.
- Persist blocks in `schedule_blocks`; preserve completed blocks when regenerating a day.

The planner currently assumes the selected work window is genuinely available. External calendar conflicts and fixed commitments are future work.

## Security and privacy notes

- Local app data remains in the OS-managed Tauri app-data directory.
- Ollama defaults to loopback. A user-configured remote endpoint receives task prompts and should be treated as a trusted data recipient.
- Launcher paths execute local applications on explicit user action. Do not import untrusted launcher definitions.
- Do not commit local databases, profile images, logs containing personal notes or secrets.
