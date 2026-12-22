# 14 — Release and CI/CD (Tauri 2)

## 1. Versioning
SemVer. `0.x` until the M-requirements are done, then `1.0.0`. Conventional Commits (`feat(FR-021): …`, `fix: …`). The version lives in `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and `package.json`; a script (`pnpm version:sync`) keeps them equal and CI fails if they differ. Data-schema changes always bump a migration number, independent of the app version.

## 2. Branching
`main` = always releasable. Short-lived feature branches, squash merge, PR must pass CI. Tags `vX.Y.Z` trigger release builds.

## 3. CI workflow (`.github/workflows/ci.yml`) — outline

```yaml
name: ci
on: [push, pull_request]
jobs:
  check:
    strategy:
      fail-fast: false
      matrix: { os: [ubuntu-22.04, windows-latest, macos-latest] }
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - name: Linux build deps
        if: startsWith(matrix.os, 'ubuntu')
        run: |
          sudo apt-get update
          sudo apt-get install -y libwebkit2gtk-4.1-dev build-essential curl wget file \
            libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev patchelf
      - uses: dtolnay/rust-toolchain@stable
        with: { components: "rustfmt, clippy" }
      - uses: Swatinem/rust-cache@v2
        with: { workspaces: "src-tauri -> target" }
      - uses: pnpm/action-setup@v4
      - uses: actions/setup-node@v4
        with: { node-version: 20, cache: pnpm }
      - run: pnpm install --frozen-lockfile
      - run: pnpm lint && pnpm typecheck && pnpm test:ui     # ESLint, tsc, Vitest
      - run: pnpm recipes:validate                            # JSON Schema over resources/recipes
      - run: cargo fmt --manifest-path src-tauri/Cargo.toml --check
      - run: cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
      - run: cargo test --manifest-path src-tauri/Cargo.toml
      - run: pnpm test:ui-e2e                                 # Playwright against Vite with mocked IPC
      - name: WebDriver E2E (Windows and Linux only)
        if: matrix.os != 'macos-latest'
        run: pnpm test:e2e-tauri                              # tauri-driver + fake-app
  supply-chain:
    runs-on: ubuntu-22.04
    steps:
      - uses: actions/checkout@v4
      - uses: EmbarkStudios/cargo-deny-action@v2             # licenses, advisories, bans
      - run: pnpm audit --prod
      - run: test -f NOTICE.md                                # icon attribution must exist
```

Notes:
- Linux WebDriver tests need a virtual display (`xvfb-run`); keep them in a separate step.
- macOS has no WebDriver path for Tauri; the macOS leg runs Rust tests, UI tests with mocked IPC, and a build.

## 4. Release workflow (`release.yml`) — outline

Use the official `tauri-apps/tauri-action` to build and attach installers.

```yaml
on: { push: { tags: ['v*'] } }
jobs:
  release:
    strategy:
      matrix:
        include:
          - { os: windows-latest, args: "" }
          - { os: macos-latest,   args: "--target universal-apple-darwin" }
          - { os: ubuntu-22.04,   args: "" }
    runs-on: ${{ matrix.os }}
    steps:
      - checkout, Linux deps, rust toolchain (add both mac targets for universal), pnpm, node, install
      - uses: tauri-apps/tauri-action@v0
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
          TAURI_SIGNING_PRIVATE_KEY: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY }}
          TAURI_SIGNING_PRIVATE_KEY_PASSWORD: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY_PASSWORD }}
          # optional OS code-signing secrets (see section 6)
        with:
          tagName: ${{ github.ref_name }}
          releaseName: "Duuper ${{ github.ref_name }}"
          releaseDraft: true
          includeUpdaterJson: true
          args: ${{ matrix.args }}
  checksums:
    needs: release
    steps: download assets, generate SHA-256, upload SHA256SUMS.txt
```

## 5. Build targets

| OS | Targets | Notes |
|---|---|---|
| Windows | NSIS installer (x64), optional MSI; ARM64 later | Per-user install, no admin. WebView2 handled by installer (`downloadBootstrapper` by default; `offlineInstaller` makes the installer much bigger) |
| macOS | `.app` + DMG, universal (Intel + Apple Silicon), updater `.app.tar.gz` | |
| Linux | `.deb`, `.rpm`, **AppImage** (x64; arm64 best effort) | deb/rpm depend on the system WebKitGTK 4.1 (small). AppImage bundles WebKitGTK (much larger) |

`tauri.conf.json` essentials: `productName: "Duuper"`, `identifier: "io.github.<user>.duuper"`, `bundle.icon` from `build/` (logo B), `bundle.createUpdaterArtifacts: true`, `plugins.updater` (`pubkey`, `endpoints: ["https://github.com/<user>/<repo>/releases/latest/download/latest.json"]`), `plugins.deep-link` scheme `duuper`, CSP from doc 02 §6.

## 6. Signing — two separate things

**A. Update signing (required for the updater, free).** Generate once with `pnpm tauri signer generate`. Keep the private key in GitHub secrets and an offline backup. **If you lose it you cannot ship updates to existing installs.** Put the public key in `tauri.conf.json`.

**B. OS code signing (optional but strongly recommended).**

| OS | Reality | Plan |
|---|---|---|
| Windows | Unsigned installers trigger SmartScreen warnings | Apply to a free OSS signing program (for example SignPath Foundation; verify current eligibility) or buy an OV/EV certificate later. Until then document "More info → Run anyway" |
| macOS | Notarization needs a paid Apple Developer account | Unsigned: document `xattr -dr com.apple.quarantine /Applications/Duuper.app`. Paid: sign + notarize via `tauri-action` with Apple secrets |
| Linux | No signing required | Publish SHA-256 checksums; optionally sign them with GPG |

Secrets only as GitHub encrypted secrets, never in the repo.

## 7. Auto-update
- `tauri-plugin-updater` checks `latest.json` on GitHub Releases, only if enabled in Settings (off = zero network calls).
- Check on start and every 24 h; download in the background; prompt "Restart to update".
- deb/rpm installs update through the system package manager: show a link instead of in-app update.
- Channels: stable (`latest`), optional beta by separate endpoint.

## 8. Release checklist

1. CI green on `main`; manual matrix done (doc 11); spike results recorded (doc 13).
2. Update `CHANGELOG.md`, run `pnpm version:sync`, regenerate `THIRD_PARTY_LICENSES.md` (`cargo about` + `license-checker`), confirm `NOTICE.md` is current.
3. Tag `vX.Y.Z`, wait for the workflow, review the draft release (check installer sizes against doc 02 §8).
4. Smoke-install each artifact on a clean VM (Windows 10 + 11, macOS, Ubuntu, Fedora). On Windows 10 confirm the WebView2 bootstrap works.
5. Publish release, post announcement, monitor issues for 48 h.
6. Hotfix path: branch from tag, fix, tag `vX.Y.Z+1`.

## 9. Distribution extras (later)
winget manifest, Homebrew cask, AUR package. Flathub: a Flatpak sandbox cannot freely start host apps, so it probably does not fit this product.
