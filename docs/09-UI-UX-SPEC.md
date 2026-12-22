# 09 — UI / UX Specification

**Visual design is defined by `docs/DESIGN.md` (provided by Ahmad).** This file defines structure, content, states and behavior only. If this spec and DESIGN.md disagree on looks, DESIGN.md wins; if they disagree on behavior, this spec wins.

## 1. Brand

- Logo: **Option B — Overlap** (two circles, shared area filled). Files in `assets/`. Mark is single-color; on dark surfaces use `logo-white.svg`.
- Minimum clear space: ½ the circle diameter. Minimum size 16 px.
- App icon: logo mark centered on a solid rounded square (colors from DESIGN.md).
- UI icon set: `@devigner-ui/icons` (doc 17). Never use its brand/logo icons for app tiles.

## 2. Information architecture

```
Window
├─ Sidebar:  Clones · Apps · Backups · Settings        (+ version / OS footer)
└─ Content
   ├─ Clones   (default)
   ├─ Apps
   ├─ Backups  (v1.0 S)
   └─ Settings
Dialogs: New clone · Delete clone · Launch error · Export/Import · ToS notice · Recipe review
```

## 3. Screens

### 3.1 Clones (home)
- Header: title **Clones**, subtext "N clones · M running", primary button **New clone**.
- List rows (table on desktop): `Clone (badge + name + app)` · `Data folder (path chip)` · `Status` · `Actions`.
- Actions: **Launch** (or **Stop** when running), overflow menu: Rename, Change color, Open folder, Duplicate data, Create shortcut, Export, Delete.
- Empty state: one sentence ("Clone an app to use another account side by side") + button **Choose an app**.
- Sorting: by app, then name. Filter box (FR-005 equivalent for clones).

### 3.2 Apps
- Grid/list of detected apps: icon (read from the real install), name, support badge, method label, **Clone** button.
- Toolbar: search, **Rescan**, **Add app manually**.
- Unsupported apps show reason inline; **Clone** disabled with tooltip text also available without hover (visible hint line).
- Section "Not detected" lists recipes for apps that are not installed (greyed, link to homepage).

### 3.3 New clone dialog
Fields: **App** (preselected), **Name** (placeholder "Work"), **Badge color** (6 swatches), **Data folder** (read-only path chip). Buttons: **Cancel**, **Create clone**. Validation inline, under the field. Enter submits, Esc cancels.

### 3.4 Delete dialog
Shows clone name, folder path, size on disk, and the sentence: "This permanently removes the login and data of this clone. The original app is not affected." Buttons: **Cancel**, **Delete** (destructive style). Disabled with explanation if running.

### 3.5 Launch error panel
Title with the failing step, "What happened" (human sentence), expandable command preview and last 50 log lines, buttons **Copy diagnostics**, **Open logs**, **Close**.

### 3.6 Backups (S)
List of exports with date/size, **Export clone**, **Import**. Warning banner: "Backups contain login sessions. Keep them private."

### 3.7 Settings
Sections: General (data location, language, start on login), Appearance (theme), Updates (toggle + current version), Advanced (log level, allow custom paths, recipes folder shortcut), About (version, license, links, third-party licenses).

### 3.8 First-run notice (ToS)
One-time dialog: "Some apps limit multiple accounts or automation. You are responsible for following each app's terms." Button **I understand**. Not blocking for browsing, required before first Create.

## 4. States every list/screen must handle

| State | Behavior |
|---|---|
| Loading | Skeleton rows, no spinner flash under 150 ms |
| Empty | Short explanation + primary action |
| Error | Plain-language message + Retry + Copy diagnostics |
| Partial (some apps failed to detect) | Show results + dismissible warning |
| Busy (copying, exporting) | Progress with cancel where possible |
| Disabled | Reason always visible as text, not only a tooltip |

## 5. Interaction rules

- Every icon-only button has an accessible name (`aria-label` on the button) and a tooltip; the icon itself is `aria-hidden`.
- Icons come only from `@devigner-ui/icons` through `src/icons/index.ts` (Outline style, one size, one stroke); the mapping is in doc 17 §5.
- Keyboard: `Ctrl/Cmd+N` new clone, `Ctrl/Cmd+F` filter, `Enter` launch selected row, `Del` delete (opens dialog), arrow keys move row focus, `Esc` closes dialogs.
- Focus returns to the invoking control when a dialog closes.
- Destructive actions always confirm; undo is offered for rename and color only.
- Optimistic UI only for rename/color; launch/stop reflect real state from the monitor.
- Motion: short (≤200 ms) opacity/transform only; honor `prefers-reduced-motion`.

## 6. Content style

- Plain English, sentence case, no exclamation marks, no emoji in the interface.
- Buttons are verbs: "Clone", "Launch", "Stop", "Delete".
- Errors say what happened and what to try: "Discord could not start. Check that it is still installed, then try again."

## 7. Responsive behavior

Desktop minimum 960×600. Below 1100 px the sidebar collapses to icons. Table rows wrap the path chip under the name below 900 px.

## 8. Strings and i18n

All strings in `src/renderer/locales/en.json` using keys like `clones.empty.title`. No concatenated sentences; use ICU placeholders. Dates and sizes through `Intl`.

## 9. Page checklist (for design consistency)

Every page uses the same: sidebar, page header pattern, button styles, table/list style, dialog style, empty/error patterns, spacing scale and tokens from `DESIGN.md`. New components are added to the design doc before use.
