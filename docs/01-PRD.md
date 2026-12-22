# 01 — Product Requirements Document (PRD)

| | |
|---|---|
| Product | Duuper |
| Owner | Ahmad Genius |
| Version | 1.0 draft |
| Type | Open-source desktop app (MIT) |
| Platforms | Windows 10/11, macOS 12+, Linux (x64, Debian/Ubuntu/Fedora/Arch) |
| Tech direction | Tauri 2 (Rust core) + React UI, small and fast (see doc 02) |

## 1. Problem

Phones have "app cloner" tools (Parallel Space, Dual Apps) that run one app twice with different accounts. Desktops do not have a simple, cross-platform equivalent. People who juggle several accounts of Discord, Slack, Telegram or a browser must log out and in again, or use fragile workarounds (separate OS users, VMs, manual flags).

Existing tools cover only part of the gap: web-app wrappers (WebCatalog, Ferdium, Rambox) handle websites, not installed apps; some single-OS cloners exist (Windows-only, macOS-only). There is no open, cross-platform tool for installed apps.

## 2. Goal

Let a user create a "clone" of an installed desktop app in a few clicks, launch it, and sign in with a different account, while the original app and other clones keep their own sessions.

### Success metrics (personal + open-source)

| Metric | Target |
|---|---|
| Time from install to first running clone | < 2 minutes |
| Installer size | < 15 MB on Windows/macOS/deb/rpm |
| Cold start | < 1 s |
| Apps working out of the box (bundled recipes) | ≥ 10 at v1.0 |
| Launch success rate on supported apps | ≥ 95% in manual matrix |
| Crash-free sessions | ≥ 99% |
| Community recipes merged in first 6 months | ≥ 10 |

## 3. Users

| Persona | Need |
|---|---|
| **Ahmad (primary, personal use)** | Multiple accounts of the same chat/work apps on his own machines |
| Freelancer / agency | One app, one account per client, no logout cycle |
| Community manager | Several Discord/Telegram/Slack identities side by side |
| Developer / tester | Test an app with different users at once |

## 4. Scope

### In scope (v1.0)
- Detect installed apps; add apps manually by path.
- Create, rename, recolor, launch, stop, delete clones (profiles).
- One isolated data folder per clone.
- Recipe system (JSON) describing how to isolate each app, bundled + user recipes.
- Isolation strategies: `args`, `env`, macOS `bundle-copy`, optional Linux sandbox.
- Status (running/stopped), logs per launch, "open data folder".
- Desktop shortcuts per clone, plus a tiny CLI / deep link to launch a clone.
- Backup/export and import of a clone's data folder.
- Settings: data location, theme (from DESIGN.md), start on login, language (English first).
- Auto-update, signed installers where possible.

### Out of scope (v1.0)
- Cloning mobile apps, web apps (use WebCatalog/Ferdium), games with anti-cheat.
- Bypassing license, device-count, or terms-of-service restrictions of any app.
- Cloud sync, accounts, telemetry.
- Account management, password storage, auto-login. Duuper never touches credentials.
- Windows Store (MSIX) / Mac App Store / Snap sandboxed apps in v1.0 (listed as "unsupported" in UI with reason).

## 5. Key user stories

1. As a user, I see a list of my installed apps and which ones Duuper can clone.
2. As a user, I click **Clone** on an app, name it, pick a badge color and get a ready profile.
3. As a user, I click **Launch** and the app opens logged out, so I can sign in with another account.
4. As a user, I open the same app twice and each window keeps its own login after restarts.
5. As a user, I see which clones are running and can stop them.
6. As a user, I delete a clone and its data safely, after a clear confirmation.
7. As a user, I back up a clone and restore it on another machine.
8. As a contributor, I add support for a new app by writing one JSON recipe, no code.
9. As a user, I get a clear message when an app cannot be cloned and why.

## 6. Product principles

1. **Honest.** Say plainly what works, what is best-effort and what is unsupported.
2. **Local-only.** No servers, no accounts, no telemetry.
3. **Non-destructive.** Never modify the original app install (except the macOS copy, which is a separate bundle).
4. **Simple.** Three clicks to a clone. Advanced options hidden until needed.
5. **Extensible.** New apps come from data (recipes), not code.

## 7. Constraints and assumptions

- Isolation relies on each app respecting a data-directory flag or environment variable. Some apps do not (see doc 13).
- Many apps' terms of service restrict multiple accounts or automation. Duuper shows a one-time notice; users are responsible for compliance.
- macOS re-signing breaks notarization of the copied bundle; accepted trade-off.
- Open-source maintainers have limited time; recipes must be community-friendly.

## 8. Release plan (summary)

See doc 12. v0.1 proves the idea with the `args` strategy on all three OS. v1.0 adds env redirect, macOS bundle copy, shortcuts, backups and polish.

## 9. Open questions

| # | Question | Default if unanswered |
|---|---|---|
| Q1 | Domain, GitHub org/repo name, trademark check for "Duuper" | Name is decided; verify availability before launch (doc 15 §6) |
| Q2 | Paid code-signing certificates? | Use free OSS options where eligible, document unsigned installs |
| Q3 | Include a built-in web-app (tab) mode later? | No, link to WebCatalog/Ferdium |
| Q4 | Telemetry for crash reports (opt-in)? | None in v1.0 |
