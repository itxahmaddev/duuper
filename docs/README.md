# Duuper — Project Documentation

> Run the same desktop app several times, each with its own account and its own data folder.
> Windows · macOS · Linux · Open source (MIT) · Local-only, no telemetry.
> Built with **Tauri 2 (Rust)** + React for a small, fast app. Icons: `@devigner-ui/icons`.

**Duuper** is the product name. Before a public release, run the name/trademark/domain check in doc 15 §6.

## How to use this pack

Read in this order. Everything needed to build v1.0 is inside.

| # | File | What it answers |
|---|------|-----------------|
| 1 | [docs/01-PRD.md](01-PRD.md) | What are we building, for whom, and why |
| 2 | [docs/02-TRD.md](02-TRD.md) | Tech stack, decisions (ADRs), module design |
| 3 | [docs/03-ARCHITECTURE.md](03-ARCHITECTURE.md) | Processes, IPC, folder layout, flows |
| 4 | [docs/04-FUNCTIONAL-REQUIREMENTS.md](04-FUNCTIONAL-REQUIREMENTS.md) | Numbered requirements + acceptance criteria |
| 5 | [docs/05-NON-FUNCTIONAL-REQUIREMENTS.md](05-NON-FUNCTIONAL-REQUIREMENTS.md) | Performance, reliability, accessibility, i18n |
| 6 | [docs/06-DATA-MODEL-AND-STORAGE.md](06-DATA-MODEL-AND-STORAGE.md) | JSON schemas, folders, migrations |
| 7 | [docs/07-PLATFORM-ISOLATION-STRATEGIES.md](07-PLATFORM-ISOLATION-STRATEGIES.md) | The core idea: how each OS isolates a clone |
| 8 | [docs/08-APP-RECIPES-SPEC.md](08-APP-RECIPES-SPEC.md) | Recipe format so the community can add apps |
| 9 | [docs/09-UI-UX-SPEC.md](09-UI-UX-SPEC.md) | Screens, flows, states (visuals come from your `DESIGN.md`) |
| 10 | [docs/10-SECURITY-AND-PRIVACY.md](10-SECURITY-AND-PRIVACY.md) | Threat model and rules |
| 11 | [docs/11-TESTING-AND-QA.md](11-TESTING-AND-QA.md) | Test pyramid, manual matrix |
| 12 | [docs/12-ROADMAP-AND-MILESTONES.md](12-ROADMAP-AND-MILESTONES.md) | Phases and exit criteria |
| 13 | [docs/13-RISKS-AND-LIMITATIONS.md](13-RISKS-AND-LIMITATIONS.md) | What can go wrong, honest limits |
| 14 | [docs/14-RELEASE-AND-CICD.md](14-RELEASE-AND-CICD.md) | Build, sign, publish, update |
| 15 | [docs/15-OPEN-SOURCE-GUIDE.md](15-OPEN-SOURCE-GUIDE.md) | License, repo layout, community setup |
| 16 | [docs/16-AGENT-BUILD-PROMPT.md](16-AGENT-BUILD-PROMPT.md) | One prompt to hand to a coding agent |
| 17 | [docs/17-ICONS-GUIDE.md](17-ICONS-GUIDE.md) | How to use `@devigner-ui/icons`, license duties, icon map |

Also included: `../crates/duuper-core/recipes/` (4 recipes, schema beside them), `../assets/` (logo SVGs), `../CONTRIBUTING.md`, `../SECURITY.md`, `../LICENSE`, `../NOTICE.md` (icon attribution).

**Not included on purpose:** `DESIGN.md`. Put your own at `docs/DESIGN.md`; the UI spec refers to it.

## One-paragraph summary

An app's login lives in its data folder. Duuper launches an installed app against a different data folder per profile, so every profile is a separate account. How the folder is swapped depends on the app: a command-line flag (Electron/Chromium apps), environment variables (many native apps), a patched app copy (macOS) or a sandbox (hard cases). Each app's method is stored in a small JSON "recipe".

## Status

Milestone M1 (v0.1) is implemented. The crate layout differs from doc 03 §7: Tauri-free logic lives in `crates/duuper-core` so it can be tested without a window, and `src-tauri` holds only the IPC layer.
