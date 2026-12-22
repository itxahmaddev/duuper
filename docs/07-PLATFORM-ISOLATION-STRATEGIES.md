# 07 — Platform Isolation Strategies

The heart of the project. An app's login, cookies and cache live in a data folder. **A clone = the same app started against a different data folder.**

> Items marked **VERIFY** must be tested on a real install during implementation. App behavior changes between versions.

## 1. Choosing a strategy

```
Does the app accept a data-dir flag (Electron/Chromium: --user-data-dir)?
 ├─ yes → Strategy `args`                         (easy, all OS)
 └─ no → Does it read config from standard env paths (APPDATA, XDG_*, HOME)?
        ├─ yes → Strategy `env`                   (medium)
        └─ no → macOS?  → `bundle-copy` (+ HOME env)    (hard)
                Linux?  → `sandbox` firejail/bwrap       (hard, optional)
                Windows?→ Sandboxie-Plus or separate OS user (hard, optional)
                else    → mark Unsupported
```

## 2. Strategy `args`

Pass the profile's data folder through a flag defined in the recipe.

| Case | Command (illustrative) |
|---|---|
| Electron/Chromium, Windows | `"…\Discord.exe" --user-data-dir="C:\…\profiles\discord-1\data"` |
| Electron/Chromium, Linux | `discord --user-data-dir=/home/u/Duuper/profiles/discord-1/data` |
| Electron/Chromium, macOS | run the binary inside the bundle directly: `/Applications/Discord.app/Contents/MacOS/Discord --user-data-dir=…` |
| Telegram Desktop (**VERIFY**) | `Telegram.exe -many -workdir "…\data"` |

Details:
- **macOS:** executing the binary inside `Contents/MacOS` allows several instances without `open -n`. Using `open -n -a App --args …` also works but loses the PID and stdout. Prefer direct exec; fall back to `open -n` if direct exec fails.
- **Single-instance lock:** Electron's `requestSingleInstanceLock` is keyed by the user-data directory, so a different folder gives a separate instance. Apps with their own global mutex/lock file outside the data dir need the `env` or sandbox strategy.
- **Launcher stubs:** some apps start through an updater stub (e.g. Squirrel `Update.exe --processStart`). The recipe should point to the real executable via `exeGlobs`, not the stub, so flags reach the app.
- **Chromium keychain on macOS/Linux:** Chromium-based apps store an encryption key in the OS keychain under the app's name. Clones of the same app share that key item, which is fine functionally (each clone's data is still separate). Adding `--use-mock-keychain` makes a clone fully independent of the keychain, at the cost of weaker at-rest encryption. Make it a recipe option, default **off**.
- **Windows DPAPI:** tokens are encrypted for the current Windows user; clones share the user, so they decrypt fine. Moving a folder to another Windows account breaks decryption (user must log in again).

## 3. Strategy `env`

Redirect the folders the app resolves from environment variables. Add variables only, never remove existing ones.

| OS | Variables set (values under `<dataDir>`) | Notes |
|---|---|---|
| Windows | `APPDATA=<dataDir>\AppData\Roaming`, `LOCALAPPDATA=<dataDir>\AppData\Local` (create folders first) | Do **not** change `USERPROFILE` by default: it breaks many apps (shell folders, GPU caches). Offer it as an advanced recipe flag |
| Linux | `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_CACHE_HOME`, `XDG_STATE_HOME` | Apps that hardcode `~/.appname` ignore these; for them set `HOME=<dataDir>/home` (side effects: ssh keys, git config not found) |
| macOS | `HOME=<dataDir>/home` | Apps read `~/Library/...` from `HOME`. Sandboxed (App Store) apps ignore it. Keychain access still uses the real user keychain |

Limits:
- Apps that call OS APIs for known folders (Windows `SHGetKnownFolderPath`, macOS `NSSearchPathForDirectoriesInDomains`) may ignore env vars. Test each app (**VERIFY**).
- GPU shader caches, fonts and some crash dumps can still land in the real profile; harmless for login isolation.

## 4. Strategy `bundle-copy` (macOS)

For native apps without flags or when a separate Dock identity is wanted.

1. Copy `/Applications/App.app` → `profiles/<id>/bundle/App (Work).app` using APFS clone: `cp -c -R` (instant, almost no disk).
2. Edit `Contents/Info.plist`: set `CFBundleIdentifier` to `<original>.clone.<id>` and `CFBundleName`/`CFBundleDisplayName` to the profile name.
3. Remove quarantine and re-sign ad-hoc: `xattr -cr <bundle>` then `codesign --force --deep --sign - <bundle>`.
4. Launch with `open -n <bundle>` (plus `--args` or `HOME` as the recipe says).
5. Preferences now live under the new bundle id, so the clone is separate even without flags.

Known issues: breaks the original's notarization/hardened-runtime entitlements for some apps; apps with keychain access groups or helper tools tied to the original signature may fail; auto-updaters will not update the copy (show "out of date" badge when the source app version changes and offer **Rebuild copy**).

## 5. Strategy `sandbox` (optional, hard cases)

| OS | Tool | Command idea | Notes |
|---|---|---|---|
| Linux | firejail | `firejail --private=<dataDir>/home <binary>` | Needs firejail installed; replaces `$HOME` with a private directory |
| Linux | bubblewrap | `bwrap --bind <dataDir>/home $HOME --ro-bind / / --dev /dev --proc /proc <binary>` | Rootless, more manual; keep as advanced recipe |
| Windows | Sandboxie-Plus | `Start.exe /box:<id> "<exe>"` | Third-party, user installs it; Duuper only detects and drives it |
| Windows | Separate OS user | Not automated in v1 | Document as manual workaround |

Never bundle or auto-install these tools. Detect, explain, and link to their sites.

## 6. Running-state detection per strategy

| Strategy | How Duuper knows it is running |
|---|---|
| `args` | A process whose command line contains `<dataDir>` |
| `env` | Tracked spawned PID + descendants (`env` isn't visible in command lines) |
| `bundle-copy` | Process executable path starts with the copied bundle path |
| `sandbox` | Sandbox process (firejail/Start.exe) PID + children |

## 7. Taskbar / Dock identity

Clones of one executable group together in the Windows taskbar and Linux docks. v1 mitigation:
- Show the badge color inside Duuper, and per-clone shortcuts named "Discord – Work".
- macOS `bundle-copy` gives true separate Dock icons.
- Later: Windows shortcut with unique `AppUserModelID` (native helper), per-clone icon overlays.

## 8. Support matrix (starting point, **VERIFY** all)

| App | Windows | macOS | Linux | Strategy |
|---|---|---|---|---|
| Discord | ✔ | ✔ | ✔ | args |
| Slack | ✔ | ✔ | ✔ | args |
| Google Chrome / Chromium | ✔ | ✔ | ✔ | args |
| Microsoft Edge | ✔ | ✔ | ✔ | args |
| Telegram Desktop | ✔ | ✔ | ✔ | args (`-workdir`) |
| VS Code | ✔ | ✔ | ✔ | args (`--user-data-dir`, `--extensions-dir`) |
| WhatsApp Desktop (Store) | ✖ | n/a | n/a | Unsupported (MSIX) |
| Zoom | ? | ? | ? | experimental (env/sandbox) |
| Spotify | ? | ? | ? | experimental |

## 9. Verification procedure for a new recipe

1. Launch clone A, sign in with account 1; note files created under `dataDir`.
2. Launch clone B, confirm it starts logged out.
3. Close and reopen both → sessions persist per clone.
4. Launch the original app → still its original account.
5. Check the real profile folder did not change during steps 1–3 (compare modified times).
6. Record the app version tested in the recipe's `verified` field.
