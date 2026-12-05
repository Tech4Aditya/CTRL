# Contributing

Thanks for helping improve CTRL.

## Before opening an issue
- Check existing issues.
- Include CTRL version, Windows version and CPU architecture.
- For AI issues, include Ollama version, model tag and whether `ollama list` works.
- Include exact reproduction steps and redacted logs.
- Never attach a personal `ctrl.sqlite` database or private task descriptions.

## Development

```powershell
npm install
npm run build
cd src-tauri
cargo test
cargo check
```

Keep changes local-first by default. Clearly label simulated, heuristic or incomplete behavior. Database changes must be forward-migrated and tested against a database created by an earlier released version.
