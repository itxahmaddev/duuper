# 12 — Roadmap and Milestones

Estimates assume one developer part-time (~10–15 h/week) with an AI coding agent. Treat them as ranges, not promises.

| Milestone | Goal | Rough size |
|---|---|---|
| **M0 Scaffold** | Repo, tooling, CI skeleton, empty window, size/memory spike | 3–5 days (Rust + WebView setup on 3 OS) |
| **M1 Core + `args`** (v0.1) | Create/launch/stop/delete clone using flags, all OS | 1–2 weeks |
| **M2 Detection + recipes** (v0.2) | Auto-detect apps, bundled recipes, validation | 1–2 weeks |
| **M3 `env` strategy** (v0.3) | Env redirect for non-Electron apps | 1 week |
| **M4 macOS bundle-copy** (v0.4) | Separate Dock identity, rebuild copy | 1–2 weeks |
| **M5 Shortcuts + CLI + deep link** (v0.5) | Launch without the main window | 1 week |
| **M6 Backup/restore + settings** (v0.6) | Export/import, data location move | 1 week |
| **M7 Polish + a11y + i18n** (v0.9) | Design pass, keyboard, screen reader, strings | 1–2 weeks |
| **M8 Release 1.0** | Signing, installers, auto-update, docs, launch post | 1 week |
| Post-1.0 | Sandbox strategies, recipe store, taskbar identity, per-clone icons | ongoing |

## Milestone details and exit criteria

### M0 — Scaffold
- Tauri 2 + React/Vite/TS strict, Rust toolchain pinned, `deny.toml`, ESLint/Prettier, Vitest, Playwright (mocked IPC).
- Folder layout from docs 02/03; Rust model types with generated TS bindings; minimal capability file and strict CSP.
- `src/icons/index.ts` barrel from doc 17; `NOTICE.md` in place.
- CI per doc 14 §3 on three OS.
- **Spike S8:** empty-app installer sizes and idle memory (incl. WebView) on each OS vs doc 02 §8 targets.
- **Exit:** `pnpm tauri dev` opens a window; CI green; S8 numbers recorded.

### M1 — Core + `args` (v0.1) — *proves the idea*
- ConfigService, ProfileService (create, list, delete), LauncherService, `args` strategy, hard-coded Discord and Chrome recipes.
- Minimal Clones page and New clone dialog (styles from DESIGN.md).
- Fake-app E2E on three OS.
- **Exit:** two Discord clones run side by side with different accounts on at least one OS; delete is safe.

### M2 — Detection + recipes (v0.2)
- DetectionService per OS, RecipeService with schema validation, Apps page, manual add, support badges.
- **Exit:** ≥ 6 bundled recipes; unsupported apps explained.

### M3 — `env` (v0.3)
- Env strategy for Windows/Linux/macOS, process-tree tracking, "Verify isolation" check.
- **Exit:** one non-Electron app (e.g. Telegram if `-workdir` fails, or another native app) isolated via env on two OS.

### M4 — macOS bundle-copy (v0.4)
- APFS clone copy, Info.plist edit, ad-hoc sign, rebuild on source update.
- **Exit:** separate Dock icons; documented failures list.

### M5 — Shortcuts, CLI, deep link (v0.5)
- `.lnk` / `.desktop` / macOS `.app` wrapper shortcuts; `duuper launch <id>`; protocol handler.

### M6 — Backup/restore + settings (v0.6)
- Export/import zip with manifest, zip-slip protection, move data location, ToS notice.

### M7 — Polish (v0.9)
- All empty/error states, keyboard map, accessibility audit, locale extraction, performance pass, docs site/README GIFs.

### M8 — 1.0
- Code signing (see doc 14), auto-update, release notes, announcement (GitHub, Reddit r/opensource etc., Product Hunt optional), issue templates, first "good first issue" recipes.

## Post-1.0 backlog (ideas, unscheduled)

- Linux sandbox (firejail/bwrap), Windows Sandboxie-Plus driver.
- Unique Windows AppUserModelID per clone and icon overlay with badge color.
- Community recipe index with signed manifests.
- Per-clone proxy settings for Chromium-based apps (`--proxy-server`).
- Clone groups with launch-all.
- Plugin API for custom detectors.
- Portable mode (data next to the executable).

## Definition of "v1.0 ready"

All **M** requirements in doc 04 pass; NFR quality gates green; manual matrix completed; no open S1/S2; README has install steps, privacy statement and support matrix; license and third-party notices included.
