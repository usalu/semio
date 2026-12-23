# 🛬️ Raster landing order (2026-12-23, checked against live at 22:32)

Dry runs: cumulative, in the order below, on scratch copies of the touched live files. Nothing applied, nothing compiled.
Live moves: the raster export files were rewritten at 22:26:52 while this was made. Re-run the dry run right before applying.

| # | Item (owner) | Patch / notes | State on live | Overlaps (files) | Who adapts |
| --- | --- | --- | --- | --- | --- |
| 1 | Images by content, stroke (press) ids (colour) | no patch; `next-sync-2026-12-23.md`, `colour-wgpu-content-apply.py` | already in live (`press`, `PUBLISHED_IMAGES`, superseded images) | second wave: scene projection, paint host, wgpu paint2d, commands | done: the second wave adapted (merged into `second-wave-mount-live.patch`) |
| 2 | Previews: live stroke, retouch, held (geometry) | no patch; side-session note `geometry-sync-files.md` | already in live (`🖌️live-stroke`, `👣️retouch-preview`, `📌️held-previews`, `🪢️compaction`) | second wave: `✍️gesture`, `🖥️raster-host`, `🔲️pixels/✍️editing`, `Paint2dHost` | done in the live patch; geometry still owes pen pressure in the previews |
| 3 | Second wave (content) | `second-wave-mount-live.patch`, 328 files (12 new, 3 deleted) | `patch -p1 -E -F0`: no reject, no fuzz | 5 with #4, 3 with #5, 6 with #6, 2 with #8 (`Cargo.lock`, `📋️build-owners.json`), 13/14/64/28 with tile steps | - |
| 4 | Keyboard: "Image" tab (colour) | `keyboard-react-selection.patch`, `notes-keyboard-react-2026-12-23.md` | clean on top of #3 | #3: inspection panel and its selection test, app assembly, app, fault-notices fixture; #6: config test; tiles: inspection, fault notices, app assembly | tile authors re-cut |
| 5 | Keyboard: native areas, Escape (colour) | `keyboard-wgpu.patch`, `notes-keyboard-wgpu-2026-12-23.md`, `note-escape-owner-2026-12-23.md` | clean | #3: wgpu events (2), paint2d; #6: wgpu keyboard; #7b: dock chrome paint | none textually |
| 6 | Straight lines (colour) | `keyboard-lines.patch`, `notes-keyboard-lines-2026-12-23.md`; needs #4 and #5 | clean after #4, #5 | #3: keyboard, gesture, pixel keys, transform tool, raster host, `✍️editing` | **colour: after #3 `push` takes a pressure.** `⌨️keyboard/🦀️.rs:210 stroke.push(end)` and `🖌️pixel-tools/🦀️.rs:170 gesture.push(end)` will not compile |
| 7a | Local edit limit (content) | `local-edit-limit.patch`, `notes-edit-limits-2026-12-23.md` | clean | #7b: worker document backbone TS; `framework-document-references`: 5; wiring patch: 1 test | - |
| 7b | Refusal rule (content) | `refusal.patch` (`-E`), `notes-oversized-edit-2026-12-23.md` | **1 hunk fails**: `🎠️kernel/📜️history/🦀️.rs` array length | #7a, #7c, #7d, document references (8), keyboard-wgpu (1) | refusal author: live's array is already 125 (someone else added a notice); make it 126 |
| 7c | Write archive | `write-archive.patch` | clean | #7b: actor folder endpoint | - |
| 7d | False diverged | `false-diverged.patch` (**not** `-after-refusal`, obsolete) | clean | #7b: actor hub link | - |
| 8 | Reactor split | `reactor-split.patch`, `reactor-split.py`, `notes-reactor-test-limits-2026-12-23.md` | clean after #1-#7 | #3: `Cargo.lock`, build owners; tile part A: build owners | split author: re-run the script if reactor folders move |
| 9a | References (prerequisites of tiles) | `framework-blob-transfer-references.patch`, `framework-document-references.patch`, `notes-live-reference-type-and-export-2026-12-23.md` | blob-transfer: its 3 sync files are already in live, only the worker images test hunk is left (drop the rest). Document references: clean after #7 | #7a (5), #7b (8) | author: re-cut blob-transfer |
| 9b | Accessor, image tile commands | `step-d-asset-accessor-2.patch`, `tiles-image-tiles-retry/-image-tile-commands/-actor-host-test-targets.patch` (`tiles-overlay.py`) | clean (script's lock edits not exercised) | #3: 13 raster files (textually fine), #4: inspection panel | - |
| 9c | Tile stages | `tiles-switch-s1`, `-stage1`, `-stage2`, `-testsplit` | 3 hunks fail: `🪶️sqlite/📸️snapshot` (`🦀️.rs`, `🟦️.ts`) in stage1 | #3: 14 raster files | stage author re-cuts on the wave |
| 9d | Tile parts A, C, B | `tiles-switch-part-a`, `-part-c`, `-part-c-manifest`, `-part-b` | **fail**: A 34 hunks in 21 files, C 4 in 3, B 5 in 5 | #3: 64 files | part A, B, C authors re-cut |
| 9e | Materializer, wiring | `tiles-switch-materialize-wave`, `-wave-wiring`, `-references` | wiring **fails** 32 hunks in 20 files | #3: 28 files | tile wiring author: the notes assume tiles **before** the wave; in this order the wiring must be re-made on the wave |

Not in this order: `unshareable-edits.patch` (superseded by #7b), `tiles-switch-accessor*`, `step-d-asset-accessor.patch` (superseded), owned-peak, replica rows, tests-memory (not product).

## `second-wave-mount-live.patch`

Three-way merge: base = `/private/tmp/r2` checked against the old patch, ours = `/private/tmp/r5` (unchanged), theirs = live.
The old concatenated patch applied to a copy of live rejects 27 hunks in 15 files.

| File (live change by) | Live has | Merged as |
| --- | --- | --- |
| `✍️gesture` (colour, geometry) | press ids, live/retouch previews, path compaction | live plus `pressures` parallel to `points`; retouch records none |
| `🖥️raster-host` (geometry) | release through `release_paint_gesture` | pressure on release and on splicing the pending tick |
| `🔲️pixels/✍️editing` (geometry) | `stroke_segment_coverage` public, 6 arguments | signature kept; pen variant `pen_segment_coverage` for the three internal callers |
| wgpu `🖌️paint2d` (colour, geometry) | lost strokes, path pages, press argument | both; `ps` kept, `gesture` replaced by live's press |
| `✍️editing/🟦️.tsx` (colour, geometry) | `stream`, press ids | live plus `pressureArgs` in the three sends |
| `Paint2dHost/🟦️.tsx` (colour) | overlay `suspended` for content tools | also suspended for `zoomCanvas` |
| scene projection + test (colour) | superset of the memo budget | live |
| `📤️export-formats`, `📤️export`, `🧵️work` (not a raster session as far as claims and notes show) | SVG, PDF, JSON exports | both: size options on the 7 pixel exports, live's 3 document exports unscaled |
| wire-and-action-bridge law | `press: None`; 3 more download proofs, count not updated | both; proofs 99 -> **102** (unverified) |
| io `Cargo.toml`, commands-2 companion, fault-notices fixture, surface paint unit test | supersets | live |
| `Cargo.lock`, framework `Cargo.lock` | other dependencies | union (no duplicate or missing package by script; not run through cargo) |

Dropped from the wave: the `🪢️stroke-fit` fixture, its TS test and `retouch_paths_fit_one_action` (live removed `fit_points`; retouch paths travel whole).

Kept in live: colour's "undo takes back selection". r5 dropped it only to compile without it (content's "way 1"), so the patch does not remove it.

Gaps carried over from r5, not fixed: several `PaintStroke` command literals without `ps` in `🧪️stroke-stream-transactions` and `🏔️mounted-boot-laws` (compile error expected).

## Colour, confirmed 2026-12-23

- Images by content and stroke ids are complete in live (guest, React, wgpu); nothing of it is compiled and the React files are not type-checked.
- The undo change (config follows undo) stays. It needs its construction files in live: `🧵️instance/🧱️construction/…/📦️stores`, `🌱️initialization/{🧾️services,🎟️registration/📤️take}`.
- Colour adapts `keyboard-lines.patch` on top of `second-wave-mount-live.patch`.

## State 22:40

- `refusal.patch` and `false-diverged.patch` are re-cut; keyboard React through `false-diverged` (without `keyboard-lines.patch`) dry-runs clean on live.
- `second-wave-mount-live.patch` fails 3 hunks again: `📤️export/🦀️.rs` and `📤️export/🧵️work/🦀️.rs` were rewritten at 22:36 by the export ticket (`locale`, `transparent`). Re-merge these two files right before landing, when that work has settled.
- `framework-document-references.patch` (not ours to re-cut here) no longer applies cleanly.

- Colour 22:45: all three keyboard patches are ready on the merged second wave (`keyboard-react-selection` now requires the wave; order react, wgpu, lines). Re-check the whole stack once the export files have settled.
