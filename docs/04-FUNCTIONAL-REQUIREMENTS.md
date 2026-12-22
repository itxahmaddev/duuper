# 04 — Functional Requirements

Priority: **M** must (v1.0), **S** should, **C** could (post-1.0).
Each requirement has an ID used in tests and commits (e.g. `feat(FR-021): ...`).

## A. App discovery

| ID | P | Requirement | Acceptance criteria |
|---|---|---|---|
| FR-001 | M | Detect installed apps on first run and on **Rescan** | Given Discord is installed, it appears in Apps within 5 s of scan start |
| FR-002 | M | Match detected apps to bundled/user recipes | Matched apps show a support level; unmatched show "Unknown, add manually" |
| FR-003 | M | Add an app manually by choosing its executable/bundle | Picker accepts `.exe`, `.app`, or any executable file; invalid file shows an error |
| FR-004 | M | Show support level: Supported, Experimental, Unsupported (with reason) | Store/MSIX, Snap and Mac App Store apps show "Unsupported" and a reason |
| FR-005 | S | Search and filter the app list | Typing filters instantly (< 100 ms) |
| FR-006 | S | Show the isolation method per app (Flag, Env, Copy, Sandbox) | Method label visible on each app card |

## B. Clone (profile) management

| ID | P | Requirement | Acceptance criteria |
|---|---|---|---|
| FR-010 | M | Create a clone from an app: name, badge color | Profile folder and `profile.json` exist; row appears Stopped |
| FR-011 | M | Name rules: 1–40 chars, trimmed, unique per app | Duplicate name shows inline error; empty uses "Clone N" default |
| FR-012 | M | Each clone gets its own data folder under DuuperHome | Folder path shown in a path chip; two clones never share a folder |
| FR-013 | M | Rename and recolor a clone | Changes persist after restart; data folder path does **not** change |
| FR-014 | M | Delete a clone with confirmation showing folder path and size | Running clone cannot be deleted; success removes the folder (or moves it to trash) |
| FR-015 | S | Duplicate a clone's data (copy session to a new clone) | New clone starts with the same login; clearly labeled "copies login data" |
| FR-016 | S | Reorder and group clones by app | Order persists |
| FR-017 | C | Notes field per clone | — |
| FR-018 | C | Pin favorites to top | — |

## C. Launch and lifecycle

| ID | P | Requirement | Acceptance criteria |
|---|---|---|---|
| FR-020 | M | Launch a clone | App window opens using the clone's data folder; first launch is logged out |
| FR-021 | M | Same app can run in several clones at once | Discord #1 and #2 run simultaneously with different logins |
| FR-022 | M | Show Running/Stopped state, updated within 3 s | Closing the app window updates the row |
| FR-023 | M | Stop (graceful) and Force stop | Graceful first; Force stop appears after 3 s if still running |
| FR-024 | M | Launch failure shows reason, command preview and log tail | "Copy diagnostics" copies redacted details |
| FR-025 | M | Original (non-cloned) app keeps working | Launching the normal app uses its normal data and is unaffected |
| FR-026 | S | Launch all / stop all for a group | Confirm dialog if more than 5 |
| FR-027 | S | Remember and show last launched time | Shown as relative time |
| FR-028 | C | Auto-launch selected clones when Duuper starts | Setting per clone |

## D. Isolation strategies

| ID | P | Requirement | Acceptance criteria |
|---|---|---|---|
| FR-030 | M | `args` strategy: pass data dir via flag(s) from the recipe | Works for Electron/Chromium apps on all OS |
| FR-031 | M | `env` strategy: redirect `APPDATA`/`LOCALAPPDATA` (Win), `XDG_*` (Linux), `HOME` (macOS) | Files created by the app land inside the clone folder |
| FR-032 | S | macOS `bundle-copy`: copy `.app`, change bundle id, ad-hoc sign, launch | Two copies appear as separate apps in Dock |
| FR-033 | C | Linux sandbox via firejail or bubblewrap if installed | Shown only when binary present |
| FR-034 | C | Windows Sandboxie-Plus integration if installed | Shown only when detected |
| FR-035 | M | Strategy chosen from recipe per OS; user cannot pick an unsupported one | Unsupported combos hidden |
| FR-036 | S | "Verify isolation" check after first launch | Reports whether files appeared in the clone folder |

## E. Shortcuts and CLI

| ID | P | Requirement | Acceptance criteria |
|---|---|---|---|
| FR-040 | S | Create desktop/start-menu shortcut per clone | Shortcut launches the clone without opening Duuper's main window |
| FR-041 | S | Deep link `duuper://launch/<id>` | Works when Duuper is closed |
| FR-042 | S | CLI `duuper launch <id>` and `duuper list` | Exit code 0 on success, non-zero with message on failure |
| FR-043 | C | Per-clone icon with badge color overlay | Distinguishable in taskbar where OS allows |

## F. Backup and restore

| ID | P | Requirement | Acceptance criteria |
|---|---|---|---|
| FR-050 | S | Export a clone's data folder to a `.zip` | Blocked while running; progress shown |
| FR-051 | S | Import a `.zip` as a new clone | Validates manifest and size; never overwrites existing clone |
| FR-052 | C | Optional password-protected archive | AES via a vetted library |
| FR-053 | M | Warn that backups contain login sessions | Shown before export |

## G. Recipes

| ID | P | Requirement | Acceptance criteria |
|---|---|---|---|
| FR-060 | M | Load bundled recipes at start and validate against schema | Invalid recipe is skipped and logged, app still starts |
| FR-061 | M | Load user recipes from `recipes/user/` | Overrides bundled recipe with the same id |
| FR-062 | S | Recipe editor UI with live validation and "test launch" | Saves valid JSON only |
| FR-063 | S | Import a recipe from file or URL (https only) with a review screen | Shows exact command that would run before saving |
| FR-064 | C | Community recipe index fetched from GitHub | Opt-in, signed index |

## H. Settings

| ID | P | Requirement | Acceptance criteria |
|---|---|---|---|
| FR-070 | M | Change DuuperHome (move or choose empty folder) | Existing profiles moved safely or location rejected |
| FR-071 | M | Theme per `DESIGN.md` (system / light / dark if provided) | Persists |
| FR-072 | S | Start Duuper on login (optional) | Uses OS login item API |
| FR-073 | S | Check for updates automatically (toggle) | Off = zero network calls |
| FR-074 | S | Language selector (English first) | Strings come from locale files |
| FR-075 | M | Terms-of-service notice on first clone creation | Must be acknowledged once |

## I. Help and diagnostics

| ID | P | Requirement | Acceptance criteria |
|---|---|---|---|
| FR-080 | M | About page with version, license, links and **Third-party notices** (includes the icon credit from `NOTICE.md`) | Credit text is visible and matches `NOTICE.md` |
| FR-081 | S | "Copy diagnostics" with OS, app versions, recipes, last errors (redacted) | No usernames or tokens |
| FR-082 | S | Open data folder / open logs | Opens in file manager |
| FR-083 | C | In-app guide for first clone | Dismissible |

## J. Core user flows (acceptance level)

**Flow 1 — first clone**
1. Open Duuper → Apps list shows Discord (Supported).
2. Click **Clone** → dialog → name "Work", pick color → **Create**.
3. Row "Work · Discord" appears Stopped with path chip.
4. Click **Launch** → Discord opens logged out → sign in.
5. Open normal Discord separately → still has the original account.

**Flow 2 — two accounts side by side**
Create "Personal" the same way, launch both, confirm two windows with different accounts, quit Duuper → both apps keep running, reopen Duuper → both show Running.

**Flow 3 — unsupported app**
Select a Microsoft Store app → card shows Unsupported with reason; **Clone** disabled.
