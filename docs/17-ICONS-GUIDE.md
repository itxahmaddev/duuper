# 17 — Icons Guide (`@devigner-ui/icons`)

Checked against the published package (version **3.7.1**, npm, November 2026).

## 1. What the package is

- React icon components: 2,496 symbols, each in 5 styles (**Outline** default, **TwoTone**, **Bold**, **Bulk**, **Broken**), all on a 24×24 grid.
- Built from two upstream sets (Solar Icon Set and Iconsax), merged and renamed.
- Peer dependency: React ≥ 18. No runtime dependencies. `sideEffects: false` (tree-shakable).
- Icons use `currentColor`; there is **no** `size` or `color` prop. Size and color come from CSS.
- Props: `variant` (`"Outline" | "TwoTone" | "Bold" | "Bulk" | "Broken"`), `strokeWidth` (default `1.5`), `className`, plus normal SVG attributes (aria, `data-*`, `style`, `ref`).

## 2. Install and pin

```bash
pnpm add -E @devigner-ui/icons@3.7.1     # -E = exact version, no ^
```

**Why pin:** the package is new (first published August 2026) and shipped three major-ish versions in about three months. Pin exactly, update deliberately, and rerun the UI visual check after each bump. Keep `pnpm-lock.yaml` committed.

## 3. How to use in Duuper (one rule)

> Only `src/icons/index.ts` may import from `@devigner-ui/icons`. Everything else imports from `@/icons`.

Reasons: one place to swap the library, one place to keep the icon list small, and a lint rule can enforce it.

```ts
// src/icons/index.ts
// Import per icon from the Outline entry: each icon ships one drawing, bundle stays small.
export { IconLayers as ClonesIcon }   from '@devigner-ui/icons/outline/Layers';
export { IconCategory as AppsIcon }   from '@devigner-ui/icons/outline/Category';
export { IconArchive as BackupsIcon } from '@devigner-ui/icons/outline/Archive';
export { IconSettings as SettingsIcon } from '@devigner-ui/icons/outline/Settings';
export { IconAdd as AddIcon }         from '@devigner-ui/icons/outline/Add';
export { IconPlay as PlayIcon }       from '@devigner-ui/icons/outline/Play';
export { IconStop as StopIcon }       from '@devigner-ui/icons/outline/Stop';
export { IconTrash as TrashIcon }     from '@devigner-ui/icons/outline/Trash';
export { IconFolder as FolderIcon }   from '@devigner-ui/icons/outline/Folder';
export { IconMagnifier as SearchIcon } from '@devigner-ui/icons/outline/Magnifier';
export { IconRefresh as RefreshIcon } from '@devigner-ui/icons/outline/Refresh';
export { IconCopy as CopyIcon }       from '@devigner-ui/icons/outline/Copy';
export { IconEdit as EditIcon }       from '@devigner-ui/icons/outline/Edit';
export { IconMore as MoreIcon }       from '@devigner-ui/icons/outline/More';
export { IconAlertTriangle as WarningIcon } from '@devigner-ui/icons/outline/AlertTriangle';
export { IconInfoCircle as InfoIcon } from '@devigner-ui/icons/outline/InfoCircle';
export { IconCheckCircle as SuccessIcon } from '@devigner-ui/icons/outline/CheckCircle';
export { IconCloseCircle as ErrorIcon } from '@devigner-ui/icons/outline/CloseCircle';
export { IconExport as ExportIcon }   from '@devigner-ui/icons/outline/Export';
export { IconImport as ImportIcon }   from '@devigner-ui/icons/outline/Import';
```

All 20 files above were checked to exist in the package's `outline/` folder (version 3.7.1) with the export names shown.

**Gotcha:** the package has two name sets. The root and `@devigner-ui/icons/<Name>` accept many older aliases (for example `Setting2`, `SearchNormal`, `Warning2`, `TickCircle`), but the style-entry path `@devigner-ui/icons/outline/<Name>` only has the **canonical** names (`Settings`, `Magnifier`, `AlertTriangle`, `CheckCircle`). If an import fails, look the name up in `node_modules/@devigner-ui/icons/dist/outline/` or `metadata.json`.

TypeScript needs `moduleResolution: "bundler"` (or `node16`) for subpath types. `tsc --noEmit` in CI catches any missing icon. If a subpath ever fails, fall back to the root import `import { IconFolder } from '@devigner-ui/icons'` (bundlers drop unused icons in production).

## 4. Usage rules

| Rule | Detail |
|---|---|
| Size | `className="icon"` with `--icon-size: 16px` (or 18px) from DESIGN.md tokens; never inline pixel props |
| Stroke | One value app-wide (default `1.5`) set in CSS: `.icon { stroke-width: var(--icon-stroke) }`; do not mix per-icon values |
| Style | **Outline everywhere.** One optional exception: Bold for the running-state dot-icon if DESIGN.md allows |
| Color | Inherit text color (`currentColor`): primary/secondary/muted tokens only |
| Accessibility | Decorative icon next to text: `aria-hidden="true"`. Icon-only button: put `aria-label` on the **button**, icon stays `aria-hidden` |
| Loading | Never fetch icons at runtime; everything is bundled (CSP) |
| Count | Keep the barrel under ~40 icons; remove unused exports |
| Alignment | Icon box has fixed width per row so labels align |

```tsx
<button className="btn" aria-label={t('clones.launch', { name })}>
  <PlayIcon className="icon" aria-hidden="true" />
</button>
```

Enforce with ESLint:
```js
// eslint.config.js (excerpt)
'no-restricted-imports': ['error', { patterns: [{
  group: ['@devigner-ui/icons', '@devigner-ui/icons/*'],
  message: 'Import icons from "@/icons" only.'
}]}]
// and an override that turns the rule off for src/icons/index.ts
```

## 5. UI icon map

| Where | Icon |
|---|---|
| Sidebar: Clones | `ClonesIcon` (Layers) |
| Sidebar: Apps | `AppsIcon` (Category) |
| Sidebar: Backups | `BackupsIcon` (Archive) |
| Sidebar: Settings | `SettingsIcon` (Settings) |
| New clone / add app | `AddIcon` |
| Launch / Stop | `PlayIcon` / `StopIcon` |
| Delete | `TrashIcon` |
| Data folder chip, open folder | `FolderIcon` |
| Search/filter box | `SearchIcon` (Magnifier) |
| Rescan | `RefreshIcon` |
| Copy diagnostics | `CopyIcon` |
| Rename | `EditIcon` |
| Overflow menu | `MoreIcon` |
| Toasts and banners | `SuccessIcon` (CheckCircle), `ErrorIcon` (CloseCircle), `WarningIcon` (AlertTriangle), `InfoIcon` (InfoCircle) |
| Export / import | `ExportIcon` / `ImportIcon` |

The Duuper **logo** is not part of this set (it is `assets/logo*.svg`, Option B).

## 6. Licensing duties (important for an open-source release)

The package's own license field is **`MIT AND CC-BY-4.0`**:
- The **code** is MIT.
- The **artwork** comes from two upstream sets. The Solar Icon Set part is **CC BY 4.0**: you **must give credit**, link the license and say that changes were made. The Iconsax part is described by the package as free for personal and commercial use; read its terms once before the first public release.

Required actions:
1. Keep `NOTICE.md` (included in this pack) at the repo root and ship it in the installer.
2. Show the credit in **Settings → About → Third-party notices**.
3. Include the package in the generated `THIRD_PARTY_LICENSES.md`.
4. Do **not** re-publish the icon SVGs in your repo as if they were yours; depend on the npm package.

Credit text (from the package's `ATTRIBUTION.md`):

> Icons from Devigner Icons (https://icons.devigner.cc), derived from Solar Icon Set by 480 Design, licensed under CC BY 4.0, and Iconsax by Vuesax. Modified.

## 7. Trademark warning

About 35 icons in the set reproduce third-party logos (for example Apple, Google, Slack, Windows, Spotify). **They are not licensed by the icon project.** Duuper must not use any brand/logo icon for app tiles. App tiles show the icon extracted from the user's own install, or a neutral letter tile.

## 8. Risks and mitigations

| Risk | Mitigation |
|---|---|
| Young package, fast version churn | Exact pin, lockfile, update on purpose, visual check |
| Docs and package files disagree on props (the package's `ATTRIBUTION.md` still mentions older `fill`/`duotone`/`width` props, the docs describe `variant`/`strokeWidth`) | Trust the shipped TypeScript types; check `dist/icons/<Name>.d.ts` and test in the app |
| Single maintainer could abandon it | All usage goes through `src/icons/index.ts`; swapping to another set is a one-file change |
| Bundle size | Per-icon subpath imports, small barrel |
| Attribution forgotten | `NOTICE.md` + About screen + CI check that `NOTICE.md` exists |
