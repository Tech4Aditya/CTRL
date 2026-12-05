## Current release: 3.2.0

See `CHANGELOG-3.2.0.md`, `BUILD_STATUS.md` and `docs/NATIVE_MESSAGING.md` for the implementation scope and verification limits. CTRL 3.2.0 includes a live Chrome Native Messaging bridge and a Windows user-mode process guard.

<div align="center">
  <h1>CTRL — Take Control</h1>
  <p><strong>Your local-first productivity command centre.</strong></p>
  <p>Tasks · Recurrence · Smart timetable · Focus · Ollama AI · Adaptive estimates · Analytics · Operator progression</p>
  <p>
    <img alt="Windows" src="https://img.shields.io/badge/platform-Windows-0078D4?logo=windows&logoColor=white">
    <img alt="Tauri 2" src="https://img.shields.io/badge/desktop-Tauri%202-24C8DB?logo=tauri&logoColor=white">
    <img alt="React" src="https://img.shields.io/badge/frontend-React%2018-61DAFB?logo=react&logoColor=black">
    <img alt="Rust" src="https://img.shields.io/badge/backend-Rust-000000?logo=rust&logoColor=white">
    <img alt="SQLite" src="https://img.shields.io/badge/data-SQLite-003B57?logo=sqlite&logoColor=white">
    <img alt="Ollama" src="https://img.shields.io/badge/AI-Ollama%20local-black?logo=ollama&logoColor=white">
    <img alt="License" src="https://img.shields.io/badge/license-MIT-green.svg">
  </p>
</div>

CTRL is a Windows desktop productivity application built around one loop: **plan → execute → measure → learn → plan better**. It combines structured task management, a focus timer, a schedule generator, local AI assistance and personal execution analytics. The default workflow stores data on your device and uses Ollama for local generative AI.

> Status: active personal project. This repository is a usable development build, not a claim of enterprise-grade or fully audited production software. Read [known limitations](#known-limitations) before relying on it for critical workflows.

## Product modules

### Work management
- Create, edit, complete and delete tasks.
- Add detailed descriptions, categories, priority, due date/time and estimated effort.
- Repeat tasks daily, on weekdays, weekly or monthly.
- Search tasks and see overdue, open and completed work.
- Existing CTRL SQLite databases are migrated forward when new columns/tables are introduced.

### Smart timetable (v3.0)
- Generate a daily execution plan from open tasks.
- Choose the date, work-window start/end and break duration.
- Sorts tasks by due date/time first, then priority and estimated effort.
- Splits longer tasks into manageable focus blocks.
- Uses category-level estimate-vs-focus history as a calibration signal after at least two samples.
- Mark plan blocks done or return them to planned status.
- Schedule blocks persist in SQLite and are regenerated without deleting completed blocks.

The planner is deterministic and transparent. It does not use an LLM to invent calendar commitments. It currently does not account for external calendar events, travel, class timetables or manually blocked time; set a realistic available work window before generating a plan.

### Local AI with Ollama
- Analyse a task description and receive an estimated duration, difficulty, execution steps, risks and coaching cue.
- Configure the local Ollama endpoint and exact model tag.
- AI output is a suggestion. Review it and edit the task estimate before accepting.
- Default endpoint: `http://127.0.0.1:11434`.

### Adaptive execution insights
- Focus sessions can be associated with tasks.
- CTRL compares task estimates with recorded focused minutes.
- Category-level history is used as a calibration input for future AI analysis and schedule planning.
- Low-sample categories are treated as uncertain; the system does not claim a trained predictive model.

**Measurement boundary:** focus minutes are time recorded by CTRL. They are not total wall-clock completion time and do not include work done outside CTRL, breaks or interruptions that were not recorded.

### Focus protocol
- 15, 25, 45, 60 and 90-minute focus presets.
- Link a session to an open task or record general focus.
- Save completed session duration to local history.

### Operator progression
- Local XP, divisions, rating and profile branding.
- Custom profile logo/avatar.
- Local simulated rivals in Arena are explicitly labelled. There is no real online leaderboard, matchmaking or account system.

### Desktop workspace
- Persistent application shortcuts.
- Theme and accent customisation.
- Local SQLite backup export.
- Chrome website policy sync through the unpacked extension and Native Messaging bridge.
- Optional Windows process guard that ends selected executable names while its per-user task is running.

## Screens and design

CTRL uses a dark command-centre visual system with an orange accent, compact data panels and a restrained technical aesthetic. The interface is built for desktop first. The minimum window size is configured in `src-tauri/tauri.conf.json`.

## Technology

| Layer | Implementation |
|---|---|
| Desktop runtime | Tauri 2 |
| UI | React 18, TypeScript, Vite |
| Native commands | Rust |
| Local database | SQLite via `rusqlite` |
| Local AI | Ollama HTTP API via `reqwest` |
| Charts | Recharts |
| Icons | Lucide React |

## Quick start — Windows

### Requirements
- Windows 10/11 (x64 or ARM64; native ARM64 builds require a compatible Rust/MSVC toolchain)
- Node.js 20 LTS or newer
- Rust stable + Cargo
- Microsoft C++ Build Tools and Windows SDK
- Ollama (optional; required for generative task analysis)

Install the Tauri prerequisites for your Windows architecture using the official [Tauri prerequisites guide](https://tauri.app/start/prerequisites/).

### Clone and run

```powershell
git clone https://github.com/YOUR_GITHUB_USERNAME/ctrl.git
cd ctrl
npm install
npm run tauri -- dev
```

### Set up local AI

Install [Ollama for Windows](https://ollama.com/download/windows), then:

```powershell
ollama pull llama3.2:3b
ollama serve
```

Keep Ollama running. In CTRL → Intelligence, configure:

| Setting | Value |
|---|---|
| Endpoint | `http://127.0.0.1:11434` |
| Model | `llama3.2:3b` |

You can select another model that is already installed locally. Larger models need more memory and compute; begin with a small model and evaluate quality/performance on your hardware.

### Build a desktop installer

```powershell
npm run build
npm run tauri build
```

Tauri writes bundle artifacts under `src-tauri/target/release/bundle/`. The exact installer type depends on the configured bundling targets and installed Windows tooling. For a native Windows ARM64 build, use an ARM64 Rust target and matching Visual Studio C++ build tools; do not assume an x64 installer is native ARM64.

## How to use the adaptive loop

1. Create a task and describe the deliverable, scope and constraints.
2. Run **Analyse with local AI**. Review the suggested duration, steps and risks.
3. Save the task and keep its estimate realistic; change it if the suggestion is wrong.
4. Select that task in Focus and record one or more focus sessions.
5. Complete the task after the work is actually finished.
6. Open Intelligence to inspect estimate-vs-focused-time calibration.
7. Open Schedule, choose your available work window and generate a plan.
8. After enough task history accumulates, CTRL can use category-level execution patterns as a better starting point for future estimates.

The adaptive signal is only as good as the data. Link focus sessions to the correct tasks, avoid leaving timers running unattended, and do not interpret a small sample as a reliable personal baseline.

## Data, privacy and backups

- Tasks, sessions, settings, launcher shortcuts and schedule blocks are stored in `ctrl.sqlite` in the operating system's application data directory managed by Tauri.
- The default Ollama endpoint is loopback (`127.0.0.1`), so prompts go to the Ollama service on the same machine.
- If you change the endpoint to another machine or network host, task descriptions and context are sent there. Only use endpoints you trust.
- CTRL does not require a CTRL cloud account or telemetry service for its local workflow.
- Use the in-app backup export before major upgrades. Migrations are forward-only; keep backups even though the app attempts to preserve existing data.
- Do not commit your SQLite database, personal task descriptions, profile images or API credentials to Git.

## Repository structure

```text
ctrl/
├── src/                     # React + TypeScript application
├── src-tauri/
│   ├── src/                 # Rust commands, SQLite, Ollama and planner
│   ├── icons/               # Desktop icons
│   └── tauri.conf.json      # Tauri configuration
├── extension/               # Chrome Website Guard extension
├── .github/workflows/       # CI checks
├── README.md
├── CHANGELOG.md
├── GITHUB_PUBLISH.md
└── LICENSE
```

## Development checks

```powershell
npm run build
cd src-tauri
cargo test
cargo check
```

`npm run build` checks TypeScript and builds the frontend. `cargo test` runs Rust unit tests (including schedule time parsing helpers), and `cargo check` validates the native backend. Run these checks on the target Windows architecture before publishing a release.

## Known limitations — read this

- The schedule generator is a local deterministic heuristic. It does not yet read Google/Outlook calendars, class timetables, commute time or fixed personal commitments.
- Adaptive calibration currently uses category-level historical focus data; it is not a trained ML model and needs multiple correctly linked samples.
- Ollama must be installed and running separately. Output quality and latency depend on the chosen local model.
- The focus timer is a basic in-app timer; it does not detect distractions or verify that the user is actively working.
- Arena rivals are simulated local profiles, not real users. No cloud sync, multiplayer, authentication or global ranking exists.
- The launcher starts local executable paths. It is not a full operating-system process manager.
- Chrome Website Guard is an unpacked extension. It blocks top-level navigation in Chrome only; it does not cover other browsers.
- Windows App Guard ends matching processes after they launch. It is not tamper-proof, does not prevent startup, and is not a security boundary.
- There is no signed installer, automatic updater, crash-reporting pipeline or formal security audit in this repository.
- The weekly activity chart in the current dashboard is illustrative; do not use it as a source of factual productivity history.

## Roadmap

- [x] Local-first task management, recurring tasks and SQLite persistence
- [x] Ollama task analysis
- [x] Task-linked focus sessions and first adaptive calibration
- [x] Daily plan generation with editable work window and persisted blocks
- [x] Local launcher, themes, profile logo and backup export
- [ ] Calendar integrations and fixed availability blocks
- [ ] Historical daily activity and streak calculations from real event data
- [ ] Better per-category prediction with confidence intervals and outlier handling
- [ ] Focus interruption tracking and reliable background timer recovery
- [x] Live CTRL ↔ Chrome policy sync through Native Messaging
- [x] Windows per-user process guard with explicit start/stop
- [ ] Automated migration fixtures and broader integration tests
- [ ] Signed Windows x64/ARM64 installers and release pipeline
- [ ] Optional encrypted sync and real online Arena (requires backend, auth and anti-cheat design)

## Contributing

Issues and pull requests are welcome. Please include Windows version, CPU architecture, CTRL version, Ollama version/model (if relevant), exact reproduction steps and logs. Never upload your personal `ctrl.sqlite` database; share a redacted schema or minimal reproduction instead.

## License

MIT. See [LICENSE](LICENSE).

<div align="center"><sub>Built for deliberate work. No fake metrics, fake AI or fake multiplayer.</sub></div>

## Calendar, browser focus and release integrations

- **Calendar:** export a generated day as `.ics` from Schedule and import it into Google Calendar or Outlook. This is a one-way snapshot, not two-way account sync. OAuth sync requires provider app registrations and consent; no credentials are bundled.
- **Chrome Website Guard:** load `extension/` unpacked from `chrome://extensions`, copy the extension ID, paste it into the Focus page in CTRL, and choose **Connect live sync**. Reload the extension in Chrome. Policy edits then sync both ways; details and troubleshooting are in `docs/NATIVE_MESSAGING.md`.
- **Windows App Guard:** in the Focus page, enter executable names (for example `game.exe`), save the list, and choose **Enable app guard**. This ends matching processes after launch and schedules the guard at sign-in. It is a user-mode deterrent, not a security boundary.
- **Timer recovery:** the focus timer stores an absolute end timestamp locally and restores remaining time when CTRL reopens. Completion notifications are best-effort while the desktop app is running; they are not guaranteed after the process exits.
- **Arena:** local XP/rating remain offline. `backend/arena-schema.sql` is a Supabase/Postgres schema foundation only; no hosted multiplayer service is included or implied.
- **Adaptive confidence:** category calibration is a heuristic based on linked completed tasks and focused minutes. It is not a trained ML model and does not estimate untracked elapsed time.
- **Windows ARM64:** `.github/workflows/windows-arm64-build.yml` expects a configured self-hosted Windows ARM64 runner. Signing and auto-update are not enabled without a valid code-signing certificate and updater signing keys.

See [INTEGRATIONS_AND_RELEASE.md](INTEGRATIONS_AND_RELEASE.md) for implementation boundaries and deployment requirements.
