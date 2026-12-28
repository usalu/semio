# 🧭️ Third component build: freeze the stored form (2026-12-24, 14:15)

Wave 1 is in the tree. After this build a drawing's stored form is frozen for the first release. **Nothing below is compiled.**

## 1. Stored form (decided by the coordinator)

| Change | What changes in stored data | Later as a pure addition? | Build 3 |
|---|---|---|---|
| picture-bytes | asset: `samples` removed; `mediaType` and tagged `source` added; `draw_asset` columns change, `draw_asset_sample` table goes; old `importImageAsset` edits live in every history | **no** | **yes** |
| text-weight | optional `weight` in typography; new column in an existing SQLite row | no (a column, not a new row) | **yes** |
| reader rule | absent later table or column group = empty; unknown newer one = polite refusal; new variants only at the end | is the condition for everything below | **yes** (a9ff1a512280a75ad, with the golden archive law) |
| list-operations | new mutation variants only | yes | no |
| guides | new `guides` map, `draw_guide` table, events | yes | no |
| fonts-phase-b | new `fonts` map, `draw_font` and `draw_text_font` tables, optional `font` on text, events | yes | no |
| picture-bytes stage 2 | new `reference` source variant | yes | no |
| blob-reference-type | framework type; stores nothing in a drawing | yes | no |
| multi-user, prepared-copies | behaviour and speed; no codec or table | yes | no |

The golden archive must be taken **after** steps 1 to 5, and must cover the browser archive (pack checkpoint and journal) and a SQLite snapshot.

## 2. Steps, in apply order

| # | Lists | Files | Needs | Proof | Owner when red |
|---|---|---|---|---|---|
| 1 | reader rule (code, not a list) | — | — | golden archive law, a database without later tables opens | a9ff1a512280a75ad |
| 1b | import-image-refusals (GIF and other types refused with a sentence, no trap) | 6 | must precede picture-bytes-producers: its P3 finds the admission file as this list leaves it | importImage command tests | a431 |
| 2 | text-weight | 46 | textually nothing; **may need fonts-shaper, fonts-layout, fonts-fallback to compile** (then they join this step) | typography, `🔤️text`, `🧵️text-draft` tests | main session |
| 3 | picture-metadata | 7 | — | metadata removal tests | main session |
| 4 | picture-bytes-core, -producers, -rows, -typescript, -fixtures, -readers | about 120 | 3. **One step: none of them builds alone**; it is above 80 files and cannot be cut (Rust alone is about 85) | picture-pixels fixtures (PNG and JPEG with EXIF turn), SQLite and replay laws | a431ec3b93d3a0c22 (core, producers, rows, typescript, fixtures), a77aec7ec1d575e8a (readers) |
| 5 | picture-bytes-port, -one-cache | 16 | 4 | layout proxy law, cache laws | a77aec7ec1d575e8a |
| 7 | draw-tools-ungrouped (**already applied to the tree**) | 1 | — | manifest tests | me (draw inspector agent) |
| 8 | layer-buttons | 19 | textually nothing; written to follow jobs, so compile risk | `layer_rows_offer_eye_and_lock_toggles` | main session |
| 9 | banded-filter | 2 | — | painter tests | main session |
| 10 | text-path-bounds (offset handle drag clamps at `MAX_TEXT_EXTENT`; its fixture key `bounds` is already in the tree) | 3 edits, Rust | — | its law in the text-path handle tests | a77aec7ec1d575e8a |
| 11 | svg-path-steps (`EditableSvgPathCursor`, one path command per import step, mounts `🧵️cursor.rs`, `🧵️path-cursor.rs`) | 6 edits, Rust | the list names fonts-phase-b, picture-bytes-rows, picture-clean-paths, shared-list-defaults, text-weight as earlier; fonts-phase-b is not in this build. Its text applies without them (in-memory, 0 misses); whether it compiles without them is open | SVG import tests | a77aec7ec1d575e8a |
| 12 | picture-bytes-notices (drops the six fault notices whose emitters picture-bytes removes; without it the fault-notice gate is red after step 4) | 6 edits | picture-bytes-core, -rows; apply with step 4 or right after | the fault-notice gate | a77aec7ec1d575e8a |
| 13 | trace-luma-span (the trace brightness pass takes 256 pixels a step instead of 1; one law) | 3 edits, Rust | — | its law | a77aec7ec1d575e8a |

**State at 14:13** (in-memory run in this order, 13 lists): **every step of the table applies with 0 misses**; readers, port and one-cache need no wave 2 list. a431's extras (SVG and PDF admission in turns, one PDF picture encoding, a deflate dependency in core) are in the same lists since 14:39; its TypeScript run shows no failure the present tree lacks. `check-all-plans.py` uses the wave 2 order and will report -producers against publication-path; only this order counts. The `asset.samples` leftover in `📥️import-image/🧱️place` is fixed (14:13).

"Small and proven" from wave 2: nothing in wave 2 is proven (none of it compiled). Steps 7 to 9 are only small and apply alone; leave out any that is red. EPS export is out: it needs split-crates.

After the release, as updates: the rest of wave 2 and all of wave 3 (`🧭️second-build.md`), list-operations, guides, fonts-phase-b.

## First update (after the release)

- **cleanup-slice with turn-deadline** (drag speed; only together): left out of the freeze build because the shorter deadline reaches many places that were never interrupted before (end of `⏱️speed.md`). turn-deadline needs the module re-materialized. Plan: `⏲️turn-deadline-plan.md`. Owner: a063d221413bc7332 (both removed from the checker's sources).
- **Append-only saving**, if it is not ready in time for the freeze build.
- Type guard for session writes (a063, after the trial): a bounded command's session is thrown away, so held arrow keys and the inspector preview were lost unnoticed. Cure: a read-only session plus an explicit carried-back value in the one dispatch signature of the draw editor commands (55 files take `&mut DrawingSession`).
- Cmd+B (coordinator, after the trial): the program has to say whether bold applies to what is selected, so the key can answer instead of staying silent.
- `importDocument` with a payload (agents and the gateway, not picker or drop) still starts a fresh history; make its admission job emit the replace mutations of the paged route, so it is one undo step (a063).

## 3. What drops out

- **picture-asset**: replaced by picture-bytes; it comes back as stage 2 (the `reference` variant), rewritten.
- **photo-reduce** (in the tree): the original bytes are kept, so its averaging of large photos goes with the producers' rewrite of `importImage`. Limits become 50 million pixels and 25 MiB.
- **orientation**: not needed, the picture module applies EXIF itself.
- **picture-clean-paths, picture-shell-readers**: not in build 3. **picture-rows, picture-original, blob-hub-checks, blob-byte-transfer, byte-tree-port**: stage 2.
- Textual-only dependencies on asset-rules, guides, PDF import, export lists and large-a are being cut by the list owners.

## 4. What people expect, after build 3

Compared with Illustrator, Inkscape, Affinity Designer and Figma. "Present" means in the sources; it is not a statement that it was walked in a browser.

**Present:** select, move, scale, rotate, direct node editing, pen, pencil, brush, eraser, rectangle, rounded rectangle, ellipse, line, polygon, star, arc, spiral, text and text on a path, eyedropper, fill, stroke (width, dash, caps, joins, arrowheads, alignment), fill gradients (linear, radial, conic; no gradient on strokes, pattern fill cannot be chosen), blend modes, blur and shadow, clipping and alpha masks, boolean operations, outline stroke, offset, simplify, trace, groups, layers, lock and hide, align and distribute, flip, copy and paste in place, copy style, snapping to grid and objects, undo and history, SVG import and export, PNG, PDF, DXF, DWG export, photos (build 3), English and German; real-time collaboration needs a hub, the static site has none.

**Sources and hand plans only, no edit list, not compiled (`🧩️sources-not-compiled.md`):** knife, blob brush, shape builder, width profile, curvature, live corners.

**In a wave (after the release):** PDF import, EPS, WebP, GIF and multi-scale export, colour picker with swatches, guides (rulers are in), view rotation, navigator, presentation and outline view, font weight faces, better text layout, own fonts, operations on many layers, job progress.

**Missing, ranked by how often people need it**

| Rank | Missing | Illustrator / Inkscape / Affinity / Figma |
|---|---|---|
| 1 | Several artboards or pages (one artboard today) | all four |
| 2 | Mixed styles within one text; paragraph settings, lists | all four |
| 3 | Reusable components or symbols | all four |
| 4 | Several fills and strokes on one object | Ai, Affinity, Figma |
| 5 | Shared named styles and colour variables | all four |
| 7 | Editable corner radius on any path (live corners) | Ai, Inkscape, Affinity, Figma |
| 8 | Repeat: grid, radial, mirror, symmetry drawing | all four |
| 9 | Pressure-sensitive brushes and brush libraries | Ai, Inkscape, Affinity |
| 10 | Constraints and auto layout | Figma |
| 11 | CMYK, spot colours, ICC, bleed, print marks | Ai, Inkscape (partly), Affinity |
| 12 | Envelope, perspective and free distortion | Ai, Inkscape, Affinity |
| 13 | Blend between shapes; pattern editor | Ai, Inkscape |
| 14 | Mesh gradients | Ai, Inkscape, Affinity (partly) |
| 15 | Prototyping and developer handoff | Figma |
| 16 | Tables, charts, plug-in scripting | Ai, Figma |

## Dry run on the live tree, 16:18 (nothing compiled)

Order: text-weight, picture-metadata, the eight picture lists ending with picture-bytes-one-cache, **paged-imports**, svg-path-steps, text-path-bounds, picture-bytes-notices, trace-luma-span, format-steps, append-save, flat-shape-drag, double-click-nodes. 0 misses, with and without step-a-traits and batch-files after paged-imports. `import-image-refusals` and `gesture-new-press` are already in the tree and are dropped.

- paged-imports was rebuilt by a431ec3b93d3a0c22: it needs neither batch-files nor rebase-step-a any more. batch-files (with its real predecessor, step-a-traits) is left for the first update.
- flat-shape-drag (new): an area shape thinner than one screen pixel in either direction creates nothing; lines excepted; one law.

## Contents of build 3 (closed by the coordinator, 17:40)

From now on only faults found on 6071 come in, each with the coordinator's yes. Nothing is compiled.

| Item | State in the live tree |
|---|---|
| The 12 steps (text-weight, picture-metadata, eight picture lists, paged-imports, svg-path-steps, text-path-bounds, picture-bytes-notices, trace-luma-span, format-steps, append-save) | applied 16:23 |
| flat-shape-drag, double-click-nodes | applied |
| layer-buttons, group-selects-group | applied |
| load-ends-live-operations with load-with-live-operations-law and load-ends-writes-law | not applied: after the second cut is staged |
| gradient-fits-layer, boolean-skips-empty | not applied: after the second cut is staged |
| writer patch (`🩹️apply-patch.py 🗜️writer-packs-only-for-a-declaring-reader.patch`) | not applied: after the second cut is staged |
| unrun-draw-tests (test-only, after picture-bytes-fixtures) | not applied: if ready at the seal |
| TypeScript already in the tree (hex field, load cover, copies before replacing, F2, tree drag) | in the tree |

Not in it: gradient-fits-stroke, colour-interface and the rest of wave 2.

## Condition for `SEMIO_RELEASE_KIND=release`: an already folded document opens
Beside the format steps record. A golden document with a filled genesis and a journal of three edits whose first depends on an operation id that does not exist: it opens, undoes to the cut and no further, takes an edit, saves, reopens and exports; in the native test round and once on the page. Not written yet. Rule: no stored "folded at" field, ever (`🧮️history-bound.md` §C).

## Command numbers (2026-12-24)
The law exists: `drawing/🧪️tests/🧊️first-release` (`released_command_rows_and_mutation_variants_keep_their_places`) holds the released rows as the start of the command table; `toggleLayerLocked` was added to its record. **At release, the record must list every row the release has**: a row that is not recorded is not protected. Every pending list now appends its rows at the end of the table (25 moved, plus round-corners).

## Ticked against the live tree by the finds (24 Dec, ~21:25)
Checked for every list in `🧾️edits/applied.json`: no find that the list replaces still stands. Added after the second cut was staged: fresh-history, history-index, nudge-hold, once-per-press, draw-editor-test-split, picture-bytes-sqlite-tables, text-weight-sqlite-columns, folded-golden, history-bench, gradient-fits-layer, boolean-skips-empty, unrun-draw-tests, load-with-live-operations-law, writer patch.
- `photo-reduce`: six of its edits point at `🚪️io/🖼️image/🦀️.rs`, which `picture-bytes-rows` deleted later (superseded, not missing).
- Not in the tree on purpose: `load-ends-live-operations`, `load-ends-writes-law` (wait for the red run of the law); `history-capacity` (separate, last, only on the coordinator's condition).
- Edits whose replaced text no longer stands because a later list changed it again are not proven by this check.

## Where built products may be kept (25 Dec)
`~/.l` is not a safe place: `snapshotPruneOrphansV1` (`repo` library, `🏗️build/📸️snapshot/🪨️lane-store`) removes every non-dot folder there that holds no snapshot state after 10 minutes. It took `~/.l/keep-a1a6` at 21:26:38 on 24 Dec. Keep products in `/Users/ueli/semio-draw-backup-2026-12-23/` (the second cut's are in `products-27dbb94da19c`).

## Open points from the E measurements (a212240848d584012, 2026-12-25)

- Tool keys are dead after choosing an example from the navbar until the canvas is clicked; D too. Given to a2c402120759eb191 for the live tree.
- Escape leaves the selection in place (D too).
- A stored drawing's cover lasts up to 2.1 s; the aim was 1.5 s.
- Tool buttons highlight about half a second late after a stroke.
- An export folds the tool rail in the test; whether a person sees the same is not checked.
- A number field could not be tested: the inspection panel showed none.
- Cmd+Z and Escape inside a text object are only partly checked.
- A drawing holding a check-in does not open ("stood still for 30 s in RetireHistory", guest); "previous copy" recovers it, the file saved from it does not open.
- Renderer memory 1.2-1.3 GB at a plain start, 1.9 GB peak after New document, no build-up.

## Notes of 26 December (a9ff; from reading, nothing measured by me)

### The layer cap of 1,024
- **What holds it:** `SHOWN_LAYERS` (`🧬️schema/🚧️limits`): what one prepared scene holds; also 65,536 segments and 4,096 top-level items. Not the schema, not the file format. Raising the number alone breaks the display, not the data.
- **What 10,000 needs** (`🏔️large-drawings.md`): rows shared between snapshots (today each of up to 19 history snapshots is a full copy, about 41 MiB at 10,000 layers: it does not fit), one working copy per edit, tiles for painting, an id index for the per-pointer-move loops, a windowed layer list, a scene that holds no copy per layer, honest publication bounds. The sharing and one-copy steps exist as prepared copies, never compiled.
- **Cost:** a slice of its own with several compile rounds and its own measurements; not for the third build. A raised cap for the read-only viewer alone is much cheaper (it copies nothing).

### One history step per action instead of per operation
- Cleaner for a person (an ungroup is one step), and the stored format would not change: an operation's identity can be derived from its edit's identity and position.
- Not cheap: the causal graph seeds and checks operation identities (reopen, remote dependencies, the hub). The real bound then becomes bytes (the 80 MiB archive), which nothing enforces today; it needs a byte budget first.
- It must be decided before the first release either way: a later version that accepts more history makes files an older page refuses.
- **Recommendation:** not now. With `history-capacity` an ungroup of 1,000 shapes costs 2 % to 5 % of a drawing's room, and `fresh-history` is the way out.

### The sentence for an action that does not fit
Code `history.action-too-large`, used when smaller changes still fit (the full-history sentence stays for none left). It needs `HistoryFull` to carry the two numbers. Not written.
- EN "This action needs {n} history steps and this drawing has {m} left, so nothing was changed. Change fewer layers at once, or start a fresh history (File menu)."
- DE "Diese Aktion braucht {n} Schritte im Verlauf, diese Zeichnung hat noch {m} frei. Deshalb wurde nichts geändert. Ändere weniger Ebenen auf einmal oder beginne einen neuen Verlauf (Menü Datei)."
- The menu entry exists only with `fresh-history`; without it the last sentence reads "… or export it as JSON and import it into a new drawing." / "… oder exportiere sie als JSON und importiere die Datei in eine neue Zeichnung."

## Page lists applied to the live tree (26 December, 17:07)

`commit-hold`, `cover-focus`, `export-owner`, `command-opening`, `import-kept`, in that order, each whole, anchors without fault; all 46 edits (18 files) read back on disk. Copies before: `.cache/after-picture/17983012453…`–`17983012455…` (one folder per list, named after it). The law `🧭️input-funnel/🧪️tests/🚪️guest-callers` is in the tree. Not yet run: no law and no type check since these lists (held until the core build's first crate compiles). Order then, one at a time: guest-callers, document switch, retained-turn, funnel.

Laws for those lists, 18:10, one at a time: guest-callers 1/1, document switch 25/25 (bun), retained-turn 3/3 (bun), command funnel 17/17 (vitest; its paste laws do not run under bun). No type check.

## JSON import of many layers (a212's finding, 26 December)
- **Second build:** a picked file is sent as one command; its wire takes 64,000 characters (`COMMAND_WIRE_CONTENT_BYTES`), a file of about 48 KB: about 100 exported layers. Larger ones are not sent; the shell raises the transfer notice `import-command-limit` (a212 saw no message: whether the notice is visible was not traced). The advice "export JSON, import into a new drawing" holds there only up to about 100 layers.
- **Third build:** `importDocument` takes the paged file route (`paged-imports`, up to 32 MiB, JSON included). It writes the import as one edit of operations, so it needs `history-edit-op-limit` above 128. Law: list `json-import-law`.

## Preview-e4 changes brought into the live tree (26 December, 22:00)

Edit lists `e4-storage-limit`, `e4-busy-sign`, `e4-import-and-export-size` (applied; copies `.cache/after-picture/17983188033…`–`17983188035…`) and nine new files (`🏪️store/🌐️browser-store/🧱️readable`, `📚️DocumentLibrary/🧱️storage-limit`, `🏛️ShellHost/⏳️busy-sign`).

- Limit: the reader's 65,536 (`HistoryReadLimits::MAXIMUM_FIELDS`). The page mirrors it in `OPERATIONS_PER_EDIT_V1`; a law reads the Rust source and fails when they differ. Store refusal, outbox rule, export gate and panel (safety net, without "in this preview" and without the 48 KB sentence).
- Import: the paged route (32 MiB) is what the host takes when the program declares it; the only size sentence left for files is above 32 MiB on export. The command-wire refusal keeps its size in KB for programs without the route.
- Drop: unchanged, WITH position. Not verified that the third build's paste with position carries many shapes (needs a9ff1a512280a75ad's law or a run).
- Busy sign and "import failed" as in the preview.
- Laws: storage-limit 4/4, busy-sign 1/1, browser store 15/15, funnel 17/17, guest-callers and switch 13/13, DocumentLibrary 67/67; in-memory type check of the touched sources clean apart from `bun:test` types. Nothing run in a browser; no law for the wired panel, the export gate or the export size sentence.

### Honest status line (proposal, not built)

The host cannot tell today whether what it stored is what the program holds. The core would have to publish:
1. the document revision with every turn or completion that changes the document (completions carry one; not every change is a completion);
2. the revision that an archive read contains, in the read's reply (today only bytes);
3. for appended saves, the revision the appended part reaches.
The host then records that revision with the stored head (additive field) and says "Saved" only while the stored revision equals the program's current one; otherwise "Saving…", or why it is not saved (beyond the limit, storage full, refused). No timer and no guess.

## From the e5 round (26/27 December)

- Dragging one shape in a drawing of 1,000 takes about 390 ms from release to stored (median of 6): far from fluent.
- Colour vision and the in-place entry line are not in the preview core (its wasm publishes neither): they must be in the new core and tried then. Both readers in the host now read the records.
- Importing a dropped or pasted picture stops the program in the preview core (`original work loan callback spent 65585 of 65536 issued work units`, stage image-import).

## Host changes of 26 and 27 December in the live tree (checked on disk 27 December, 01:50)

Checked by script: every TypeScript edit of the lists below against the tree. Edits no longer found literally (`commit-hold` 2, `export-owner` 1, `import-kept` 1, `lost-gesture` 3) were rewritten by a later list; the lines that replaced them are there. Browser column: whether the change is in the sources of preview e5 (`~/semio-draw-backup-2026-12-23/sources-preview-e5`), the newest build a browser round used. **No build of the live tree itself has run in a browser.** Being in e5 does not say that each behaviour was walked.

| Lists (26 December unless said) | In the tree | In e5 |
|---|---|---|
| `reactor-call-loan` (loan per reactor call), `commit-hold`, `cover-focus`, `export-owner`, `command-opening`, `import-kept` | yes | yes |
| `e4-storage-limit`, `e4-busy-sign`, `e4-import-and-export-size` | yes | yes (a few lines differ: the live port) |
| `type-ahead-keys` | yes | yes |
| `edit-bytes-limit` (27 December; limit infinite until `picture-reopen` is measured) | yes | **no, never seen in a browser** |
| `lost-gesture` (27 December) | yes | **no, never seen in a browser** |
| `tool-choice` (27 December) | yes | **no, never seen in a browser** |
| `drop-refusal` | no, preview only | — |

Copies before the four lists of 27 December: `.cache/after-picture/17983310923*-t62…t65` (`python3 -I -B apply-after-picture.py --back --group t62 …`).

Laws after applying, one at a time (27 December): the lists' own and the funnel, ledger, switch and utility laws pass (bun; vitest through `repo test-file` for the DOM ones). `repo typecheck` of the 23 touched files (ran here, 12 minutes): two errors were from these changes and are fixed by hand (`applySetActiveUtilityEffect` takes `inputSeq: number | null`; the meta law's chunk entry has `records`); not type-checked again. Four remain that these lists did not introduce (`ActionDefinition.repeatMerges` twice, `CanvasLayerRecord.secondaryPresses`, module `@semio-tech/ui-contract/colour/vision`), probably generated types not refreshed (six typegen targets were reported unrefreshed; not verified).

First test of the third core: `PRODUCTS=<new …/browser/prototype> 🧪️load-bench/pencil.sh` (20, 100, 300 strokes; 80 and 400 samples; press time and memory per stroke, reopened in a fresh instance). One bench at a time. The bench's page half is `🗑️generated/host.mjs`, built from the preview clone: it has none of the live tree's host changes.

## Before the cut: stale generated types and the four type errors (27 December, by reading and a content script; nothing generated or compiled)

| Error | Cause | What to do |
|---|---|---|
| `ActionDefinition.repeatMerges` (2) | Rust has it (`📇️action-definition`), the generated manifest twin does not | `repo run @semio-tech/framework-rs:generate` — compiles Rust: **a1a6's queue** |
| `CanvasLayerRecord.secondaryPresses` | hand-written TypeScript type lacked the field (plugins write it, wgpu reads it) | fixed in `📐️Canvas2dHost/🖍️layer-paint/🟦️.ts`; not type-checked again |
| `@semio-tech/ui-contract/colour/vision` | the source is there, `package.json` exports no `./colour/*` path | part of the unapplied lists `colour-modules` / `colour-interface`. Nothing imports `👁️colour-vision` or `🎨️ColourPicker` yet, so only the type check sees it |

Vite strips types, so these do not by themselves stop a page bundle; a type-check step would.

**All generated TypeScript twins that lag their Rust source:** `python3 -I -B 🧪️stale-twins/twins.py <repository>` (reads only, under a minute; report `🧪️stale-twins/report.md`). It compares names, not file times: the manifest twin was rewritten on 26 December 20:21 and still lacks a field of 24 December, so file times prove nothing. Heuristic (same-named types; macros not followed; non-type outputs such as styling tokens not covered). Today: 14 types in 3 files, all three generators compile Rust, so all go to a1a6's queue before the cut:

- `repo run @semio-tech/framework-rs:generate`: `ActionDefinition` (repeatMerges), `AppDefinition` (utilityGroups), `QuotaSchema` (minimumMemoryBytes), `UiInputNode` (maxLength, maxBytes), `UiNode` (componentScene)
- `repo run @semio-tech/framework-os-shell-rs:typegen`: `ShellState`, `ShellCommand`, `ShellError`, `ShellCapability`, `DockUiState`, `LayoutNode`
- `repo run @semio-tech/framework-actor-rs:typegen`: `JobReplayRoute`, `Mailbox`, `Payload`

The type check of 27 December also reported `ui-contract-rs:generate`, `ui-rs:generate` and `ui-styling-tokens:generate` as not refreshed (not examined).

## Every list against the live tree (27 Dec, read by script: a list is applied when none of its finds still stands)
`superseded` = withdrawn in check-all-plans.py. `no edit list` = a plan or script source without a JSON list. Not listed here: the prepared scripts (bulk option A, editor test-support crate), not applied.

| List | State | Owner | Note |
|---|---|---|---|
| anchor-align | not applied | nodes/text | 8 edits |
| batch-files | not applied | Draw: colour, export, view | 47 edits |
| blob-byte-transfer | not applied | Draw: picture transfer | 29 edits |
| blob-hub-checks | not applied | Draw: picture transfer | 29 edits, 2 anchors no longer stand (needs repair) |
| blob-reference-type | not applied | Draw: picture transfer | 6 edits |
| bulk-copy-law | not applied | a9ff | 1 edits |
| bulk-refusal-law | not applied | a9ff1a512280a75ad | 3 edits |
| byte-tree-port | not applied | Draw: text | 68 edits; 1 texts occur already, 64 finds stand |
| changed-row-work | not applied | Draw: limits | 29 edits; 3 texts occur already, 26 finds stand |
| cleanup-slice | not applied | Draw: close demand | 2 edits; not registered in check-all-plans.py |
| colour-interface | not applied | Draw: colour, export, view | 160 edits; 2 texts occur already, 157 finds stand |
| colour-modules | not applied | Draw: colour, export, view | 3 edits |
| command-wake | not applied | OS shell: document switch | 4 edits |
| crossing-log | not applied | OS shell: document switch | 7 edits |
| drop-refusal | not applied | OS shell: document switch | 12 edits; not registered in check-all-plans.py |
| emitter-mount | not applied | Draw: live to green | 2 edits; not registered in check-all-plans.py |
| eps-export | not applied | Draw: colour, export, view | 38 edits, 1 anchors no longer stand (needs repair) |
| explicit-mutation-arms | not applied | Draw: text | 40 edits |
| export-losses | not applied | Draw: colour, export, view | 46 edits, 3 anchors no longer stand (needs repair) |
| export-notices | not applied | Draw: colour, export, view | 17 edits; not registered in check-all-plans.py |
| export-route | not applied | Draw: colour, export, view | 124 edits, 7 anchors no longer stand (needs repair) |
| fonts-alternates | not applied | Draw: text | 14 edits, 6 anchors no longer stand (needs repair) |
| fonts-cjk | not applied | Draw: text | 1 edits |
| fonts-fallback | not applied | Draw: text | 81 edits, 8 anchors no longer stand (needs repair) |
| fonts-layout | not applied | Draw: text | 15 edits |
| fonts-on-demand | not applied | Draw: text | 73 edits, 14 anchors no longer stand (needs repair) |
| fonts-oracle-tests | not applied | Draw: text | 2 edits |
| fonts-phase-b | not applied | Draw: text | 230 edits, 50 anchors no longer stand (needs repair) |
| fonts-shaper | not applied | Draw: text | 43 edits; 6 texts occur already, 37 finds stand |
| fuel-overspend-probe | not applied | a9ff1a512280a75ad | 2 edits |
| gradient-fits-stroke | not applied | picture readers | 1 edits, 1 anchors no longer stand (needs repair) |
| guides | not applied | Draw: guides | 250 edits, 111 anchors no longer stand (needs repair) |
| history-capacity | not applied | a9ff | 2 edits |
| history-room-units | not applied | main session | 1 edits |
| hydration-batch-ends-without-progress | not applied | a063 | 1 edits, 1 anchors no longer stand (needs repair) |
| large-a-1-paged-tables | not applied | Draw: limits | 39 edits |
| large-a-2-sliced-keys | not applied | Draw: limits | 3 edits, 1 anchors no longer stand (needs repair) |
| layer-view | not applied | Draw: limits | 5 edits |
| load-then-view-command-law | not applied | a063 | 1 edits |
| measure | not applied | nodes/text | 30 edits |
| merge-with-gesture-law | not applied | a063 | 1 edits |
| native-holds-once | not applied | Draw: close demand | 2 edits |
| notices-5-9 | not applied | Draw: colour, export, view | 17 edits |
| pdf-import | not applied | Draw: colour, export, view | 3 edits |
| pdf-import-port | not applied | Draw: colour, export, view | 66 edits |
| pdf-one-reader | not applied | Draw: colour, export, view | 20 edits, 1 anchors no longer stand (needs repair) |
| picture-asset | not applied | main session | 47 edits; 1 texts occur already, 23 finds stand; not registered in check-all-plans.py |
| picture-audit | not applied | main session | 6 edits; not registered in check-all-plans.py |
| picture-bytes-flate | not applied | main session | 47 edits; 1 texts occur already, 46 finds stand |
| picture-original | not applied | main session | 3 edits |
| picture-rows | not applied | main session | 59 edits |
| picture-shell-readers | not applied | main session | 9 edits |
| pixels-split | not applied | Draw: colour, export, view | 9 edits; 1 texts occur already, 6 finds stand |
| raster-encoders | not applied | Draw: colour, export, view | 16 edits |
| rebase-step-a | not applied | Draw: colour, export, view | 13 edits; not registered in check-all-plans.py |
| regions-command-laws | not applied | a063 | 1 edits |
| round-corners | not applied | picture readers | 42 edits, 1 anchors no longer stand (needs repair) |
| select-same | not applied | nodes/text | 15 edits |
| shared-list-defaults | not applied | Draw: limits | 6 edits |
| shell-detached-words | not applied | Draw: inspector | 10 edits |
| shipped-roots | not applied | Draw: text | 3 edits |
| step-a-freshness | not applied | Draw: colour, export, view | 13 edits |
| step-a-rest | not applied | Draw: colour, export, view | 13 edits |
| step-a-traits | not applied | Draw: colour, export, view | 13 edits |
| text-weight-face-notice | not applied | main session | 1 edits, 1 anchors no longer stand (needs repair) |
| text-weight-fonts | not applied | main session | 26 edits, 2 anchors no longer stand (needs repair); not registered in check-all-plans.py |
| turn-deadline | not applied | Draw: close demand | 5 edits, 2 anchors no longer stand (needs repair); not registered in check-all-plans.py |
| unknown-window-refused | not applied | a9ff | 10 edits |
| view-features | not applied | Draw: colour, export, view | 225 edits; 1 texts occur already, 199 finds stand |
| view-mounts | not applied | Draw: colour, export, view | 10 edits |
| view-native | not applied | Draw: colour, export, view | 0 edits; not registered in check-all-plans.py |
| view-preferences | not applied | Draw: colour, export, view | 0 edits; not registered in check-all-plans.py |
| worker-idle-bound | not applied | a063 | 10 edits |
| worker-idle-bound-law | not applied | a063 | 1 edits |
| worker-pass-page-renewal | not applied | a063 | 1 edits |
| banded-bands | no edit list | MAIN | script source 🐍️edits.py |
| banded-filter | no edit list | MAIN | script source 🐍️edits.py |
| document-switch | no edit list | PATHS | plan source 🧵️plan-job-progress.md |
| geometry-tools | no edit list | MAIN | plan source 📦️plan-geometry-tools.md |
| job-progress | no edit list | PATHS | plan source 🧵️plan-job-progress.md |
| layer-depth | no edit list | MAIN | script source apply-depth.py |
| layer-index | no edit list | MAIN | script source apply-index.py |
| list-operations | no edit list | MAIN | script source apply-list-operations.py |
| multi-user | no edit list | MAIN | script source apply-multi-user.py |
| multi-user-after-step-a | no edit list | MAIN | script source apply-multi-user.py |
| multi-user-wide | no edit list | MAIN | script source apply-multi-user.py |
| one-copy | no edit list | MAIN | script source apply-one-copy.py |
| outlines | no edit list | PATHS | plan source 🧵️plan-outlines.md |
| prepared-copies | no edit list | MAIN | script source apply.py |
| regions | no edit list | PATHS | plan source 🧵️plan-regions.md |
| shared-rows | no edit list | MAIN | script source apply-shared.py |
| split-crates | no edit list | MAIN | script source split-draw-crates.py |
| tools | no edit list | PATHS | plan source 🧵️plan-tools.md |
| asset-rules | superseded (withdrawn 2026-12-24) |  | 🖼️pictures-after-release.md |
| dead-code | superseded (withdrawn 2026-12-24) |  | 🖼️pictures-after-release.md |
| orientation | superseded (withdrawn 2026-12-24) |  | 🧭️third-build.md §3 |
| picture-clean-paths | superseded (withdrawn 2026-12-24) |  | 🖼️pictures-after-release.md |
| publication-path | superseded (withdrawn 2026-12-24) |  | 🖼️pictures-after-release.md |
| stream-mount | superseded (withdrawn 2026-12-24) |  | 🖼️pictures-after-release.md |
| admission-stall-ends | applied | Draw: lost gestures |  |
| after-picture-fixes | applied | Draw: live to green | 1 of 2 texts changed again by later lists |
| append-save | applied | Draw: browser store | 3 of 12 texts changed again by later lists |
| archive-load-pace | applied | Draw: browser store |  |
| archive-load-progress-trace | applied | a063 | ; not registered in check-all-plans.py |
| boolean-skips-empty | applied | picture readers |  |
| browser-store-durability | applied | Draw: browser store | 2 of 11 texts changed again by later lists |
| browser-store-fixes | applied | Draw: browser store | 1 of 6 texts changed again by later lists |
| browser-store-lane | applied | Draw: browser store | 7 of 42 texts changed again by later lists |
| browser-store-library | applied | Draw: document library | 9 of 13 texts changed again by later lists |
| browser-store-session | applied | Draw: browser store | 5 of 20 texts changed again by later lists |
| browser-store-topbar | applied | Draw: browser store | 5 of 11 texts changed again by later lists |
| check-in-law-admission | applied | a063 | 2 of 2 texts changed again by later lists |
| check-in-load-law | applied | a063 | 1 of 1 texts changed again by later lists |
| command-opening | applied | OS shell: document switch |  |
| commit-hold | applied | OS shell: document switch | 2 of 10 texts changed again by later lists |
| commit-order | applied | OS shell: document switch | 7 of 13 texts changed again by later lists |
| component-reuse-driver | applied | Draw: component reuse | ; not registered in check-all-plans.py |
| component-reuse-stages | applied | Draw: component reuse | ; not registered in check-all-plans.py |
| cover-focus | applied | OS shell: document switch |  |
| document-switch-shell | applied | OS shell: document switch | 13 of 47 texts changed again by later lists |
| document-switch-turns | applied | OS shell: document switch |  |
| double-click-nodes | applied | nodes/text |  |
| draw-editor-test-split | applied | main session | 3 of 3 texts changed again by later lists |
| draw-refusal-notices | applied | picture readers |  |
| draw-tools-ungrouped | applied | Draw: inspector |  |
| dxf-astral-characters | applied | Draw: live to green |  |
| e4-busy-sign | applied | OS shell: from preview-e4 | ; not registered in check-all-plans.py |
| e4-import-and-export-size | applied | OS shell: from preview-e4 | ; not registered in check-all-plans.py |
| e4-storage-limit | applied | OS shell: from preview-e4 | ; not registered in check-all-plans.py |
| edit-bytes-limit | applied | OS shell: document switch |  |
| empty-birth | applied | Draw: browser store |  |
| export-owner | applied | OS shell: document switch | 2 of 14 texts changed again by later lists |
| flat-shape-drag | applied | nodes/text |  |
| folded-golden | applied | Draw: browser store |  |
| format-steps | applied | main session | 2 of 16 texts changed again by later lists |
| freehand-tools-stay | applied | draw: freehand tools stay active |  |
| fresh-history | applied | Draw: browser store | 5 of 15 texts changed again by later lists |
| fuel-not-truncated-on-32-bit | applied | a063 |  |
| german-spelling | applied | MAIN | script source apply-german-spelling.py |
| gesture-new-press | applied | nodes/text |  |
| gradient-fits-layer | applied | picture readers |  |
| group-selects-group | applied | nodes/text |  |
| guest-turn-fuel-ceiling | applied | a063 |  |
| history-bench | applied | Draw: browser store |  |
| history-edit-op-laws | applied | a9ff | 1 of 2 texts changed again by later lists |
| history-edit-op-limit | applied | a9ff |  |
| history-head-save | applied | Draw: browser store | 1 of 1 texts changed again by later lists |
| history-index | applied | a9ff |  |
| history-room | applied | MAIN | plan source 🧱️plan-history-room.md |
| history-room-gaps | applied | main session | 5 of 40 texts changed again by later lists |
| history-room-open | applied | main session | 1 of 53 texts changed again by later lists |
| huge-fuel-load-law | applied | a063 | 1 of 1 texts changed again by later lists |
| huge-fuel-load-law-running-clock | applied | a063 |  |
| hydration-retirement-diagnostic | applied | a063 |  |
| image-import-loan | applied | a9ff1a512280a75ad |  |
| import-image-refusals | applied | a431ec3b93d3a0c22 |  |
| import-kept | applied | OS shell: document switch | 1 of 8 texts changed again by later lists |
| inspector-one-geometry | applied | Draw: inspector |  |
| json-import-law | applied | a9ff |  |
| labels-export-defaults | applied | Draw: inspector |  |
| labels-section-titles | applied | Draw: inspector |  |
| language-switch | applied | Draw: live to green |  |
| layer-buttons | applied | main session (layer buttons, new drawing |  |
| limit-refusal | applied | Draw: limits | 1 of 37 texts changed again by later lists |
| load-ends-live-operations | applied | a063 | 1 of 4 texts changed again by later lists |
| load-ends-writes-law | applied | a063 |  |
| load-refuses-queued-writes | applied | a063 |  |
| load-refuses-queued-writes-law | applied | a063 |  |
| load-with-live-operations-law | applied | a063 | 2 of 2 texts changed again by later lists |
| lost-gesture | applied | OS shell: document switch | 5 of 18 texts changed again by later lists |
| lost-gesture-law | applied | Draw: lost gestures | 2 of 2 texts changed again by later lists |
| never-opened-golden | applied | a063 |  |
| new-drawing | applied | main session (layer buttons, new drawing | 4 of 38 texts changed again by later lists |
| nudge-hold | applied | Draw: inspector | 2 of 59 texts changed again by later lists; not registered in check-all-plans.py |
| number-field-rounding | applied | Draw: inspector |  |
| once-per-press | applied | Draw: inspector | ; not registered in check-all-plans.py |
| paged-imports | applied | a431ec3b93d3a0c22 | 2 of 15 texts changed again by later lists |
| pencil-strokes-keep-memory-flat-law | applied | a063 |  |
| photo-reduce | applied | main session | 14 of 20 texts changed again by later lists |
| picture-bytes-core | applied | main session | 1 of 17 texts changed again by later lists |
| picture-bytes-fixtures | applied | main session | 5 of 36 texts changed again by later lists |
| picture-bytes-notices | applied | picture readers |  |
| picture-bytes-one-cache | applied | main session |  |
| picture-bytes-port | applied | main session |  |
| picture-bytes-producers | applied | main session | 1 of 4 texts changed again by later lists |
| picture-bytes-readers | applied | main session | 7 of 232 texts changed again by later lists |
| picture-bytes-rows | applied | main session | 4 of 75 texts changed again by later lists |
| picture-bytes-sqlite-tables | applied | picture readers |  |
| picture-bytes-typescript | applied | main session |  |
| picture-metadata | applied | main session |  |
| picture-names | applied | Draw: colour, export, view |  |
| picture-reopen | applied | a9ff1a512280a75ad |  |
| picture-sweep-law | applied | a9ff1a512280a75ad |  |
| playground-check | applied | Draw: live to green |  |
| press-after-fill-edit-law | applied | a063 | 1 of 1 texts changed again by later lists |
| press-after-pencil-stroke-law | applied | a063 | 1 of 1 texts changed again by later lists |
| producer-retire-stays-retiring | applied | a063 |  |
| quantum-export-pdf | applied | picture readers |  |
| raster-export-spans | applied | picture readers |  |
| reactor-call-loan | applied | Draw: browser store | ; not registered in check-all-plans.py |
| refusal-jobs | applied | main session |  |
| refusal-map-order | applied | main session |  |
| refusal-phases | applied | main session |  |
| refusal-shell | applied | main session |  |
| retained-advance-diagnostic | applied | a063 |  |
| save-without-read-back | applied | Draw: browser store |  |
| select-on-v | applied | Draw: inspector | 2 of 17 texts changed again by later lists |
| shell-effect-shows-notice | applied | a063 |  |
| static-site | applied | Draw: static site | ; not registered in check-all-plans.py |
| storage-blocked | applied | Draw: browser store | 4 of 11 texts changed again by later lists |
| stroke-region-without-union | applied | a063 |  |
| stuck-admission-phase | applied | Draw: lost gestures |  |
| svg-path-steps | applied | picture readers |  |
| takeover-quiet | applied | Draw: browser store | 3 of 13 texts changed again by later lists |
| takeover-retire | applied | Draw: browser store | 1 of 3 texts changed again by later lists |
| test-targets | applied | MAIN | script source 🧪️apply-test-target-edits.py |
| text-path-bounds | applied | picture readers |  |
| text-weight | applied | main session |  |
| text-weight-sqlite-columns | applied | picture readers |  |
| tool-choice | applied | OS shell: document switch | 1 of 17 texts changed again by later lists |
| trace-luma-span | applied | picture readers |  |
| trap-close-demand | applied | Draw: close demand |  |
| trap-close-demand-2 | applied | Draw: close demand |  |
| trap-encoder | applied | main session |  |
| trap-encoder-size | applied | main session |  |
| turn-slice-ceiling | applied | a063 |  |
| turn-slice-ceiling-law | applied | a063 |  |
| type-ahead-keys | applied | OS shell: document switch |  |
| undo-truth | applied | main session (undo truth) |  |
| unrun-draw-tests | applied | main session |  |
| utility-group-labels | applied | Draw: inspector | 2 of 18 texts changed again by later lists |
| worker-fault-shows-cause | applied | a063 |  |

## Scope, 27 December (coordinator's decision: frozen; cures only)
**Still in, after the pencil, gesture and archive laws, one at a time with their laws:** `unknown-window-refused`; `worker-idle-bound` with its law; option A for bulk edits only under the two-round rule; `history-capacity` only if its bench passes.
**Not in the third cut (first update):** `colour-modules`, `colour-interface`, `view-features` and all `view-*`, `step-a-*`, `notices-5-9`, the `pdf-*` lists, `picture-*` (except the two cures already in), `raster-encoders`, `round-corners`, `select-same`, `anchor-align`, `measure`, `regions`, fonts and text-weight, `shared-list-defaults`, `shell-detached-words`.
**Withdrawn, disproved:** `worker-pass-page-renewal`, `turn-deadline`.
**The three generators** (`framework-rs:generate`, `framework-os-shell-rs:typegen`, `framework-actor-rs:typegen`) still run before the cut.

**Is an excluded list needed by something in the tree?** Checked by search, not by a build: the Draw manifest names no action of the excluded lists (select-same, anchor align/distribute, presentation, PDF import, colour vision, measure), so no visible command leads nowhere. Unmounted and unused files of excluded features lie in the tree (`anchor-align`, `select-same`, `presentation`, `colour-vision`, window option `vision`): they are not compiled or imported. Not checked: TypeScript type errors (no type check run), and Rust calls without counterpart only as far as the crates compiled so far.

## Lane starvation cure (27 December)

| List | State |
|---|---|
| `lane-bounded-bypass` (TypeScript mailbox and its law) | **applied** 15:31 (`.cache/after-picture/1798381892084259000-t68`), on disk at 16:14. Mailbox laws 14/14; actor tests 119 pass, 4 fail in `🖼️wire-turn` typed-operation-page (commit-witness; files changed by the merge at 03:38, they do not use the mailbox) |
| `lane-bounded-bypass-rust` (Rust `Mailbox`, shared fixture, the TypeScript law that reads it) | **not applied**: a1a6fa0ee0903358a still compiles from the live tree |

## 27 December, 16:30: the host lists checked by what they do

| List | Verdict | Evidence in the live tree |
|---|---|---|
| `reactor-call-loan` | preserved | retained-turn law 3/3 |
| `commit-hold` | changed (stricter: three calm turns, was one) | commit-order law 7/7; `opening-input` law still expects the old count (red, 6 pass 1 fail) |
| `cover-focus` | preserved | document-switch law 5/5 |
| `export-owner` | preserved by reading, not proven | `host-effects:236` says an interrupted export; `opening-hold` law does not load (`owners.json` missing) |
| `command-opening` | preserved | guest-callers law 1/1 |
| `import-kept` | changed, by reading | their `selectedFileReplacementV1` with `persistence.published()` in `document-load-effects`; no law |
| `e4-storage-limit` | preserved, export gate changed | 65,536 operations and `beyondStorageV1` in the browser store and library; storage-limit law 6/6. Export no longer asks `beyondStorageV1`: it reads the staged file back (`export-beyond-reader`); not verified that this refuses too many operations |
| `e4-busy-sign` | preserved | law 1/1 |
| `e4-import-and-export-size` | preserved | `export-effects:36` |
| `type-ahead-keys` | preserved, extended by them | law 2/2 |
| `edit-bytes-limit` | preserved (still no limit) | storage-limit law 6/6 |
| `lost-gesture` | one part lost (`meant()`), cured another way | `tool-key-holds-press` below; queued paths sent whole (pointer-lane laws 7/7) |
| `tool-choice` | changed (their per-shell order) | a tool key still selects only (`select: true`), a late program switch still loses to a newer choice; their law does not load (`orders.json` missing) |

Also not loading for missing fixtures: browser-store (`thumbnail-authority.json`), `engagement-line-order`, `engagement-pointer` (`branch-controls.tsx`), window-search.

**Applied today:** `lane-bounded-bypass`; `gesture-lanes-per-root` (ledger `registerGestureLaneV1(root, lane)`, key dispatcher, canvas passes its shell root; before it every key command threw); `tool-key-holds-press` (a press after a tool key is sent once the tool is taken up; law red before, green after). Ledger laws 61/61, key chain 4/4.

## Preview cures for the live tree (lists written, none applied, none type-checked)

| Cure | Does the live tree do it another way? | List |
|---|---|---|
| tool stays after a stroke and a text | yes: the draw core keeps freehand tools (`freehand-tools-stay`, needs the core build); a late switch loses to a newer choice | none |
| tool click order | no: a tool button does not wait behind gestures | `tool-click-order` (no law yet) |
| words kept when the text editor opens late | partly: they give the field its focus back; no short first wait, no keeping | `late-editor-keeps-words` |
| stuck cover with "Go on" | no | none yet: new module `📚️DocumentLibrary/🪤️stuck-program` (4 files in `src-e11`) and its wiring |
| picker extensions | no: `.semio-document` reaches the picker, which takes no hyphen | `picker-extensions` |
| smoothing | no | none yet: new module `📐️Canvas2dHost/🪡️freehand-smoothing` and wiring in `🗂️layers-session` (283 lines apart) |
| `drop-refusal`, memory limit (`🧠️guest-memory`) | **preview only** | — |

## The 4 red actor tests (`🖼️wire-turn`, typed-operation page)

They expect the page lanes of the fixture and schema, which end at lane 18; the code declares lane 19 (window selection) with its own acknowledgement. **Not from the merge** (I said so earlier; wrong): the preview cut and the tree before the merge have the same code and the same fixture of 20 December.

## 27 December, 16:45: after the second round

- Applied: `tool-click-order` (+ its law), `picker-extensions` (+ law), `stuck-program-cover` (new module `📚️DocumentLibrary/🪤️stuck-program`; law: stall bound, dialog named by its sentence, EN/DE, scrolls so no edge clips it). None has been in a browser.
- Not applied: `late-editor-keeps-words`. Its component law does not load: `🔨️modules/🖱️ui/🧱️elements/🌳️Tree/ownership.ts` is not there, so no red and green. The law list was taken back.
- Smoothing: not ported; question in `🪡️smoothing-question.md` (recommendation: core, not host).
- Lane 19: schema and fixture declare window selection and mark witness and selection pages as answered by their own receiver; the schema also had an old message count, page count and lane bound. Wire-turn laws 37/37. `typed-operation-page/exports.test.ts` still expects lane 16 as the highest (old, not one of the four).
- Law files that do not load, none of them ever in our trees (the other machine's): `opening-hold/owners.json`, `tool-choice/orders.json`, `browser-store` `🧫️fixtures/thumbnail-authority.json`, `route-and-chrome` `🧫️fixtures/window-search.json`, `engagement-line-order/ownership.ts`, `🌳️Tree/ownership.ts`. Arrived meanwhile: `browser-documents` `🧫️transfers.json` (14/14), `🌳️Tree/branch-controls.tsx`.
