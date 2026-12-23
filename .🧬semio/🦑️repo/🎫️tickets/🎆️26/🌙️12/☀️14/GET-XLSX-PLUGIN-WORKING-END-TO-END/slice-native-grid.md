# Native (wgpu) cell grid, 2026-12-23

Stage `Z/native-grid`: `tree/`, `base/` (three-way merge bases), `registration.md`, `tools/register.py`. Apply after `Z/integration-8`. 71 changed and 86 new files,
longest path 169. `Z` = `/private/tmp/claude-501/s/738254330466/scratchpad`, `W` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu`.

**Complete in source and reviewed, but nothing has been compiled and no Rust law has run.** Not landed.

## The switch

`native_content_support` in the shell dock (`🐚️Shell/…/⚓️dock/🪟️tree-windows`) answers "content" for `SurfaceKind::Table`. It alone turns on
recognition, window requests, drawing and editing together, on the desktop and in the wasm32 build. Without it the guest keeps sending the old table.

## Crates

| Crate | Content | Active lines of 4,000 |
| --- | --- | --- |
| `semio-renderer-wgpu-cell-grid-rules` (`W/🧭️cell-grid-rules`) | keys, selection, geometry, axis, data window, view description, styles, text field with caret and undo, completion, en/de texts | 1,832 |
| `semio-renderer-wgpu-cell-grid` (`W/🧮️cell-grid`) | session (events in, effects out), display list, accessibility tree | 3,009 |
| `semio-renderer-wgpu-cell-grid-figures` (`W/🗽️cell-grid-figures`) | pictures, charts, shapes, their gestures | 1,107 |
| `semio-renderer-wgpu-cell-grid-host` (`W/🖥️cell-grid-host`) | mounted grids, painting, dispatch, focus, IME, clipboard, picture pages, accessibility ledger | 1,144 |

Existing shell files only get hooks. The table record becomes a scene in `semio-ui-declaration` (`🧮️table-grid`); payload type `TableGrid` in the scene views crate.

## Built

- Shell: recognition, window requests with their own map in the scheduler, picture pages one at a time, painting of visible cells only, repaint from a
  cached display list, frozen panes, merges, all cell styles, scrollbars, selection, marks.
- Input: wheel on both axes, bar, touch, drags outside with auto-scroll, double click, keys, IME with its window at the caret, typing ahead, commit, conflict with discard.
- Ctrl+arrow over cells still arriving, End, Ctrl+End, go-to, hide keys, fill handle, column and row resize and auto-fit, drop-down choices, filter buttons, notes,
  selections by the app, name box, formula bar, summary, function, table and column completion with signature help, pictures and charts.
- Context menu: the guest's entries, then the grid's own.
- Clipboard: copy, cut, paste, undo, F9 and Shift+F2 on cells go to the app's bindings; inside a text field they act on the text.
- Accessibility: grid, row, header and cell roles with indices and counts, active cell, selection, polite status, actions; en and de.

## Differences from React

- The "Sheet view" toolbar is the context menu; column width and row height are typed in the name box place; the merge warning is a question in the status line.
- Assistive technology gets the active row and rows around it, not every visible cell: a window has 128 nodes in all.
- Justified text starts at the left, gradient bars are approximated, turned axis titles are stacked letters, bold and italic are synthetic.
- An unconfirmed value is shown until the view revision moves, so the old text can flash if another revision comes first.
- Function names come from the XLSX guest in slices (`xlsx.formula-names.v1`, new request form); React's bundled catalog is untouched.

## Known gaps

- Browser wgpu build: no read-only query lane, so no completion, signature help or selection summary there.
- React's own selection summary looks unconnected: its query lane answers input records only (seen while tracing, not changed).
- A workbook whose table names exceed 2,048 bytes gets no table names in completion.
- Tab enters a grid only when the shell's focus ring lands on its window.
- A chart with an empty note shows no data table; dragging a figure back to within 3 px of its start restores the old place.

## Shared files and merging

`registration.md` has every line with its anchor. Run `tools/register.py` again right before landing: it rebuilds `Cargo.toml`, `🧰️framework/Cargo.toml`, three
`Cargo.lock` files, `📋️build-owners.json`, the taxonomy and the wasm package fixture from the then current files. The XLSX oracle list line is not staged.
`🔒️dependencies.json` must be regenerated with `repo`. Live files moved once during the work; six were merged three-way without conflict.

XLSX files changed (from integration-8): `✏️editor/{🗂️table-formulas,🗺️sheet-view,🎭️modes/✏️edit/🪟️windows/🪟️main}`, `🧬️schema/🧮️calculation/{🦀️.rs,🎛️functions/🦀️.rs}`.

## Review

Four reviews by agents that wrote none of the code they read, plus my own fixes after them. About 20 defects fixed, among them a draft that could be marked as sent and
never written, an action over 16 KiB that blocked all later ones, drop-downs painting into neighbouring windows, endless picture reloads above 16 pictures, and wasm32
overflows. No certain compile error is left in what was read; type and borrow errors remain likely in this much uncompiled code. The fixes made after the last
review (host `retire`, `wake`, picture release; the merge question closing on a new view) were read by me only.

## Checked

All staged Rust parses with `rustfmt`; nine Python oracles pass. The `🎬️grid-session` fixture has no independent oracle, and the expected values of `🖌️grid-frame` were
written by its oracle. External crates of the four new manifests match their use.

## Unverified

- Everything a compiler, a test run, a window or a screen reader would show. No TypeScript check (accessibility type and mirror).
- That the scene gets a non-zero size, and that wheel, typing and a held drag repaint without a document change (read from the engine, not seen).
- AccessKit counts and indices (zero-based assumed), the synthetic fonts, real IME and touch, frame cost of a full window.
- That the guest answers a query within one exchange.
- `semio-ui-retained-tree-tree` measures 4,018 of 4,000 lines in its test build; it was 4,017 before. `shell-pointer` cannot be measured by the counter.

## Targets

Rust, first the four new crates, then the shell:

- `cargo test -p semio-renderer-wgpu-cell-grid-rules -p semio-renderer-wgpu-cell-grid -p semio-renderer-wgpu-cell-grid-figures -p semio-renderer-wgpu-cell-grid-host`
- `cargo test -p semio-ui-scene-views -p semio-ui-declaration -p semio-ui-retained-tree-tree -p semio-ui-wgpu-hosting`
- `cargo test -p semio-renderer-wgpu-shell-dock -p semio-renderer-wgpu-scene-render -p semio-renderer-wgpu-ui-engine -p semio-renderer-wgpu-native-platform`
- `cargo test -p semio-renderer-wgpu-shell-tests-chrome-1 cell_grid` (pick, chord fall-through, accessibility)
- `cargo test -p semio-s-artifact-stdio-xlsx-base-cell-entry -p semio-s-artifact-stdio-xlsx-base-calculation -p semio-s-artifact-stdio-xlsx-base`
- `cargo check` of the desktop shell and of its wasm32 build

Python (`.venv/bin/python -I`): `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/{⌨️grid-editor,🎛️grid-dispatch,📤️grid-actions,📨️grid-queries,🖌️grid-frame,🖐️figure-gestures,🧮️grid-record,🧮️grid-windows,🪟️grid-axis}/oracle.py`;
`B/✏️editor/🗂️table-formulas/🧪️tests/🐍️oracle.py` (only with the live catalog files beside it).

TypeScript: typecheck of the renderer and of the UI contract package.
