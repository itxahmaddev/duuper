# Contributing to Duuper

Thanks for helping. The easiest contribution is a **recipe** (a JSON file, no code).

## Add a new app recipe
1. Copy a file from `crates/duuper-core/recipes/` and change `id`, `name`, `detect`, `launch`, and list it in `recipes.rs`.
2. Validate: `pnpm recipes:validate`.
3. Test the clone on at least one OS (docs/07 §9): two clones, two accounts, sessions persist, original app unaffected.
4. Open a PR and include: OS, app version, what the clone folder contained, any limitations.

## Code contributions
- Open an issue first for anything larger than a bug fix.
- Setup: Rust (version in `rust-toolchain.toml`), Node 22+, pnpm 10, and the Tauri prerequisites for your OS. Then `pnpm install` and `pnpm tauri dev`.
- Before a PR: `pnpm lint && pnpm typecheck && pnpm test:ui` and `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`.
- Rules: no `unsafe`, no shell strings (argv arrays only), no `unwrap()` on user data, TypeScript strict with no `any` without comment, small files, tests for pure logic, a migration for any data-format change, icons only through `src/icons/index.ts`.
- Commits: Conventional Commits with requirement IDs, e.g. `feat(FR-021): launch multiple clones`.
- Sign off commits (`git commit -s`) to accept the Developer Certificate of Origin.

## Reporting bugs
Use the bug template. Include OS, Duuper version, app and version, and the output of **Settings → Copy diagnostics** (it redacts usernames).

## Security issues
Do not open a public issue. See `SECURITY.md`.

## Code of conduct
See [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
