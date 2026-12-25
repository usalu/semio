# WFC browser acceptance: interactive solving

State on 2026-12-23: brought up to date with the current editor sources, never run in a browser. No server, no component build; only the witness test ran (`repo test-file`).

## Added on 2026-12-23, second round

| Check | What it requires |
| --- | --- |
| `follow.*` (all five) | On a grown document an open slot is selected and the run started: the section changes at least twice without a click and keeps the selection; paused steps match graph text (wfc2d, wfc3d) or repaint the board (canvas editors, which have no text per cell); a new and a multiple selection during the run are followed; cancel restores the section of before the start; a completed run holds it, discard restores it, keep replaces it |
| `*.count-words-agree` | Recorded only when broken: a contradiction taken back names a number above zero, "no … fits" goes with zero, inspector and canvas name the same number |
| `legend.shown` | "Reading the grid / Das Raster lesen" (grid3d), "Reading the graph / Den Graphen lesen" (wfc3d) |
| `names.*` | Selected slot names readable in the graph (wfc2d, wfc3d) and in the 3D preview labels |
| `excluded-shown-unavailable` | The excluded candidate says so and has no pin button |
| `digit-refused-both` | Two restricted targets: the notice says 2, in both languages (grid editors). wfc2d and wfc3d have no pin button for an excluded tile and their pin chord sends no tile, so no UI path reaches their counted notice |
| `measure` (grid3d, wfc3d, `en` only) | 16³, 32³, 64³: bytes per step between page and workers, guest and page time, longest frame, cancel; written to `wfc-measure-<variant>-<stamp>.json`. Only cancel within 200 ms passes or fails |

Limits of the measurement: bytes count binary buffers and string lengths of worker messages, not shared memory; guest time is the worker turnaround; 64³ is above the 65,536 slots of wfc3d and is recorded as skipped.

wfc2d has no contradiction-taken-back wording with a count yet (`◻️2d/…/📌️panels/🔍️inspection/🦀️.rs:175-178`: "no tile fits" or "taken back" only), so the count rule has nothing to reject there until it does.

## Run

The playgrounds are served from the frozen copy (`serve-frozen.sh <variant> <log>`, `shared-build-store.md` section 6), so the command runs with the copy as root.

- `--out` may be an absolute path: the reports go straight to the ticket of the live project.
- `--scenario` must be relative and inside the root (`loadScenario` refuses an absolute path and `..`), and the copy holds no ticket folder. The scripts of both tickets are therefore synced into the copy before a run.

Setup, then one of the five commands, in one zsh:

```sh
export LC_ALL=en_US.UTF-8
live=/Users/ueli/Documents/semio; copy=$HOME/.cache/semio-wfc/serve
cd "$live"
T=$(ls -d .🧬semio/🦑*/🎫*/🎆*26/🌙*11/☀*19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS)
P=$(ls -d .🧬semio/🦑*/🎫*/🎆*26/🌙*09/☀*22/WFC-PRODUCTION-READY-END-TO-END)
for d in "$T" "$P"; do mkdir -p "$copy/$d" && rsync -rpt --include='*.ts' --include='*.json' --exclude='*' "$live/$d/" "$copy/$d/"; done
cd "$copy"
unset REPO_ROOT; export SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off
```

```sh
repo dev time-travel --universal --variant bitmap --serve http://127.0.0.1:6041/ --renderer react --locales en,de --only 106,101,107,103,102,9 --scenario "$T/wfc-browser-acceptance.ts" --out "$live/$T/🗑️generated/browser-bitmap"
repo dev time-travel --universal --variant grid2d --serve http://127.0.0.1:6042/ --renderer react --locales en,de --only 106,101,107,103,102,9 --scenario "$T/wfc-browser-acceptance.ts" --out "$live/$T/🗑️generated/browser-grid2d"
repo dev time-travel --universal --variant wfc2d --serve http://127.0.0.1:6043/ --renderer react --locales en,de --only 106,101,107,103,102,9 --scenario "$T/wfc-browser-acceptance.ts" --out "$live/$T/🗑️generated/browser-wfc2d"
repo dev time-travel --universal --variant grid3d --serve http://127.0.0.1:6044/ --renderer react --locales en,de --only 106,101,107,103,102,9 --scenario "$T/wfc-browser-acceptance.ts" --out "$live/$T/🗑️generated/browser-grid3d"
repo dev time-travel --universal --variant wfc3d --serve http://127.0.0.1:6045/ --renderer react --locales en,de --only 106,101,107,103,102,9 --scenario "$T/wfc-browser-acceptance.ts" --out "$live/$T/🗑️generated/browser-wfc3d"
```

Not run. Open points: the time travel command prepares Chromium under the root it is started in, so the first run downloads it into the copy (it is not in the staged caches; `SERVE_FROZEN_NETWORK=off` would block it); the acceptance record is published in the copy; the scenario reads editor sources from the copy, which is what the copy serves.

Optional: `WFC_ARCHIVE_REPLAY=<archive>` imports one exported archive; `WFC_CONTROL_ARCHIVES=<folder>` imports `<variant>-<slots>.semio-archive` as a graph workload instead of authoring it (the wfc3d measurement needs `wfc3d-4096` and `wfc3d-32768`); `WFC_MEASURE=off` skips the measurement.

| File | Holds |
| --- | --- |
| `wfc-browser-acceptance.ts` | DOM driver, one code path for all editors |
| `wfc-browser-witness.ts` | every verdict as a pure function |
| `wfc-browser-geometry.ts` | click points, bitmap contradiction pairs and workload sizes derived from sources and examples |
| `wfc-browser-cases.json`, `wfc-browser-schema.json` | per-editor data and its schema |
| `wfc-acceptance-witness.test.ts` | rejects broken observations; SQLite and three.js state the same values independently; ids against editor sources |

Checked here: `bun test` on the witness test (58 pass, run `20261223T182248526Z-591-po2yy4`), `tsc --noEmit --strict` (no diagnostics in these four files; it reports some in the imported older scenario), the scenario module imports for all five variants with steps 101, 102, 106, 107.

The slot witness (`wfc-graph-slot-witness.ts`) and `importNoticeOutcome` are imported from `WFC-PRODUCTION-READY-END-TO-END`.

## Requirement to check

Verdict names are `<variant>.<check>.<locale>…`. Unless a row says otherwise, every check runs for all five editors and both languages.

| Requirement | Step | Check | Asserts |
| --- | --- | --- | --- |
| load example | 106 | `example.*` | picker label, summary text and preview pixels change |
| select, other windows, inspector | 101 | `selection.heading-shown`, `shown-in.<window>`, `inspector-state-domain-entropy` | ids in `data-selection-json` or changed canvas pixels; heading, state, candidates, entropy |
| reverse direction | 101 | `reverse-*`, `tree-row-selected`; graphs also `inspector-neighbour-selects`, `neighbour-shown-in.<window>` | other slot named and shown everywhere |
| add to selection | 101 | `additive-click`, `addition-shown-in.<window>` | shift-click: heading counts 2, both ids or other pixels |
| select all | 101 | `select-all` | mod+a counts every slot (or every unmasked one) |
| marquee (2D) | 101 | `marquee` (bitmap, grid2d; wfc2d declares pick only) | a 2x2 drag counts 4 |
| modifier rectangle (3D) | 101 | `drag.replace`, `add`, `subtract`, `invert` (grid3d, wfc3d) | cleared + Shift+drag takes all; Shift adds, Ctrl/Cmd subtracts, both invert |
| Select, Lasso, orbit (3D) | 101 | `drag.select-armed`, `select-drag`, `lasso-armed`, `lasso.takes-chosen-only`, `disarmed-drag-orbits`, `camera-reset` | armed Select: a plain rectangle takes all; armed Lasso: a closed path takes the two chosen slots and none whose centre is outside; disarmed: selection kept and the surface screenshot changes; after reloading the example the derived click hits again |
| keyboard only | 102 | `keyboard.select-one`, `move`, `extend`, `select-all`, `pin-before-*`, `release`, `collapse`, `keep`; grids `release-delete`, `release-backspace`; graphs `connected`; grid2d `mask`; grid3d `move-layer` | heading, selected count, pinned and masked counts, run; no pointer on the canvas for the selection |
| plain Enter and P on grids | 102 | `keyboard.unbound-enter`, `unbound-p` | slot, pins and run unchanged |
| shared chords | witness test | `shared chords` | all five sources bind the same command chords; grids bind neither Enter nor P |
| collapse the selection only | 102 | `collapse-selected.two-selected`, `only-selected-changed` | two slots selected together end decided in the preview and nothing is pinned; probed others (all others for graphs, 4 far cells else) keep state and do not grow |
| collapse with nothing selected | 102 | `collapse-nothing.names-missing-selection` | notice with the editor's code in the requested language; no run; preview, summary and history unchanged |
| pin beside a restriction | 102 | `pin-restriction.allowed-tile-pinned`, `excluded-tile-refused` | after ruling a tile out, another tile pins; the ruled out one is not offered or is refused with a notice and the slot stays as it was (grid2d: `wfc.grid2d.cell.tile-excluded`) |
| several targets, one excluded | 102 | `pin-several.button-refused-whole`, grids `digit-refused-whole` | no slot and no pin count changes; unavailable, or a notice that counts the affected slot |
| backtrack limit | 102 | wfc2d, wfc3d `backtrack-limit.keeps-decided` | own document (`backtrackLimit` in the cases): the corridor example plus two free slots and one edge closing an odd ring, scanline, budget 0; the free slots stay decided, not all slots are, the run panel names the limit |
| one selection, artifact panel | 102 | `pin-restriction.tree-row-selected`, `tree-selects-inspector`, `tree-selects-<window>` | canvas selection marks the panel row; activating the row names the slot and shows it in every window that needs no solve |
| large document | 102 | `large.select-all`, `example-is-one-undo-step` | on the grown document select all counts every unmasked slot (grid3d: `selection.too-large` above 2048); loading an example over it is one undo step and redoes |
| cancel while compiling | 102 | `solve.cancel-at-start` | abort pressed as soon as the run appears ends it; preview, summary and history unchanged |
| problem files | 103 | `files.export.<format>`, `import-and-undo.json` and `.txt`, `refused-format`, `broken-file` | every declared format downloads a non-empty file with that ending; json and txt imported over another example give the same panel rows and summary, one undo returns the other; a refused or broken file shows its notice (code and words of the editor's refusal table) in the current language and changes nothing; for the broken file the words end at the technical detail, which must follow but is the parser's own and is not compared |
| undo, redo of an edit | 107 | `history.*` | summary text returns and reapplies |
| restrict, pin, release | 102 | `hand.restrict`, `pin`, `release-*`, `pin-repaints-preview` | candidates c, c-1, 1, c; entropy 0 when pinned; pinned count |
| one batch is one undo step | 102 | `hand.pin-is-one-undo-step`, `redo-pins-again`, `solve.keep-is-one-undo-step` | pinned count |
| contradiction, recovery | 102 | `contradiction.shown-at-slot`, `recovered`; wfc3d also `shown-in-graph-window` | state at the slot; graph badge with reason, node word, status line |
| solve, keep | 102 | `solve.completes`, `run-is-read-only`, `dismiss-keeps-preview`, `edit-hides-solution-and-refill-renders`, `keep-preview` | run finalizes without history entry; kept pins equal the decided count |
| live candidates | 102 | `workload-size`, `live-candidates-per-step` | run total equals the authored size; decided rises and the preview changes with it |
| live graph window | 102 | graphs: `graph-window-shows-run`, `graph-window-cleared` | badges on real slots, node texts change with each decision |
| wfc3d graph words | 102 | `graph-line-follows-run`, `graph-nodes-say-state`, `graph-line-leaves-run` | line "phase · Collapsed: n · Pinned: n · Slots: n · last: id"; every node says pinned, collapsed or candidates, one "just decided" |
| pause, step, resume, cancel | 102 | `pause-holds`, `single-step.n`, `resume`, `cancel-leaves-document-and-preview` | steps frozen, +1, rising; after abort preview, summary and history unchanged |
| reload, tile media | 102 | `reload.*`, `tile-media-listed`, `tile-media-survives` | same folder reopens with history, summary, preview, pins, 256-slot geometry; run gone |
| archive replay | 102 | `archive.*` (only with `WFC_ARCHIVE_REPLAY`) | import notice and history |
| wording | 102 | de `hand.wording-angeheftet`, `pin-label`, `graph-line-counts-solver-only` | no "festgelegt/fixiert" for a hand pin, pin buttons say "anheft…", wfc3d line counts equal the nodes marked collapsed and pinned (`graph-line-counts-solver-only`, both languages) |
| both languages | all | state, heading, option labels | requested language shown, the other absent in the state row |

## Derived, not stored

Click points: cell layout and zoom (bitmap, grid2d), preview fit (wfc2d), opening 3D camera and cell sizes (grid3d), slot bounds and projection (wfc3d), with constants read from the Rust sources by the patterns in the cases. Bitmap contradiction: colour pairs no NxN pattern of the example holds at that offset. Workload: max(floor 4096/1536/256/1536/256, example slots x 16 steps), doubled up to twice if the run ends before it pauses. A fill turn ends at 48 fresh cells (`burst` in the cases, checked against the five fill tools), so grid floors hold at least twice the 16 steps.

## Ids per editor

Panels `framework.panel.artifact|inspection|toolRun`; history `framework.history.undo|redo[.run]`; picker `playground.navbar.fixture`; tool `tool.fill`; buttons `<run>.toolRunStart|Pause|Step|Resume|Abort|Finalize|Dismiss`; graph window `wfc.graph.status`, `[data-graph-outline-node]`; utility `ui.utilities.<window>`, `framework.window.<window>.utilityBar.unfold`.

| | bitmap | grid2d | wfc2d | grid3d | wfc3d |
| --- | --- | --- | --- | --- | --- |
| windows | wfc-bitmap-output, -input | wfc-grid2d-grid, -preview | wfc-graph, wfc-2d-preview | wfc-grid3d-grid, -preview | wfc-graph, wfc-3d-preview |
| candidate rows | candidate.T.pin/toggle | same | tile.T.pin/toggle | candidate.T.pin/toggle | same |
| release, collapse | release.run, collapse.run | same | actions.release, actions.collapse | release.run, collapse.run | same |
| pinned count row | pins | hand | pinned | hand | hand |
| keep | keep-preview | keep-all.run | keep-all | keep.run | keep.run |
| utilities (3D) | none | none | none | select, selectLasso on the grid window | select, selectLasso on the preview window |
| hand / contradiction example | rooms-16 | terrain | terrain-ring / two-room-corridor | blocks | wall-roof-facade-strip / two-room-corridor |

Per editor also: `tree` (artifact panel row id: `cell:x:y` in grid2d, `slot:id` in wfc3d), `missing` (notice of an empty selection), `excludedNotice`, `selectionLimit`.

## Chords

Stored once, in `chords` of the cases file; `commands` names what each must do, and the witness test compares both with the bindings in the Rust sources. Shared: shift+enter collapse, shift+k keep, shift+u release, mod+a all. Graphs: shift+p, shift+n, shift+c. Grids: arrows, shift+arrows, 1-9, delete/backspace; grid2d shift+m; grid3d alt+up/down.

## Cannot be checked in a browser, or not covered

- Canvas2d surfaces expose no DOM state: per-slot counts, wave, undone and contradiction marks drawn there are only changed pixels; they are asserted in the inspector.
- "Undone" on the wfc3d graph nodes and the queued wave badge are not asserted: whether a run backtracks or a sample catches a wave depends on the example.
- "Never by colour alone" and "answers within one frame" are not measured.
- The backtrack limit is covered for the graph editors only: on a grid no small document was found that decides cells first and then needs a backtrack.
- `cancel-at-start` cannot prove the abort arrived during compilation and not in the first turns.
- Subtractive and invertive selection are covered for the 3D rectangle only, not for clicks or the 2D marquee.
- Cancel compares preview, summary and history length, not document bytes.
- The older full list of 4096 bitmap pin identities is replaced by count, pinned rows and pixels.

## First-run risks

The derived click points have not met a real layout. A whole-surface drag assumes it covers every slot. The host has no command back to the opening camera (Shift+1 and Shift+2 fit but keep the view direction), so the scenario reloads the example after the orbit, which changes the scene camera and reattaches it; `camera-reset` checks that. The lasso is drawn left to right first, which asks for full containment, and assumes a slot's mesh is no larger than its box. `pin-before-*` assumes the first slot the keyboard reaches is not already pinned. The utility button selector is read from the framework source, not tried.

## Changed on 2026-12-23

- Outdated: `collapse-selected` demanded new pins, but the run only writes the preview; grid2d panel rows are `cell:x:y`, so the pinned row checks could not match; grid workloads of 384 cells end in about 8 turns of 48.
- Added: the checks of the five new rows above, their witnesses and SQLite or source checks, `burst` and four per-editor fields with schema.
- Unchanged: `--only 106,101,107,103,102,9` (9 is the harness's universal step).

## Found in the editor sources

Paths below `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/`, then `…/✏️editor/`. Line numbers as of 2026-12-23. Editors were not changed.

One rule for all five editors (`production-contract.md`, "Pins and restrictions"): an excluded tile is refused on every way to pin, one excluded target among several refuses the whole edit and the notice says how many, and a pin never changes a restriction. The quiet dropping or lifting of restrictions found earlier in bitmap `✋️hand`, wfc2d `✋️manual-collapse`, grid3d `🎯️cell-selection` and wfc3d `🧺️batch-commands` was a fault; the editors are being changed. `excludedNotice` holds each editor's code and words as read on 2026-12-23 (`{n}` is the number affected). grid2d's notice now states the number too.

## 3D editors checked after the import and export merge (24 December, by reading, nothing run in a browser)

Checked: the witness test (58 pass), and every label, notice, legend, run state, graph word, inspector key and authoring argument that the grid3d and wfc3d cases and forms name exists in the live sources or the framework. Nothing outdated was found, so the scenario and cases are unchanged. Not checked: DOM selectors and derived click points against a real layout.

Added step 103 for the editors' file commands (not run in a browser; the file chooser is fed directly, so the host's extension filter is not exercised). Before it the scenario had no step for them (`exportMedia` "Export… / Exportieren …" with `format`, `loadMediaRequest` "Import… / Importieren …", `importMediaFile`, hidden from the palette). Its only import is the framework's `importArtifactDocument`, used for archives.

Product gaps (paths below `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/`, then `…/✏️editor/`):

1. The export loss notice shows both languages at once (`en: … | de: …`): grid3d `🎮️commands/📤️media/🦀️.rs:41`, wfc3d `🎮️commands/📤️media/🦀️.rs:40`.
2. wfc3d names the same collapsed state differently in German: "Festgelegt" in the graph window (`🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs:241` and `:289`), "Kollabiert" in the inspector (`📌️panels/🔍️inspection/🦀️.rs:229`) and in the run reason (`🎭️modes/✏️edit/🛠️tools/📑️fill/🦀️.rs:270`). The cases expect each word where it stands today.

All five editors now list their `REFUSALS` table in `fault_notices` (bitmap with `bitmap-loss-notice-data.patch` and `bitmap-import-reasons.patch`).

## Refused problem files (24 December, by reading, nothing run in a browser)

The `*.media.*` codes are gone. A refused file has one code of `<editor>.import.*`, taken from `REFUSALS` in `🚪️io/🔀️exchange/🦀️.rs`.

| Editor | `refused-format` (`scene.obj` for bitmap, else `mesh.obj`) | `broken-file` (`broken.json`, content `{`) |
| --- | --- | --- |
| bitmap | `wfc.bitmap.import.extension` | `wfc.bitmap.import.json` |
| grid2d | `wfc.grid2d.import.extension` | `wfc.grid2d.import.json` |
| wfc2d | `wfc2d.import.extension` | `wfc2d.import.json` |
| grid3d | `wfc.grid3d.import.extension` | `wfc.grid3d.import.json` |
| wfc3d | `wfc3d.import.extension` | `wfc3d.import.json` |

- The extension refusal names the file and is compared in full. The JSON refusal is compared up to "Technical detail: " / "Technische Einzelheit: " (`parserDetail` in the cases); the finding after it is English in both languages and must not be empty.
- The witness reads the tables as text and fails on a code or wording they do not hold. For bitmap it reads `bitmap-import-reasons.patch` while the live file lacks the code.
- Export loss notices are not compared by step 103: it checks only that each format downloads a non-empty file.
- Open in a browser: the picker route dispatches the import with a size limit, and a dispatch that throws is followed by the shell's `import-failed` transfer notice. Whether the editor's refusal notice stays visible beside it is not proven.
- Witness test on this change: 64 pass, 0 fail (`repo test-file`, run `20261224T031314786Z-64866-15s3yi`).
