# CTRL 2.0.4

- Fixed forward migrations for both `tasks` and `sessions`; legacy session tables now receive `started_at`, `seconds`, and `task_id` columns before analytics queries run.
- Kept existing SQLite data in place; no manual database deletion is required.
- Reworked task creation around a detailed task description/context field.
- Added an offline task-planning estimator that proposes a duration, decomposes the description into steps, and gives pace guidance. The estimate is editable and explicitly labelled heuristic rather than a connected LLM.
- Improved the Schedule upcoming-commitments list with due time, estimated duration, and direct editing.
- Corrected date generation to use the computer's local calendar date rather than UTC.
