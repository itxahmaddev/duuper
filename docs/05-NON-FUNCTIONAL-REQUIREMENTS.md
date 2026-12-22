# 05 — Non-Functional Requirements

| ID | Area | Requirement | Measure |
|---|---|---|---|
| NFR-001 | Performance | Cold start | < 1 s to interactive (mid laptop, SSD) |
| NFR-002 | Performance | Idle CPU / RAM | < 1% CPU; < 150 MB RAM for Duuper **plus its WebView processes combined** |
| NFR-003 | Performance | UI never blocks on disk/process work | All IO async; long tasks show progress |
| NFR-004 | Reliability | No data loss on crash | JSON writes are atomic (write temp + fsync + rename); `.bak` kept for `config.json` |
| NFR-005 | Reliability | App never kills processes it did not start | Stop acts on tracked PID tree only |
| NFR-006 | Reliability | Recipe errors never crash the app | Invalid recipe skipped + logged |
| NFR-007 | Compatibility | OS support | Windows 10 21H2+/11 (WebView2 runtime, installer bootstraps it), macOS 12+ (WKWebView), Ubuntu 22.04+/Fedora 39+/Arch (needs WebKitGTK 4.1; x64); arm64 for macOS and Linux as best effort |
| NFR-008 | Compatibility | Display | 1280×720 minimum, HiDPI, 100–200% scaling |
| NFR-009 | Security | See doc 10 | Hardening checklist passes |
| NFR-010 | Privacy | No telemetry, no accounts | Only network call is the optional update check |
| NFR-011 | Usability | First clone within 2 minutes | Measured in manual usability test with 3 people |
| NFR-012 | Accessibility | Keyboard-only use and screen readers | All actions reachable by keyboard; visible focus; labels on icon buttons; contrast ≥ 4.5:1 |
| NFR-013 | Accessibility | Respect `prefers-reduced-motion` | Animations disabled or reduced |
| NFR-014 | Internationalization | Strings externalized | No literals in components; locale files; date/number via `Intl` |
| NFR-015 | Maintainability | Code quality | Rust: `fmt`, `clippy -D warnings`, no `unsafe`, no `unwrap` on user data. TS: strict, ESLint clean. Files < 300 lines; strategies behind one trait |
| NFR-016 | Maintainability | Test coverage | ≥ 80% on `strategies/` and `paths.rs`; ≥ 60% overall |
| NFR-017 | Portability | Data portability | Clone folder + `profile.json` can be zipped and moved |
| NFR-018 | Disk use | Clear visibility of space | Size shown per clone; warn if < 2 GB free on target disk |
| NFR-019 | Upgradability | Safe migrations | Every schema change has a numbered migration, tested with fixtures from older versions |
| NFR-020 | Observability | Debuggability | Rotating logs, "Copy diagnostics", log level setting |
| NFR-021 | Packaging | Installer size | Windows/macOS/deb/rpm < 15 MB each (measure in spike S8); AppImage larger because it bundles WebKitGTK |
| NFR-022 | Licensing | Third-party licenses | `THIRD_PARTY_LICENSES.md` generated in CI; `NOTICE.md` carries the CC BY 4.0 icon credit and is shown in About |
| NFR-023 | Legal | Trademarks | App icons of third-party apps are read from the user's own install at runtime; none are bundled |
| NFR-024 | Rendering | Cross-WebView consistency | UI looks the same in WebView2, WKWebView and WebKitGTK; no CSS feature used without a fallback for the oldest supported engine |
| NFR-025 | Safety | Memory/process safety | `#![forbid(unsafe_code)]`; spawn only with argv arrays |

## Quality gates (CI must pass to merge)

1. `cargo fmt --check` and `cargo clippy -D warnings` clean.
2. `tsc --noEmit`, ESLint and Prettier clean.
3. `cargo test` and UI tests pass; coverage thresholds met.
4. UI flow tests (mocked IPC) on all three OS; real-backend E2E (create → launch fake app → stop → delete) on Windows and Linux; macOS verified manually.
5. `cargo deny check` and `pnpm audit --prod` show no high/critical issues (or a documented exception).
6. `NOTICE.md` present.
6. All bundled recipes validate against `recipe.schema.json`.
