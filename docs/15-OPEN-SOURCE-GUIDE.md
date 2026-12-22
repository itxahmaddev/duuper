# 15 — Open-Source Guide

## 1. License
**MIT** (included). Simple, permissive, maximizes adoption. If you later want to prevent closed-source forks, relicense future versions to GPL-3.0 (requires all contributors' agreement, so decide early). Add `LICENSE` and an SPDX header only if you want per-file notices.

Third-party licenses: generate `THIRD_PARTY_LICENSES.md` in CI (`cargo about` or `cargo deny` for Rust crates, `license-checker` for npm) and bundle it in the installer. **`NOTICE.md` is mandatory** because the icon artwork has a CC BY 4.0 part (credit, license link, "modified"); show it in Settings → About.

## 2. Repository must-haves
- `README.md` (what it is, GIF demo, install, support matrix, privacy statement, ToS notice, build from source: Rust + Node + Tauri prerequisites)
- `LICENSE`, `NOTICE.md`, `CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md` (Contributor Covenant 2.1, add contact email), `CHANGELOG.md`
- `.github/ISSUE_TEMPLATE/` → bug report, recipe request, feature request
- `.github/PULL_REQUEST_TEMPLATE.md` (checklist: tests, docs, recipe verification, screenshots)
- `.github/dependabot.yml`, `.github/FUNDING.yml` (optional)
- `docs/` (this pack, plus your `DESIGN.md`)

## 3. Labels
`good first issue`, `recipe`, `recipe-request`, `platform:windows`, `platform:macos`, `platform:linux`, `bug`, `security`, `needs-repro`, `help wanted`, `wontfix`.

## 4. Contribution model
- **Recipes are the easiest on-ramp:** copy a JSON, test, PR.
- Code contributions need an issue first for anything larger than a bug fix.
- Developer Certificate of Origin (`Signed-off-by`) instead of a CLA.
- Maintainers: start as sole maintainer; add co-maintainers after 3 quality merged PRs.
- Response targets: triage within 7 days; security reports within 7 days.

## 5. README structure (copy this outline)
1. Logo + one-line pitch
2. Screenshot/GIF
3. Features (5 bullets)
4. Install (Windows / macOS / Linux)
5. Quick start (3 steps)
6. Supported apps table (link to recipes)
7. How it works (5 sentences, link to doc 07)
8. Limitations (honest list)
9. Privacy and terms notice
10. Contributing, license

## 6. Launch checklist
- [ ] Name/trademark search and domain (optional)
- [ ] Repo public with README, license, templates
- [ ] First release with installers and checksums
- [ ] 6–10 recipes verified
- [ ] Demo GIF: two Discord clones side by side
- [ ] Post: Hacker News "Show HN", Reddit (r/opensource, r/selfhosted, r/windows, r/macapps), Product Hunt (optional)
- [ ] Pin 5 "good first issue" tickets (new recipes)

## 7. Governance (lightweight)
Benevolent maintainer model. Decisions by issue discussion; maintainer has final say. Document in `GOVERNANCE.md` only if the team grows.

## 8. Sustainability
Keep scope small, keep recipes as data, automate release, avoid features that need servers. Consider GitHub Sponsors later; never gate core features.
