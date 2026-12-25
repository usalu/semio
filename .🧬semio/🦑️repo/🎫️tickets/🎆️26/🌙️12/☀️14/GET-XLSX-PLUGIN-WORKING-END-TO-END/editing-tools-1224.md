# 🧰️ XLSX editing tools (2026-12-24)

All edits are in both `/Users/ueli/.l/3f08/xlsx-next` (O) and `/Users/ueli/.l/3f08/xlsx-work/features-large` (stage).
E = `…/📕️xlsx/…/🧱️base/✏️editor`, G = `…/🗣️Interpreter/🧮️cell-grid`.

## Verification state

| Check | Result |
|---|---|
| bun `G/🖌️brush/brush.test.ts` | 3 pass |
| bun `G/🧪️tests/⌨️excel-keys.test.ts` | 8 pass |
| openpyxl oracle `E/🚦️rules/🧪️tests/🎯️navigate.py` | 10 kinds, 5 traces written to fixture |
| openpyxl oracle `E/🗺️sheet-view/🧪️tests/🖌️painter.py` | 3 cases written to fixture |
| Rust laws (`queue/60-edit-tools-laws.sh`) | PENDING, Rust not compiled yet |
| Panel vitest and oracle re-run (`queue/61-edit-tools-ts.sh`) | PENDING |
| Type check of the stage (`queue/62-edit-tools-typecheck.sh`, log `xlsx-work/logs/typecheck-edit-tools.txt`) | PENDING (the capacity gate admitted no run) |
| `rustfmt --check` parse of the new and changed Rust files | no syntax errors |

The queue was busy with other builds, so none of the three jobs had started when this was written. Results land in `xlsx-work/logs/6x-edit-tools-*.log` and `logs/queue.txt`. Until job 60 passes, O may not compile.

## 1. Go To Special
- Command `rules-special` (palette "Go To Special…" / "Inhalte auswählen …") opens a panel with one button per kind; `rules-select` writes a multi-area selection.
- Kinds: blanks, constants, formulas, errors, notes, conditional formats, validation, visible cells only, current region, last cell.
- More than one selected cell narrows the search. At most 1024 areas; "nothing found" and "too many" are localized refusals.
- Code: `E/🚦️rules/special.rs`; laws `E/🚦️rules/🧪️tests/🎯️navigate.rs`, fixture `🧫️fixtures/navigate.json`.
- No keyboard chord (palette only).

## 2. Format painter
- Button left of the name box (`aria-pressed`, sticky state announced); key `mod+shift+c`. One press paints one target, a second press within 500 ms keeps it on until Escape. Painting: pointer release, or Enter for keyboard selection.
- Works across sheets. Guest: view command `paint`, which plans the existing `copy-format` / `paint` mutation (undoable).
- Code: `G/🖌️brush`, `G/🖼️view`, `E/🗺️sheet-view`, `E/🎨️cell-format`.
- Law `E/🗺️sheet-view/🧪️tests/🖌️painter.rs`.
- Gaps: no component test of the button in the grid; a touch handle drag does not paint (a tap does); column widths are not painted.

## 3. Conditional formatting thresholds and colours
- Already present in the merged tree (form in `E/🚦️rules/view.rs` `threshold_rows`, law `threshold_drafts_write_what_the_oracle_states_and_read_back_unchanged`, oracle `🧵️visuals.py`). `feature-verdicts-1223.md` item 2 and row 26 of `feature-gaps-1224.md` are stale. Nothing changed; the law is in the pending run.

## 4. Shortcut overview
- The shell overview (`?`, palette "Keyboard Shortcuts") already lists the catalogue including the grid keys. A grid cell owns `?`, so it could not be opened from the grid: new grid key `mod+/` (`ui.grid.shortcuts`, rebindable) opens the same overview.
- Law in `📌️ChromePanels/🧪️tests/🧩️component` (pending).

## 5. Trace precedents and dependents
- Commands `trace-precedents`, `trace-dependents` (palette). Panel lists the ranges as "Go to …" buttons (`rules-jump`); the ranges on the shown sheet are marked in the grid.
- Uses the dependency index; recomputed on each render, so it follows edits.
- Code: `E/🎯️trace/🦀️.rs`, `E/🚦️rules/view.rs`.
- Limits: direct level only; references known only during evaluation (INDIRECT, OFFSET) are not listed; at most 64 ranges, 128 marked cells; marks look like find matches; the origin cell does not follow row or column insertions; no keyboard chord.

Strict and Transitional register the five new commands.
