# CTRL 2.2.0 — Adaptive Intelligence

- Added native Rust-to-Ollama integration using the local Ollama HTTP API.
- Added configurable Ollama endpoint and model tag (defaults: `http://127.0.0.1:11434`, `llama3.2:3b`).
- Task analysis now requests structured JSON: estimate, difficulty, pace, rationale, steps, risk and coaching.
- Ollama prompts include category-level personal calibration when completed tasks have linked focus sessions.
- Added adaptive insights query comparing task estimates with linked focused minutes by category.
- Reworked Intelligence workspace with Ollama configuration and personal calibration panel.
- Replaced the README with GitHub-oriented setup, privacy, architecture, limitations and roadmap documentation.

## Notes

- Install and run Ollama separately; CTRL does not bundle model weights.
- `reqwest` is a new Rust dependency and will be fetched during the first Cargo build.
- Calibration uses focused minutes, not wall-clock task duration.
