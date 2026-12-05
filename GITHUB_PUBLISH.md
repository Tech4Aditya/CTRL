# Publish CTRL to GitHub

1. Create an empty repository named `ctrl` in your GitHub account. Do not initialise it with a README, license or `.gitignore` because those already exist here.
2. Open PowerShell in the folder containing this README.
3. Run:

```powershell
git init
git add .
git status
git commit -m "feat: CTRL 3.0 smart timetable and adaptive productivity"
git branch -M main
git remote add origin https://github.com/YOUR_GITHUB_USERNAME/ctrl.git
git push -u origin main
```

Replace `YOUR_GITHUB_USERNAME` with your GitHub username. GitHub will prompt you to authenticate through your configured Git Credential Manager/browser flow.

## Before pushing

- Check `git status` and confirm no `.sqlite`, `.db`, `.env`, API keys, private profile images or build artifacts are staged.
- `.gitignore` excludes common local databases and build output, but inspect the staged file list yourself.
- Do not commit `node_modules`, `src-tauri/target` or personal task data.

## After the first push

- Add a repository description and topics: `tauri`, `react`, `rust`, `sqlite`, `ollama`, `productivity`, `windows`.
- Add screenshots/GIFs made from your actual running build under `docs/media/`; do not use mockups as product screenshots.
- Verify CI passes on GitHub Actions.
- Build and test the Windows installer locally before creating a GitHub Release.
