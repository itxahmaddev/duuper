# 10 — Security and Privacy

## 1. What we protect

| Asset | Why it matters |
|---|---|
| Clone data folders | They contain live login sessions (cookies, tokens) for the user's accounts |
| The user's machine | Duuper starts processes and deletes folders |
| Recipe integrity | A malicious recipe could run unwanted commands |
| Update channel | A hijacked update runs code on every user machine |

## 2. Threat model (STRIDE-lite)

| Threat | Example | Mitigation |
|---|---|---|
| Command injection | Profile name or recipe arg contains `& calc` | `std::process::Command` with an argv array only; never `sh -c` / `cmd /c`; tokens substituted into array items only; names never reach a command line |
| Path traversal | Profile id `../../Documents` | Strict id regex; resolve and verify path starts with `<home>/profiles/`; reject symlinks |
| Malicious recipe | Recipe sets `NODE_OPTIONS` or `LD_PRELOAD` | Schema forbids those env names; no shell; review screen with command preview on import |
| Zip-slip on import | Archive entry `../x` | Reject absolute and `..` entries; extract with a library that enforces root |
| Dangerous delete | Delete runs on wrong folder | Realpath check inside profiles root, refuse if running, confirm dialog with path, prefer OS trash |
| WebView compromise (XSS) | Injected script calls backend commands | No remote content; strict CSP; frontend capabilities limited to the app's own commands + dialog open/save (no fs/shell/http); every command validates input in Rust; no `eval` |
| Session theft from backups | Exported zip is shared | Warning before export, optional password (FR-052), 0600 permissions |
| Local data exposure | Other OS users read profiles | Create profile folders with mode 0700 (Unix); on Windows rely on user-profile ACLs and warn if the data location is on a shared path |
| Update tampering | Fake release | `tauri-plugin-updater` verifies the minisign signature against the public key in the app; HTTPS only; protect the private key (losing it blocks updates, leaking it allows malicious updates); OS code signing where available |
| Supply chain | Malicious crate or npm dependency | `Cargo.lock` and `pnpm-lock.yaml` committed, `cargo deny` + `cargo audit` + `pnpm audit` in CI, Dependabot, minimal dependencies, exact-pinned icon package, no unreviewed install scripts |
| Privilege misuse | App asks for admin | Never request elevation. Anything needing admin is out of scope |

## 3. Hard rules (code review checklist)

1. No `exec`, `execSync`, `shell: true`, or string-concatenated commands anywhere.
2. Every Tauri command validates its input (newtypes, regex, length, path checks) and returns a typed `AppError`.
3. Every filesystem path from the renderer or a recipe is resolved and checked against its allowed root.
4. No `eval`, `new Function`, remote code, or dynamic `require` of user files.
5. No reading, copying or displaying contents of another app's data files (tokens, cookies). Duuper only creates, moves, zips and deletes whole folders.
6. No network calls except update checks and user-initiated https recipe import.
7. No logging of args containing home paths in shared diagnostics (redact `%USERPROFILE%`, usernames).
8. Dependencies pinned via lockfile; upgrades reviewed. Icon package pinned to an exact version.
9. `#![forbid(unsafe_code)]`; no `unwrap()`/`expect()` on user-influenced values.

## 4. Privacy statement (to publish in README)

- Duuper has **no accounts, no analytics, no telemetry**.
- It stores only: its settings, clone metadata, and the data folders that the cloned apps themselves create.
- It never reads your passwords, tokens or messages.
- The only network request is an optional update check to GitHub Releases. Turn it off in Settings.
- Backups you export contain login sessions; protect them like passwords.

## 5. Legal and ToS notice

- Running multiple accounts may violate some services' terms. Duuper does not hide, spoof or evade detection, and it does not modify app binaries (except the macOS copy that changes only the bundle identifier and signature).
- No third-party logos or app icons are redistributed; app icons are read from the user's own installation at runtime. The UI icon set requires attribution (CC BY 4.0 part): see `NOTICE.md` and doc 17.
- State clearly in README: "Use at your own risk and follow each app's terms."

## 6. Vulnerability disclosure

See `SECURITY.md`. Private reporting via GitHub Security Advisories; acknowledge within 7 days; fix critical issues within 30 days; credit reporters.

## 7. Security tests

| Test | Type |
|---|---|
| Name/arg fuzzing with shell metacharacters never changes the spawned argv | Unit |
| Path traversal ids and symlink profile folders are rejected | Unit + fixture |
| Zip-slip archive is rejected | Unit |
| Frontend cannot call any non-registered command or use fs/shell APIs (capability test) | E2E |
| CSP blocks inline script | E2E |
| Recipe with forbidden env var fails validation | Unit |
| Delete refuses folders outside the profiles root | Unit |
| No `unsafe`, no `Command::new("sh"|"cmd")` (grep + clippy lints in CI) | CI |
| Icons imported only through `src/icons/index.ts` | Lint |
