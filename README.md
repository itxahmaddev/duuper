<p align="center"><img src="assets/logo-app-icon.svg" width="96" alt="Duuper logo"></p>

<h1 align="center">Duuper</h1>

<p align="center">Run the same desktop app several times, each with its own account and data folder.</p>

<p align="center">
  <a href="https://github.com/itxahmaddev/duuper/actions/workflows/ci.yml"><img src="https://github.com/itxahmaddev/duuper/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT"></a>
</p>

> **Status: 0.1.0 preview.** The core works against a test app on Windows, macOS and Linux.
> The bundled app recipes still need verification on real installs.

## Features

- Separate logins: each clone starts the app against its own data folder.
- Launch, stop and see which clones are running.
- Apps keep running after you close Duuper.
- Local only: no accounts, no telemetry, no network calls.
- Built with Tauri 2: a Rust core and a React UI.

## Install

Download from [Releases](https://github.com/itxahmaddev/duuper/releases). Builds are not code signed yet:

- **Windows:** run the installer; on the SmartScreen prompt choose "More info", then "Run anyway".
- **macOS:** move Duuper to Applications, then run `xattr -dr com.apple.quarantine /Applications/Duuper.app`.
- **Linux:** install the `.deb` or `.rpm`, or run the `.AppImage`.

## Quick start

1. Open **Apps** and press **Clone** on an installed app.
2. Give the clone a name and color.
3. Press **Launch** and sign in with your second account.

## Supported apps

| App | Status | Recipe |
|---|---|---|
| Google Chrome | Supported by design, unverified here | [chrome.json](crates/duuper-core/recipes/chrome.json) |
| Discord | Experimental | [discord.json](crates/duuper-core/recipes/discord.json) |
| Telegram Desktop | Experimental | [telegram.json](crates/duuper-core/recipes/telegram.json) |
| Visual Studio Code | Experimental | [vscode.json](crates/duuper-core/recipes/vscode.json) |

Add your own in `~/Duuper/recipes/user/`, or send a pull request.

## How it works

An app's login lives in its data folder. Duuper starts the installed app with a flag that points it at
a folder of its own, described by a small JSON recipe. It never reads that folder's contents, injects
into the app or modifies it. See [isolation strategies](docs/07-PLATFORM-ISOLATION-STRATEGIES.md).

## Limitations

- Only apps that accept a data folder flag work today.
- Microsoft Store, Snap, Flatpak and Mac App Store builds are not supported.
- Not yet built: automatic detection of other apps, manual add, env and bundle-copy strategies,
  shortcuts, backup, settings and updates. See the [roadmap](docs/12-ROADMAP-AND-MILESTONES.md).

## Build from source

You need Rust (see `rust-toolchain.toml`), Node 22+, pnpm 10 and the
[Tauri prerequisites](https://tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm tauri dev      # run
pnpm tauri build    # installers in target/release/bundle
```

Set `DUUPER_HOME` to keep clone data somewhere other than `~/Duuper`.

## Privacy and terms

Duuper has no accounts, analytics or telemetry, and never reads your passwords, tokens or messages.
Running multiple accounts may violate some services' terms. Use at your own risk and follow each app's terms.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md), the [Code of Conduct](CODE_OF_CONDUCT.md) and
[SECURITY.md](SECURITY.md). Design documents are in [docs/](docs/README.md).

## License

[MIT](LICENSE). Icon attribution is in [NOTICE.md](NOTICE.md).
