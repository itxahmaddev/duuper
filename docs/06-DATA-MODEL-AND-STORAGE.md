# 06 — Data Model and Storage

Production rule: **every schema change ships with a migration.** Files carry `schemaVersion`; on load, migrations run in order and a backup of the old file is kept (`*.bak-v<N>`).

## 1. `config.json`

```json
{
  "schemaVersion": 1,
  "home": "C:\\Users\\Ahmad\\Duuper",
  "theme": "system",
  "language": "en",
  "checkUpdates": true,
  "startOnLogin": false,
  "tosAcknowledged": false,
  "logLevel": "info",
  "recentApps": ["discord", "telegram"],
  "manualApps": [
    { "id": "manual-1", "name": "MyApp", "exePath": "D:\\Tools\\MyApp\\myapp.exe" }
  ]
}
```

## 2. `profiles/<id>/profile.json`

```json
{
  "schemaVersion": 1,
  "id": "discord-1",
  "name": "Work",
  "color": "#6aa8ff",
  "appRef": {
    "recipeId": "discord",
    "exePath": "C:\\Users\\Ahmad\\AppData\\Local\\Discord\\app-1.0.9000\\Discord.exe",
    "bundlePath": null
  },
  "strategy": "args",
  "createdAt": "2026-11-28T16:45:00.000Z",
  "lastLaunchedAt": null,
  "notes": ""
}
```

Notes:
- `exePath` may change after an app update (e.g. Discord's versioned folders). At launch, re-resolve through the recipe's `exeGlobs` first; fall back to the stored path. Update `profile.json` when the resolved path changes.
- `id` is stable and never reused. It is also the folder name.
- `color` is stored as a hex string; the UI maps it to a nearest design token if needed.

## 3. Rust types (source of truth; TypeScript is generated)

```rust
#[derive(Serialize, Deserialize, Clone, specta::Type)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Profile {
    pub schema_version: u32,              // 1
    pub id: ProfileId,                    // newtype, validated: ^[a-z0-9][a-z0-9-]{0,62}$
    pub name: String,                     // trimmed, 1..=40 chars
    pub color: String,                    // ^#[0-9a-fA-F]{6}$
    pub app_ref: AppRef,                  // { recipe_id?, exe_path, bundle_path? }
    pub strategy: StrategyId,             // args | env | bundle-copy | sandbox
    pub created_at: String,               // RFC 3339
    pub last_launched_at: Option<String>,
    #[serde(default)] pub notes: String,  // <= 500 chars
}
```

`ProfileId::try_from(&str)` is the **only** way to build an id from outside input; every path is built from a `ProfileId`, never from a raw string.

## 4. Folder structure per strategy

| Strategy | Layout inside `profiles/<id>/data/` |
|---|---|
| `args` | The app writes everything itself (e.g. Chromium user-data layout) |
| `env` (Windows) | `AppData/Roaming`, `AppData/Local` (used as `APPDATA`, `LOCALAPPDATA`) |
| `env` (Linux) | `config/`, `share/`, `cache/`, `state/` (used as `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_CACHE_HOME`, `XDG_STATE_HOME`) |
| `env` (macOS) | `home/` used as `HOME` (Library lives under it) |
| `bundle-copy` | Bundle in `profiles/<id>/bundle/`, data in `data/` (via args or env) |

## 5. Profile id generation

`<recipeId>-<n>` where `n` is the lowest unused integer for that recipe. For manual apps use `manual-<slug>-<n>`. IDs are validated by the regex above before any filesystem use (path-traversal guard).

## 6. Atomic write helper (required)

```rust
pub fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<(), AppError> {
    let dir = path.parent().ok_or(AppError::PathOutsideHome)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;       // same volume => atomic rename
    serde_json::to_writer_pretty(&mut tmp, value)?;
    tmp.as_file().sync_all()?;                                  // flush to disk
    tmp.persist(path).map_err(|e| e.error)?;                    // atomic replace
    Ok(())
}
```

Guard all writes to one file with a `Mutex` in the service so two commands cannot interleave.

## 7. Migrations

```
src-tauri/src/migrations/
  config/   m0001_init.rs   m0002_add_log_level.rs   ...
  profile/  m0001_init.rs   m0002_add_notes.rs       ...
```

Each migration is a pure function `(old) => new`, has a fixture test (`tests/fixtures/v1/…` → expected v2), and bumps `schemaVersion`. If a file has a **newer** version than the app understands, open it read-only and show "Update Duuper".

## 8. Backup archive format (`.duuper.zip`)

```
manifest.json     { formatVersion, createdAt, profile (profile.json content), appVersion, os }
data/...          the clone's data folder
```

- Import validates `manifest.json`, rejects absolute paths and `..` entries (zip-slip), enforces a size ceiling (default 10 GB, configurable), and always creates a **new** profile id.
- A cross-OS restore is allowed only for the `args` strategy with the same recipe, and shows a warning (some apps encrypt tokens with OS-bound keys, so the session may require login again).
