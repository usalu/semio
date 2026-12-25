# 🧰️ The first minutes of the XLSX editor (2026-12-24)

Edited in the stage `xlsx-work/features-large`, the web shell tree `xlsx-rebased` and the component tree `xlsx-next`; live sources are unchanged. Edit scripts (input files, kept): `first-minutes-scripts/`.

## Changes

| Issue | Change | Law |
|---|---|---|
| 1 panels | The panel region above the grid is a `form` with scroll layout (`xlsx_grid_panels`); the host keeps such a form to `25dvh`, wraps its rows, shows a visible label over every input and select (`PanelField`) and a sticky Close button for every panel with an `abort` binding (drawing and sparkline panels gained one). The page preview stays uncapped | `🧰️first-minutes` |
| 2 grid lines | The shared-border overlays (`z-index` 40/41) painted over the figure layer (31); the grid root is now `isolate` | none that can see paint |
| 3 chart place | `chart_corner`: one column right of the filled cells and selection, else one row below when past column R; `oneCell` anchor 480 x 288. The open panel's object is sent as `TableDrawings.selected`; the grid marks it and scrolls to it | `a_new_chart_goes_beside_or_below…`, `🧵️placement.py` (openpyxl), figure mark law |
| 4 run at once | Drawing, rule and pivot arguments are hidden, so their commands run from palette and menu. Palette and menu also run at once when every visible argument has a default (`actionNeedsAnswer`). A chart without a data range now says why in the panel. Guest refusals already reach a notice (`settledFaultNoticeV1` and the XLSX fault table) | `only_commands_that_need_an_answer…`, `🚀️offer` |
| 5 menus | New menu bar menus Insert, Format, Page, Formulas, Data, Review, Sheet (TS and Rust); table `🎮️commands/🍔️menus.json` and `menus.rs` gives every command its menu and icon; menu rows now pass the icon (all showed the fallback `circle-dot`) | menu-bar fixture, `🔬️menus`, `menu_laws` |
| 6 `……` | `offeredActionLabel` is the one place that adds an ellipsis, used by palette, command panel and action pane | `🚀️offer` (lodash) |
| 7 name | Reserved terminology document `untitled` (XLSX: Untitled spreadsheet / Unbenannte Tabelle), else Untitled / Unbenannt; numbered, no date | `🚀️offer` |
| 8 selected cell | The grid hands the cell's shown text to the control; select mode shows it until editing starts | `🧰️first-minutes` |
| 9 format row | 16 new SVG icons and regenerated icon catalogue; six groups parted by separator options (no label, icon or action); icon buttons named by tooltip with the platform chord | `the_toolbar_shows…` extended, `🚀️offer` |

## Verification

| Check | Result |
|---|---|
| bun cell-grid | 217 pass, 5 fail (the `panel-focus` DOM cases, as before) |
| bun `🚀️offer`, `🔬️menus`, menu-bar | 4, 1, 3 pass |
| bun ShellHelpers | 155 pass, 19 fail: MJPEG, video import and staged import cases call `vi.stubGlobal`, which bun lacks, plus one stale export |
| vitest ui Engagement and Window (rebased) | 217 pass |
| vitest renderer interpreter (rebased) | 221 pass, 1 fail: `content-addressed scene meshes` (not touched). Run with the tree-window laws skipped (`run-interpreter.sh`): the rebased tree has no `🪟️tree-window-growth.json` |
| openpyxl placement | 5 cases ok |
| type check | NOT RUN: no memory grant; queued as `67-first-minutes-typecheck` |
| Rust | NOT COMPILED |

Queue `66-first-minutes-interpreter` repeats the two vitest runs; its interpreter part fails until the rebased tree holds the growth fixture.

## Consequences to know

- `xlsx-rebased` changed under this work: `control-port/container.tsx` was rewritten by another writer (wrapping rows) and lost the compact panel branch, which was added again. Check it survives the next sync (`first-minutes-scripts/verify.py`).
- The component tree and the stage hold older web shell files; edits that belong to newer code (menu label fallback, quick-row separators, New/Save naming) exist only in `xlsx-rebased`.
- The regenerated icon catalogue also adds 35 icons to `xlsx-next` and the stage whose SVG sources they held but had not generated.
- Refusals that carry no declared code still read "The operation was refused."
- "Execute gave no sign for seconds": the form is gone for these commands; no new progress indicator was added.

## Only a browser run can show

Panel height and wrapping at 1440 x 900 and on a phone, charts above the grid lines, the scroll to a new chart, menu icons, the format row's width and separators, the new document name.
