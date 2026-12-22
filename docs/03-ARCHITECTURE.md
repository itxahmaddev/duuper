# 03 — Architecture

## 1. Process model

```
┌─────────────────────────────── Duuper (Tauri 2) ───────────────────────────────┐
│                                                                                  │
│  WebView (OS engine)                      Rust core (trusted)                    │
│  ─ React UI, React Query                  ─ #[tauri::command] handlers (thin)    │
│  ─ no Node, no filesystem, no shell ─IPC─►─ Services: config, recipes, detection,│
│  ─ icons from @devigner-ui/icons            profiles, launcher, monitor,         │
│                                             shortcuts, backup, icons, logging    │
│                                           ─ Strategies: args, env, bundle-copy…  │
│                                           ─ Plugins: single-instance, deep-link, │
│                                             updater, dialog, autostart, opener   │
└───────────────────────────────┬──────────────────────────────────────────────────┘
                                │ std::process::Command (detached, argv array, no shell)
                  ┌─────────────┼─────────────┐
                  ▼             ▼             ▼
            Discord #1     Discord #2     Telegram #1      (independent OS processes,
            data: …/p1     data: …/p2     data: …/p3        each reading its own folder)
```

Duuper only **starts** other apps. It does not inject into them, read their memory, or proxy their traffic.

Two ways to run the same binary:
- **GUI mode:** normal window.
- **Headless mode:** `duuper launch <id>` / `duuper://launch/<id>`: spawns the clone and exits with no window (or forwards to the running GUI through the single-instance plugin).

## 2. Hardening (required)

- Frontend has **no** filesystem, shell or HTTP permissions. It can call only the app's own commands plus dialog open/save.
- Strict CSP in `tauri.conf.json`; all assets, fonts and icons are bundled (no CDN).
- Every command validates its input in Rust: ids by regex, names by length, paths by canonicalize + "inside root" check.
- No `unsafe` code (`#![forbid(unsafe_code)]`), no `sh -c` / `cmd /c`, argv arrays only.
- Single-instance lock for Duuper itself; a second launch focuses the window and passes its arguments on.
- Navigation locked to the app origin; `window.open` blocked; external links via the opener plugin after an `https:` check.

## 3. Folder layout on disk

Default root `DuuperHome` = `~/Duuper` (changeable in Settings; local, writable disk).

```
DuuperHome/
├─ config.json                     global settings + schemaVersion
├─ profiles/
│  └─ discord-1/
│     ├─ profile.json              profile metadata
│     ├─ data/                     the app's user-data dir / redirected home
│     │   ├─ config/  share/  cache/  state/     (env strategy layout, Linux)
│     ├─ logs/launch.log
│     └─ bundle/Discord (Work).app (macOS bundle-copy only)
├─ recipes/user/*.json             user-authored recipes
├─ backups/                        exported archives (optional location)
└─ logs/app.log                    Duuper's own rolling log
```

App cache (extracted icons) lives in the OS app-cache directory, not inside `DuuperHome`.

Bundled recipes ship as Tauri resources (`resources/recipes/*.json`).

## 4. Main flows

### 4.1 First run
```
start → create DuuperHome → write config.json (schemaVersion=1)
      → recipes.load(bundled + user) → detection.scan() on a blocking thread
      → UI shows Apps with support badges → empty Clones list with CTA
```

### 4.2 Create clone
```
UI: Clone on an app → dialog (name, color) → invoke profiles_create
Rust: validate → id = recipeId-n → mkdir profiles/id/data (0700)
      → strategy.prepare() → atomic write profile.json → return Profile
UI: invalidate profiles query → new row appears (Stopped)
```

### 4.3 Launch
```
UI: Launch → profiles_launch
Rust: load profile+recipe → strategy.build_plan() → Command::spawn (detached)
      → stdout/stderr to logs/launch.log → monitor.watch(id)
      → emit profiles://state {id, running:true}
UI: row shows Running
```

### 4.4 Delete
```
UI: Delete → confirm dialog (path + size) → profiles_delete
Rust: refuse if running → canonicalize + inside-root + not-symlink → trash (or guarded rm)
      → strategy.cleanup()
```

## 5. Error handling and logging

- All fallible functions return `Result<T, AppError>` (`thiserror`); no panics on user input.
- Logs via `tracing` with a rolling file appender (5 files × 2 MB), JSON lines, home path and username redacted in "Copy diagnostics".
- The UI shows a toast for recoverable errors and a detail panel for launch failures (command preview, last 50 log lines).

## 6. Extensibility points

| To add… | Touch… |
|---|---|
| A new app | A recipe JSON (no code) |
| A new isolation trick | New file in `strategies/` implementing `IsolationStrategy` + tests |
| A new OS-specific detector | `services/detection/<os>.rs` |
| A new UI language | `src/locales/<lang>.json` |
| A new icon | Add one re-export line in `src/icons/index.ts` |

## 7. Repository layout

```
/ (repo root)
├─ src/                          React UI (see doc 02 §3.2)
├─ src-tauri/                    Rust core (see doc 02 §3.1)
├─ recipes-schema/               recipe.schema.json (generated + checked in CI)
├─ build/                        icons for installers (logo B in all sizes)
├─ docs/                         this documentation + DESIGN.md
├─ tests/{fixtures,e2e}          fake-app fixture, WebDriver + Playwright specs
├─ .github/workflows/            ci.yml, release.yml
├─ package.json, pnpm-lock.yaml, vite.config.ts, tsconfig.json
└─ LICENSE, NOTICE.md, THIRD_PARTY_LICENSES.md, README.md
```
