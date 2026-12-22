# 16 — Build Prompt for a Coding Agent

Copy everything inside the block below into your coding agent (Claude Code, Cursor, etc.) with this documentation folder available in the repo under `/docs`. Run it **milestone by milestone**, not all at once.

```text
ROLE
You are a senior Rust + TypeScript engineer building "Duuper", an open-source (MIT)
desktop app that launches installed apps against separate data folders so a user can run
several accounts of the same app side by side on Windows, macOS and Linux.
Core is Rust (Tauri 2). UI is React + TypeScript. The app must be small and fast.

SOURCE OF TRUTH (read first, in order)
docs/01-PRD.md, docs/02-TRD.md, docs/03-ARCHITECTURE.md, docs/04-FUNCTIONAL-REQUIREMENTS.md,
docs/05-NON-FUNCTIONAL-REQUIREMENTS.md, docs/06-DATA-MODEL-AND-STORAGE.md,
docs/07-PLATFORM-ISOLATION-STRATEGIES.md, docs/08-APP-RECIPES-SPEC.md,
docs/09-UI-UX-SPEC.md, docs/10-SECURITY-AND-PRIVACY.md, docs/17-ICONS-GUIDE.md,
docs/DESIGN.md (visual rules).
If two documents disagree: DESIGN.md wins for looks, 09 for behavior, 10 for security.

WORKING RULES
1. Work on ONE milestone at a time (docs/12-ROADMAP-AND-MILESTONES.md). Start with M0.
   Before coding a milestone, print a short plan (files to create, order, risks) and wait
   for my "go".
2. Tell the truth. If something in the docs is wrong or unverified (marked VERIFY), test it,
   report the result, and propose a doc fix instead of silently working around it.
3. Rust: stable toolchain pinned, `#![forbid(unsafe_code)]`, no unwrap()/expect() on
   user-influenced values, thiserror for errors, small modules (< 300 lines), pure functions
   for command building. cargo fmt + clippy -D warnings must pass.
4. TypeScript: strict, no `any` without a comment, small components, React Query for
   backend data. Types for commands are GENERATED from Rust; never hand-write them.
5. Simple, necessary validation only, at the command boundary. No extreme validation.
6. Performance: blocking work on spawn_blocking, no blocking the UI thread, no caching layers.
7. Data safety: every stored file has schemaVersion; every change ships a migration with a
   fixture test. Writes are atomic (temp file + sync + rename).
8. Security rules in docs/10 are non-negotiable: argv arrays only (never sh -c / cmd /c),
   path checks against the profiles root, minimal Tauri capabilities, strict CSP, no shell
   plugin for the frontend.
9. Icons: import ONLY from src/icons/index.ts, which re-exports from @devigner-ui/icons
   (pinned exact version). Use the canonical names listed in docs/17. Never use brand/logo
   icons. Keep NOTICE.md and the About-screen credit.
10. Flag any danger or warning immediately (data loss, security, licensing, ToS).
11. Surgical changes: do not rewrite working code unless asked.
12. Every requirement ID you implement goes in the commit message: feat(FR-021): ...

STACK
Tauri 2 + Rust core, React 18 + Vite + TypeScript, React Query, Zustand (UI-only state),
@devigner-ui/icons, sysinfo, serde, schemars + jsonschema, tauri-specta (or ts-rs),
trash, zip, tracing, clap, pnpm + cargo.

DELIVERABLES PER MILESTONE
- Working code on all three OS (or gated with a clear "not supported on <OS>" state)
- cargo tests for pure logic (strategies build_plan, token substitution, guards, migrations)
- Updated docs where reality differed
- A short "How I verified this" note listing what you ran and the results

FIRST TASK (M0)
Scaffold the repo per docs/03 §7 and docs/02 §3: Tauri 2 app with React + Vite + TS strict,
rust-toolchain.toml, deny.toml, ESLint/Prettier, Vitest, Playwright config (mocked IPC),
folder layout, Rust model types for Profile/Recipe with generated TS bindings, a minimal
capability file, strict CSP, GitHub Actions ci.yml (docs/14 §3), one command
`app_get_version`, and src/icons/index.ts with the icon barrel from docs/17.
Then run spike S8 (docs/13): build the empty app on each OS, record installer sizes and
idle memory including the WebView, and report against the targets in docs/02 §8.
Show the plan first.

DO NOT
- add telemetry, accounts, or network calls other than the optional update check
- read or parse other apps' credential files
- request admin/root
- bundle third-party app icons or logos
- give the frontend filesystem, shell or http permissions
```

## Follow-up prompts (use one per milestone)

**M1** — "Implement M1 (Core + args strategy). Build config, profiles, launcher services and the args strategy in Rust with Discord and Chrome recipes, commands, the Clones page and New clone dialog using docs/DESIGN.md, a fake-app fixture, and tests including the exact-argv unit tests. Start with the plan."

**M2** — "Implement M2. Detection per OS with fixtures, recipe loading with JSON Schema validation, Apps page, manual add, support badges, six bundled recipes from /recipes."

**M3** — "Implement M3 env strategy for Windows/Linux/macOS plus the sysinfo-based monitor with PID-tree tracking and a Verify isolation action. Include spike results S4 and S5 from docs/13."

**M4** — "Implement M4 macOS bundle-copy with APFS clone, Info.plist edit via the plist crate, ad-hoc signing and Rebuild copy. Include failure handling and the known-issues list in the UI."

**M5/M6/M7/M8** — "Implement the next milestone from docs/12 following the same rules. Start with the plan."

## Review prompt (after each milestone)

"Review the diff against docs/10 (security rules), docs/04 (acceptance criteria for the FR IDs listed) and docs/02 §9 (definition of done). List violations, missing tests, any place where a path or command is built from unvalidated input, any `unwrap()` on user data, and any icon import outside src/icons/index.ts. Do not fix, only report."
