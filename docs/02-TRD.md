# 02 — Technical Requirements Document (TRD)

> Revision 2: the shell changed from Electron to **Tauri 2 (Rust core)** to get a small, fast app. Icons come from **`@devigner-ui/icons`**. All other docs were updated to match.

## 1. Technology stack

| Layer | Choice | Why |
|---|---|---|
| App shell + backend | **Tauri 2** with a **Rust** core | Small installers, low idle memory, no bundled Node/Chromium, memory-safe process/file code |
| Backend language | Rust (stable, pinned in `rust-toolchain.toml`), edition 2021+ | Core logic (detect, launch, monitor, delete) lives here |
| UI | React 18 + TypeScript (strict) + Vite | Ahmad's existing UI skills; runs in the OS WebView |
| UI data | React Query over Tauri `invoke` + small Zustand store for UI-only state | Clear cache invalidation after commands |
| Styling | CSS variables from `docs/DESIGN.md` | One token set for all pages |
| **Icons** | **`@devigner-ui/icons`** (React, tree-shakable) | Requested; 2,496 symbols, 5 styles, 24×24 grid. See doc 17 |
| Type sharing | Rust types → generated TypeScript (`specta` + `tauri-specta`; fallback `ts-rs`) | One source of truth for the IPC contract |
| Rust validation | `serde` + `schemars` (generates JSON Schema) + `jsonschema` crate | Recipes validated at load and in CI |
| Storage | JSON files, atomic writes, `schemaVersion` | See doc 06 |
| Process inspection | `sysinfo` crate | Cross-platform command line, exe path, kill, no shelling out to `ps`/WMI |
| Safe delete | `trash` crate, then guarded `remove_dir_all` | Undo window, fewer disasters |
| Zip | `zip` crate with `enclosed_name()` | Zip-slip protection built in |
| Packaging | Tauri bundler | NSIS (Win), DMG/.app (mac), deb + rpm + AppImage (Linux) |
| Updates | `tauri-plugin-updater` + GitHub Releases (`latest.json`) | Needs an update-signing key (separate from OS code signing) |
| Plugins used | single-instance, deep-link, updater, dialog, autostart, opener | **Not** used: `shell` (we spawn from Rust ourselves) |
| Tests | `cargo test` (unit/integration), Vitest (UI logic), Playwright with mocked IPC (UI), `tauri-driver` WebDriver (E2E on Windows/Linux) | See doc 11 |
| Lint | `cargo fmt`, `cargo clippy -D warnings`, `cargo deny`, `cargo audit`, ESLint, Prettier, `tsc --noEmit` | Clean-code gate |
| Package managers | cargo + pnpm | |

### Why Tauri (and what it costs) — be honest

| | Tauri 2 (chosen) | Electron (previous plan) |
|---|---|---|
| Installer size | Typically a few MB to ~15 MB (measure in spike S8) | ~80–150 MB |
| Idle memory | Rust process is tiny; **the OS WebView adds its own processes**, so measure the total | Chromium + Node always bundled |
| Startup | Fast | Slower |
| Rendering | **Different engine per OS**: WebView2 (Windows), WKWebView (macOS), WebKitGTK (Linux) | Same Chromium everywhere |
| Backend language | Rust (steeper learning curve, strict compiler) | TypeScript/Node (Ahmad's daily stack) |
| E2E tooling | `tauri-driver` supports Windows and Linux; **not macOS** (verify) | Playwright works everywhere |
| Ecosystem | Smaller | Huge |

Consequences accepted: UI must be tested in all three WebViews; Linux needs WebKitGTK 4.1 installed (deb/rpm declare it); macOS UI E2E is mocked/manual; the Rust code must be reviewed carefully because it does the risky work (spawning processes, deleting folders). Using an AI coding agent is fine, but **every Rust PR gets read by a human** before merge.

Alternative rejected: Electron (kept as fallback if WebView inconsistencies become a maintenance burden).

## 2. Architecture decision records (ADRs)

| ID | Decision | Reason | Trade-off |
|---|---|---|---|
| ADR-001 | Tauri 2 + Rust core, React UI | Small and fast; memory-safe backend | Rust learning curve; WebView differences |
| ADR-002 | Recipes are **declarative JSON**, never code | Safe community PRs; no remote code execution | Complex apps may need a new strategy in core |
| ADR-003 | Isolation = redirect the app's data dir, not virtualization | Light, no admin rights | Weaker than VM/sandbox; hardcoded paths can leak |
| ADR-004 | No shell: `std::process::Command` with an argv array; never `sh -c`, `cmd /c`, or PowerShell strings | Prevents command injection | Per-OS arg building |
| ADR-005 | JSON files, no database | Few records, easy backup/migrations | Not for >10k records (not needed) |
| ADR-006 | Per-profile folder is self-contained | Backup/move/delete = one folder | Caches duplicate disk use |
| ADR-007 | Process tracking by data-dir match + PID tree via `sysinfo` | Launchers often exit and hand off | Best-effort for env-based apps |
| ADR-008 | Isolation strategies are trait objects behind one `IsolationStrategy` trait | New tricks without touching UI | Slight indirection |
| ADR-009 | No telemetry; only network call is the optional update check | Privacy, trust | Less usage data |
| ADR-010 | Rust types generate the TS types | Contract can't drift | Build step |
| ADR-011 | Icons only via a single wrapper module, package version **pinned exactly** | Package is young; license has attribution duty | One extra file |
| ADR-012 | Use the system WebView (no bundled Chromium/CEF) | Size | Cross-engine CSS testing |
| ADR-013 | `#![forbid(unsafe_code)]` in the crate; the only exception is an isolated, reviewed module if icon extraction truly needs it | Safety is the point of Rust | Graceful-close on Windows uses `taskkill` (no FFI) |

## 3. Module design

### 3.1 Rust backend (`src-tauri/`)

```
src-tauri/
  Cargo.toml, tauri.conf.json, rust-toolchain.toml, deny.toml
  capabilities/default.json        minimal permissions for the main window
  resources/recipes/*.json         bundled recipes (embedded as resources)
  src/
    main.rs                        entry; decides GUI vs headless CLI
    lib.rs                         builds the Tauri app, registers plugins/commands/state
    error.rs                       AppError (thiserror) -> serializable {code,message}
    model.rs                       Profile, Recipe, DetectedApp, LaunchPlan... (serde + specta)
    paths.rs                       DuuperHome, safe path resolution, id validation
    commands/                      thin #[tauri::command] fns, one file per domain
      apps.rs profiles.rs settings.rs logs.rs shortcuts.rs backup.rs
    services/
      config.rs                    config.json, migrations, atomic writes
      recipes.rs                   load/validate/merge bundled + user recipes
      detection/{mod,windows,macos,linux}.rs
      profiles.rs                  CRUD, folder creation, safe delete
      launcher.rs                  build plan -> spawn detached -> record
      monitor.rs                   sysinfo polling, emits state events
      shortcuts.rs                 .lnk / .desktop / .app wrapper + deep link
      backup.rs                    export/import zip with manifest
      icons.rs                     read app icons from the real install (best effort)
      logging.rs                   tracing + rolling file, redaction
    strategies/
      mod.rs                       trait IsolationStrategy + registry
      args.rs  env.rs  bundle_copy.rs (cfg macos)  sandbox_linux.rs  sandbox_windows.rs
    migrations/{config,profile}/   numbered migration fns + fixtures
```

Commands are thin: validate input, call a service, map errors. Business logic stays in `services/` and `strategies/` so it can be unit-tested without Tauri.

### 3.2 Frontend (`src/`)

```
src/
  main.tsx, App.tsx, routes
  pages/{Clones,Apps,Backups,Settings}/
  components/                      Button, Dialog, PathChip, StatusDot, EmptyState, ...
  icons/index.ts                   the ONLY file allowed to import @devigner-ui/icons
  lib/api.ts                       typed wrappers over generated bindings
  hooks/                           useProfiles, useApps, useLaunch ... (React Query)
  locales/en.json
  styles/tokens.css                variables from DESIGN.md
  bindings.ts                      GENERATED from Rust (do not edit)
```

### 3.3 Core types (Rust)

```rust
pub struct DetectedApp {
    pub recipe_id: Option<String>,
    pub name: String,
    pub exe_path: PathBuf,
    pub bundle_path: Option<PathBuf>,    // macOS .app
    pub version: Option<String>,
    pub source: DetectSource,            // Registry|StartMenu|Applications|DesktopFile|Manual
    pub support: SupportLevel,           // Supported|Experimental|Unsupported
    pub unsupported_reason: Option<String>,
}

pub struct Profile {
    pub schema_version: u32,
    pub id: ProfileId,                   // validated newtype: ^[a-z0-9][a-z0-9-]{0,62}$
    pub name: String,                    // 1..=40, trimmed
    pub color: String,                   // #rrggbb
    pub app_ref: AppRef,
    pub strategy: StrategyId,
    pub created_at: String,              // RFC 3339
    pub last_launched_at: Option<String>,
    pub notes: String,
}

pub struct LaunchPlan {                  // pure data, trivially unit-testable
    pub file: PathBuf,
    pub args: Vec<OsString>,
    pub env: BTreeMap<String, String>,   // additions only
    pub cwd: Option<PathBuf>,
}

pub trait IsolationStrategy: Send + Sync {
    fn id(&self) -> StrategyId;
    fn supports(&self, os: Os, spec: &LaunchSpec) -> bool;
    fn prepare(&self, p: &Profile, ctx: &Ctx) -> Result<(), AppError>;       // mkdir, copy bundle...
    fn build_plan(&self, p: &Profile, spec: &LaunchSpec, ctx: &Ctx)
        -> Result<LaunchPlan, AppError>;                                      // PURE, no IO
    fn cleanup(&self, p: &Profile, ctx: &Ctx) -> Result<(), AppError>;       // on delete
}
```

**Rule:** `build_plan` performs no IO. Every command line is covered by unit tests that assert the exact `argv`.

## 4. Key algorithms

### 4.1 Launch
1. Load profile + recipe, pick the strategy for the current OS.
2. `prepare`: create `<profile>/data` (mode `0700` on Unix), strategy-specific setup.
3. `build_plan`; substitute allowlisted tokens (`{dataDir}`, `{configDir}`, `{cacheDir}`, `{profileId}`, `{home}`) **per argv item**.
4. Spawn with `std::process::Command::new(file).args(args).envs(env)`, stdin null, stdout/stderr to `logs/launch.log`.
   - Unix: `.process_group(0)` so the app survives Duuper exiting and ignores its Ctrl-C.
   - Windows: `creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP)`.
5. A small reaper thread `wait()`s on the child while Duuper runs (prevents zombies on Unix). Update `last_launched_at`, register with the monitor.

### 4.2 Running-state detection
- Use `sysinfo` with only the fields needed (cmd, exe, parent) refreshed every 2 s while the window is visible, 10 s when hidden.
- `args`: a process whose command line contains the profile's data dir.
- `env`: follow the spawned PID and its descendants (env vars are not part of the command line).
- `bundle-copy`: exe path starts with the copied bundle path.
- Emit `profiles://state` events only when something changed.

### 4.3 Stop
- Graceful: Unix `SIGTERM` (via `sysinfo`'s `kill_with`); Windows `taskkill /PID <pid> /T` **without** `/F` (spawned with an argv array).
- After 3 s offer **Force stop**: `SIGKILL` / `taskkill /F`.
- Act only on PIDs in the tracked tree, never by image name.

### 4.4 Safe delete
1. `canonicalize` the folder; require it to be inside `<DuuperHome>/profiles/`.
2. Reject if `symlink_metadata` says symlink, or if the profile is running.
3. Move to the OS trash (`trash` crate); fall back to `remove_dir_all` only after re-checking the path.

### 4.5 Detection per OS
| OS | Sources |
|---|---|
| Windows | Registry `Uninstall` keys via `winreg` (HKLM, HKCU, WOW6432Node), Start Menu `.lnk` targets, `%LOCALAPPDATA%\Programs`, recipe `exeGlobs` via `glob` |
| macOS | `/Applications`, `~/Applications`, parse `Contents/Info.plist` with the `plist` crate |
| Linux | `.desktop` files (`/usr/share/applications`, `~/.local/share/applications`), Flatpak/Snap exports (marked unsupported), `which` for recipe `binaries` |

Run detection on a blocking thread (`spawn_blocking`) and stream results to the UI so a slow disk never freezes the window.

### 4.6 Headless CLI and deep link
`duuper launch <id>` and `duuper://launch/<id>` call the same `launcher` service. `main.rs` parses args with `clap` **before** creating any window; for `launch` it runs headless and exits (tiny, instant). If the GUI is already open, the single-instance plugin forwards the request to it.

## 5. IPC contract (frontend → Rust)

Commands return `Result<T, AppError>`; `AppError` serializes to `{ code, message }`. All inputs are typed structs validated in Rust (length, regex, path checks); the frontend never builds paths or commands.

| Command | Input | Output |
|---|---|---|
| `apps_list` | — | `Vec<DetectedApp>` |
| `apps_add_manual` | `{ path }` | `DetectedApp` |
| `profiles_list` | — | `Vec<ProfileView>` |
| `profiles_create` | `{ app_key, name, color }` | `Profile` |
| `profiles_update` | `{ id, name?, color? }` | `Profile` |
| `profiles_launch` | `{ id }` | `{ pid? }` |
| `profiles_stop` | `{ id, force }` | `()` |
| `profiles_delete` | `{ id }` | `()` |
| `profiles_open_folder` | `{ id }` | `()` |
| `profiles_backup` / `profiles_restore` | `{ id, dest }` / `{ archive }` | `{ bytes }` / `Profile` |
| `shortcuts_create` | `{ id, kind }` | `{ path }` |
| `settings_get` / `settings_set` | patch | settings |
| `logs_read` | `{ id, lines }` | `Vec<String>` |
| event `profiles://state` | — | running-state diffs |

Error codes: `APP_NOT_FOUND`, `UNSUPPORTED_APP`, `PROFILE_RUNNING`, `PATH_OUTSIDE_HOME`, `SPAWN_FAILED`, `RECIPE_INVALID`, `PERMISSION_DENIED`, `DISK_FULL`, `NOT_FOUND`.

Dialogs (pick folder/file, save archive) use `tauri-plugin-dialog`; the paths come back to Rust, which re-validates them.

## 6. Tauri security configuration (required)

- **Capabilities:** one capability file for the `main` window granting only: custom app commands, `dialog:allow-open`, `dialog:allow-save`, event listen. No `fs`, `shell`, or `http` permissions for the frontend.
- **CSP** in `tauri.conf.json`: `default-src 'self'; img-src 'self' data: asset:; style-src 'self'; script-src 'self'; connect-src ipc: http://ipc.localhost`. No remote scripts, no CDN fonts or icons.
- `asset:` protocol scoped to the Duuper cache folder (extracted app icons) only.
- Navigation locked to the app origin; external links open through `tauri-plugin-opener` after an `https:` allowlist check.
- Updater endpoint and public key set in `tauri.conf.json`; update artifacts are signature-verified.

## 7. Environment and tooling

| Need | Version / note |
|---|---|
| Rust | stable, pinned (`rust-toolchain.toml`), components `rustfmt`, `clippy` |
| Node + pnpm | Node 20 LTS+, pnpm 9+ |
| Tauri CLI | `@tauri-apps/cli` v2 as a dev dependency |
| Windows build | MSVC build tools; WebView2 runtime (installer can bootstrap it) |
| macOS build | Xcode command line tools |
| Linux build deps | `libwebkit2gtk-4.1-dev`, `build-essential`, `libssl-dev`, `libxdo-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `patchelf` (per Tauri v2 prerequisites; re-check on upgrade) |

## 8. Performance budget (targets, confirm in spike S8)

| Item | Target |
|---|---|
| Installer size | Windows NSIS < 15 MB, macOS DMG < 15 MB, deb/rpm < 15 MB (AppImage larger: it bundles WebKitGTK) |
| Cold start to interactive | < 1 s on a mid laptop |
| Idle memory, **Duuper + its WebView combined** | < 150 MB |
| Idle CPU | < 1% |
| Render 50 profiles | < 50 ms |
| Create profile | < 300 ms (excluding macOS bundle copy) |
| Headless `duuper launch` | < 150 ms to spawn |

## 9. Definition of done (per feature)

- `cargo fmt`, `cargo clippy -D warnings`, `cargo test` pass; `tsc --noEmit` and ESLint pass.
- No `unsafe` (ADR-013), no `unwrap()`/`expect()` on user-influenced values in non-test code.
- Pure logic covered by unit tests; one integration/E2E path per user story where tooling allows.
- Works on all three OS or is gated with a clear "not supported on <OS>" state.
- Errors surface with a human message and a "copy details" action.
- No secrets; no network calls outside the update check.
- Icons imported only through `src/icons/index.ts` (doc 17).
