# 11 — Testing and QA

## 1. Test pyramid

| Level | Tooling | Scope | Target |
|---|---|---|---|
| Unit (Rust) | `cargo test` | `strategies::*::build_plan`, token substitution, recipe validation, id/path guards, migrations, zip safety | ≥ 80% line coverage on `strategies/` and `paths.rs` (`cargo llvm-cov`) |
| Integration (Rust) | `cargo test` + `tempfile` | Profile create/delete/backup on a real temp filesystem, atomic config writes, launcher against the fake app | Key paths covered |
| UI unit | Vitest + Testing Library | Components, hooks, i18n keys, icon barrel imports | ≥ 60% on `src/` |
| UI flow | Playwright against the Vite dev server with **mocked IPC** (`mockIPC`) | Create → list → launch → stop → delete UI states, empty/error states, keyboard navigation | Runs on all three OS in CI |
| E2E (real app) | `tauri-driver` (WebDriver) + the fake app | Create → Launch → Stop → Delete with the real Rust backend | **Windows and Linux in CI**; macOS = manual (no WebDriver path, verify) |
| Manual | Checklist below | Real apps on real OS | Before each release |

## 2. The fake app (key to reliable CI)

A tiny cross-platform Rust binary `tests/fixtures/fake-app` that:
- Reads `--user-data-dir`, or `HOME` / `APPDATA` / `XDG_*`, writes `session.txt` there, prints its dir, and stays alive until told to exit.
- Lets tests verify: two profiles → two different folders → two running processes → files isolated → stop works.

## 3. Unit tests that must exist

- `args::build_plan` for each OS yields the exact argv vector (no concatenated strings).
- A profile name containing `"; rm -rf /` or `& calc` never appears in argv or env.
- Token `{unknown}` makes a recipe invalid; forbidden env names (`PATH`, `LD_PRELOAD`, `NODE_OPTIONS`, `DYLD_*`, `ELECTRON_RUN_AS_NODE`) are rejected.
- Profile id regex rejects `../x`, absolute paths, empty, uppercase, 64+ chars.
- `resolve_inside_root` rejects `..`, symlinks that escape, and other drives.
- Migration vN → vN+1 fixture produces the expected output and keeps a `.bak`.
- Zip-slip entry and absolute path are rejected on import; size ceiling enforced.
- Atomic write: killing between temp write and rename leaves the old file intact.
- Safe delete refuses a running profile and a folder outside the profiles root.

## 4. Manual test matrix (per release)

| Case | Win 11 | Win 10 | macOS (Intel/ARM) | Ubuntu | Fedora |
|---|---|---|---|---|---|
| Install / uninstall Duuper (check size, WebView2 bootstrap on Win 10) | ☐ | ☐ | ☐ | ☐ | ☐ |
| UI renders identically (fonts, icons, spacing) in each WebView | ☐ | ☐ | ☐ | ☐ | ☐ |
| Detect Discord, Chrome, Telegram | ☐ | ☐ | ☐ | ☐ | ☐ |
| Create + launch 2 clones of Discord, different accounts | ☐ | ☐ | ☐ | ☐ | ☐ |
| Restart apps and Duuper; sessions persist | ☐ | ☐ | ☐ | ☐ | ☐ |
| Stop and Force stop | ☐ | ☐ | ☐ | ☐ | ☐ |
| Delete clone removes folder, original unaffected | ☐ | ☐ | ☐ | ☐ | ☐ |
| Shortcut / `duuper launch <id>` starts clone with no window | ☐ | ☐ | ☐ | ☐ | ☐ |
| Export and import | ☐ | ☐ | ☐ | ☐ | ☐ |
| App update changes exe path; launch still works | ☐ | ☐ | ☐ | ☐ | ☐ |
| Unsupported app shows reason | ☐ | ☐ | ☐ | ☐ | ☐ |
| HiDPI 150% and 200% | ☐ | ☐ | ☐ | ☐ | ☐ |
| Keyboard-only run-through | ☐ | ☐ | ☐ | ☐ | ☐ |
| Screen reader smoke (NVDA / VoiceOver / Orca) | ☐ | – | ☐ | ☐ | – |
| Linux Wayland and X11 sessions (blank-window check) | – | – | – | ☐ | ☐ |
| Idle memory and cold start measured (doc 02 §8) | ☐ | ☐ | ☐ | ☐ | ☐ |

## 5. Exploratory and edge cases

- Data location on a network drive or a cloud-synced folder (warn; sync clients lock files).
- Disk full during create/export.
- App uninstalled after a clone was created (profile shows "App missing", data kept).
- App launches a helper and the launcher exits at once (state detection).
- Profile name with unicode, emoji, or 40+ characters.
- 100 profiles in the list.
- Upgrade from the oldest released version (migration fixtures).
- Antivirus quarantines the installer or the spawned app (document in FAQ).
- A sysinfo read fails for an elevated or other-user process (state stays "unknown", not "stopped").

## 6. Bug triage

| Severity | Definition | Response |
|---|---|---|
| S1 | Data loss, wrong folder deleted, security issue | Immediate hotfix |
| S2 | Cannot launch a supported app, crash on start | Next patch release |
| S3 | UI bug, wrong state label | Next minor |
| S4 | Cosmetic | Backlog |

## 7. Release gate

All CI green, manual matrix done on at least Windows + one Unix, no open S1/S2, changelog written, migrations tested from the previous two versions, installer sizes and idle memory within the doc 02 §8 targets (or the deviation is recorded).
