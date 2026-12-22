# 08 — App Recipes Specification

A **recipe** tells Duuper how to find an app and how to isolate it. Recipes are plain JSON so anyone can contribute without touching code (ADR-002).

Files: `resources/recipes/<id>.json` (bundled), `<DuuperHome>/recipes/user/<id>.json` (user). A user recipe with the same `id` overrides a bundled one. JSON Schema: `recipes/recipe.schema.json`.

## 1. Format

```json
{
  "$schema": "./recipe.schema.json",
  "schemaVersion": 1,
  "id": "discord",
  "name": "Discord",
  "category": "chat",
  "homepage": "https://discord.com",
  "detect": {
    "windows": { "exeGlobs": ["%LOCALAPPDATA%\\Discord\\app-*\\Discord.exe"] },
    "macos":   { "bundles": ["/Applications/Discord.app"] },
    "linux":   { "binaries": ["discord", "Discord"], "desktopIds": ["discord.desktop"] }
  },
  "launch": {
    "windows": { "strategy": "args", "args": ["--user-data-dir={dataDir}"] },
    "macos":   { "strategy": "args", "args": ["--user-data-dir={dataDir}"], "execInBundle": true },
    "linux":   { "strategy": "args", "args": ["--user-data-dir={dataDir}"] }
  },
  "support": "experimental",
  "verified": [],
  "notes": "Point exeGlobs at the real exe, not Update.exe. Move to \"supported\" only after a maintainer adds a verified entry (os, appVersion, date)."
}
```

## 2. Fields

| Field | Required | Description |
|---|---|---|
| `schemaVersion` | ✔ | Always `1` for now |
| `id` | ✔ | Lowercase `a-z0-9-`, unique, becomes part of profile ids |
| `name` | ✔ | Display name |
| `category` | – | `chat`, `browser`, `dev`, `media`, `work`, `other` |
| `detect.<os>.exeGlobs` | – | Windows/Linux executable path patterns (env vars and `*` allowed) |
| `detect.macos.bundles` | – | `.app` paths |
| `detect.linux.binaries` / `desktopIds` | – | Names on `PATH` / desktop entries |
| `launch.<os>.strategy` | ✔ | `args` · `env` · `bundle-copy` · `sandbox` |
| `launch.<os>.args` | – | Array of arguments; tokens allowed |
| `launch.<os>.env` | – | Map of env vars to add; tokens allowed |
| `launch.<os>.execInBundle` | – | macOS: run `Contents/MacOS/<binary>` directly |
| `launch.<os>.options` | – | Strategy options, e.g. `{ "mockKeychain": false, "redirectUserProfile": false }` |
| `support` | ✔ | `supported` · `experimental` · `unsupported` |
| `unsupportedReason` | – | Shown when `support` is `unsupported` |
| `verified[]` | – | Which OS/app version a maintainer tested |
| `notes` | – | Shown in the UI as a hint |

## 3. Tokens (allowlist)

| Token | Value |
|---|---|
| `{dataDir}` | `<DuuperHome>/profiles/<id>/data` |
| `{configDir}` `{shareDir}` `{cacheDir}` `{stateDir}` | `env`-strategy subfolders |
| `{profileId}` | profile id |
| `{profileName}` | profile display name (used for bundle names only) |
| `{home}` | the user's real home directory |

Any other `{token}` makes the recipe invalid. Tokens are substituted **after** arguments are split into an array, never concatenated into a shell string.

## 4. Safety rules for recipes

1. No executable code, no pipes, no `;`, no shell.
2. `args` and `env` values are plain strings; control characters are rejected.
3. `exeGlobs` must resolve inside typical install locations or the user must confirm (Settings → "Allow custom paths").
4. Recipes cannot read files, cannot set `PATH`, `LD_PRELOAD`, `DYLD_*`, `NODE_OPTIONS`, `ELECTRON_RUN_AS_NODE`. These env names are rejected.
5. Importing a third-party recipe shows the final command preview and asks for confirmation (FR-063).

## 5. Contribution workflow

1. Copy an existing recipe, change `id`, `name`, detection and launch.
2. Run `pnpm recipes:validate`.
3. Follow the verification procedure in doc 07 §9 on at least one OS.
4. Open a PR with: recipe file, OS + app version tested, short result note (what the clone folder contained).
5. Maintainers merge when the schema passes and one other person confirms, or the app is clearly the same family as an existing recipe.

## 6. Bundled recipes planned for v1.0

`discord`, `slack`, `telegram`, `chrome`, `chromium`, `edge`, `brave`, `vscode`, `teams-classic-electron` (if applicable), `signal` (**VERIFY** support of `--user-data-dir`), `notion`, `zoom` (experimental).

Samples live in `recipes/`.
