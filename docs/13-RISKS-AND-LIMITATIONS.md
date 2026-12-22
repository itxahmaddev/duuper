# 13 — Risks and Limitations

## 1. Risk register

| ID | Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|---|
| R1 | An app ignores the data-dir flag or env vars, so clones share login | Med | High | Recipe verification procedure; "Verify isolation" check; mark app Experimental/Unsupported |
| R2 | App updates change install paths or flags | High | Med | Re-resolve via `exeGlobs` at launch; `verified` versions in recipes; community fixes |
| R3 | macOS re-sign breaks the copied app | Med | Med | Document failures; keep `args`/`env` as preferred; rebuild copy button |
| R4 | Services detect or ban multi-account usage | Med | High (for user) | ToS notice; no spoofing; document risk in README |
| R5 | Accidental deletion of wrong folder | Low | Critical | Realpath guards, confirmation with path, trash first, tests |
| R6 | Process tracking is wrong (launcher stubs) | Med | Low | Command-line match + PID tree; manual "Mark as stopped" fallback |
| R7 | Antivirus flags Duuper (spawns processes, unsigned) | Med | Med | Code signing, FAQ, reproducible builds, open code |
| R8 | Code-signing cost/friction | High | Med | Apply to free OSS signing programs where eligible; document unsigned install steps |
| R9 | Trademark complaints for app names/icons | Low | Med | Read icons from user's install; names used nominatively; no bundled logos |
| R10 | Large disk use from duplicated caches | Med | Low | Show sizes; "Clear cache" action; warn on low disk |
| R11 | Contributor recipes are wrong or unsafe | Med | Med | Schema, no code, command preview, review checklist |
| R12 | Maintainer burnout | Med | High | Small scope, recipes as data, CONTRIBUTING, good-first-issue labels |
| R13 | Tauri/WebView update changes behavior or rendering | Med | Med | Pin Tauri minor, update monthly behind the CI + manual matrix |
| R14 | UI looks different across WebView2 / WKWebView / WebKitGTK | Med | Med | Test in all three each release; avoid bleeding-edge CSS; fallbacks (NFR-024) |
| R15 | Linux WebKitGTK blank window or glitches on some GPU/Wayland setups (**VERIFY**) | Med | Med | Document env workarounds such as `WEBKIT_DISABLE_DMABUF_RENDERER=1`; test Wayland and X11 |
| R16 | Rust learning curve slows development and review | Med | Med | Keep core small and pure; strict clippy; human review of every Rust PR; AI agent writes, human reads |
| R17 | Updater private key lost or leaked | Low | High | Offline backup + GitHub secret; rotate plan documented |
| R18 | Icon package (young, single maintainer, CC BY 4.0 part) changes or disappears | Med | Low | Exact pin, single barrel file, attribution kept, swap = one-file change |
| R19 | Windows 10 machines without WebView2 runtime | Low | Low | Installer bootstraps it (needs internet) or ship the offline variant |

## 2. Known technical limitations (be honest in the README)

1. **Store / sandboxed apps are unsupported in v1.0:** Microsoft Store (MSIX), Mac App Store, Snap, most Flatpaks. They control their own data location and often block flags and env changes.
2. **Apps with a global lock outside the data dir** (named mutex, fixed socket) may refuse a second instance. Needs sandbox or another OS user.
3. **Hardware-bound logins** (device IDs, TPM-bound tokens) can be shared across clones; a service may treat clones as the same device.
4. **Taskbar/Dock grouping:** clones of one exe group together on Windows and many Linux desktops.
5. **Windows `USERPROFILE` redirect is off by default**, so apps that store data in fixed profile paths may leak.
6. **Cross-OS restore** of backups often forces a new login because tokens are encrypted with OS-bound keys.
7. **Linux Wayland/X11 differences** can affect shortcut icons and window grouping.
8. **Running-state detection** is best-effort for `env` and launcher-stub apps.
9. **macOS bundle copies** do not auto-update; a source update requires **Rebuild copy**.
10. **Anti-cheat and DRM software** may flag modified environments; not supported.

## 3. Assumptions to validate early (spike list, do in M1–M3)

| # | Spike | Pass condition |
|---|---|---|
| S1 | Discord + `--user-data-dir` runs two instances on Windows | Two windows, different logins |
| S2 | Same on macOS via direct exec of `Contents/MacOS/Discord` | Same |
| S3 | Telegram `-many -workdir` | Two accounts side by side |
| S4 | Process detection by command line on all OS | Running state correct within 3 s |
| S5 | Windows env redirect on one non-Electron app | Files land in clone folder |
| S6 | macOS bundle-copy of one app with ad-hoc signing | Launches, separate prefs |
| S7 | Zip export/import of a 1 GB folder | Under 60 s, no memory spike (streams) |
| S8 | Empty Tauri app built on Win/macOS/Linux | Installer sizes and idle memory (incl. WebView) meet doc 02 §8 or deviations are recorded |
| S9 | `tauri-driver` E2E with the fake app on Windows and Linux | Create → launch → stop → delete passes in CI |
| S10 | Icon barrel (20 icons) builds and renders in all three WebViews | Visual check; bundle size delta recorded |

If S1 fails on a given app, change that app's recipe; if S1 and S2 fail broadly, revisit the whole approach before building more UI.

## 4. What this product will never do

- Spoof device identity, IP, or fingerprints.
- Store or read passwords/tokens.
- Bypass paywalls, licenses or device limits.
- Modify the original installed app.
