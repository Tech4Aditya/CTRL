# CTRL 3.0.0

## Added
- Persisted daily schedule blocks in SQLite.
- Daily plan generator with configurable start/end time and break duration.
- Priority and due-date ordering for open tasks.
- Long tasks are split into manageable work blocks.
- Category-level estimate calibration contributes to planned duration after a minimum history sample count.
- Schedule blocks can be marked done or returned to planned status.
- Planner timeline, capacity summary and unscheduled task pool UI.
- Rust unit tests for time parsing/formatting helpers.
- Expanded project README, architecture notes, setup/build instructions and limitations.

## Preserved
- Existing task/session/settings/launcher data and forward-only migrations.
- Local Ollama task analysis and profile customisation.

## Known limitations
- Planner does not account for external calendar events or fixed commitments.
- Adaptive estimates are heuristic category calibration, not trained ML.
- Windows ARM64 compilation must be verified on a matching local toolchain.
