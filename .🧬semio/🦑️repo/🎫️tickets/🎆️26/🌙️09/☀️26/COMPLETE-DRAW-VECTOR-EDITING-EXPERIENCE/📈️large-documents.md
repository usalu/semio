# 📈️ Large documents in the draw editor

Goal: open, show, edit and export 10,000 objects fluently and 50,000 usably. Today a drawing above 1,024 layers is not shown.

Read on 2026-12-24 (three inventories by reading; nothing compiled, run or measured). Details and the earlier work: `🏔️large-drawings.md`. `S` = the drawing's `✳️any` subset, `F` = `🧰️framework`.

## What the plan has to know first

1. **Documents can be made that cannot be shown or edited.** SVG bulk paste, repeated paste, import and duplicate can pass 1,024 layers (not shown, not exported) and 4,096 (every edit refused). This is fixed first (stage 0).
2. **Five bounds outside drawing limit the goal and are not in stages (a)–(e):**
   - 8,192 operation identities per document for its whole history (`F/🔨️modules/📡️replication/🔗️causal/🦀️.rs:139`). 10,000 layer-by-layer edits exceed it.
   - 512 MiB guest memory, refusal at 85 % (`F/🔨️modules/⏱️trace/🧮️memory/🦀️.rs:19`). One copy of 50,000 path layers is estimated at 125–325 MB.
   - SQLite export allows 1,000,000 rows and draw writes one row per number: it fails near 5,500 path layers.
   - 4,096 work items per edit (`S/✏️editor/💾️store-preparation/🦀️.rs:44`) and one mutation per layer.
   - History memory has no byte budget.
3. **50,000 needs compact rows.** Without them it does not fit, whatever the display does (stage g).

## Rules of the new design

- **Bounds stay and follow from budgets.** Two budgets replace the small constants: bytes (guest memory left for document, scene, history; paged tables charge every page they take) and time (each turn does at most its grant). The only fixed number left is the index domain (65,536 in stage a).
- **A document beyond the budget is refused in words** (English and German, with the count and the limit). Nothing is ever cut silently. An existing document that is already larger stays openable and can be made smaller.
- **Work in slices with progress and cancel**: resumable jobs, `RetainedWorkLedger` grants, paged storage with retirement. No `[_; 1024]` arrays, no drop or clone of a whole document in one turn.
- **Unchanged parts are reused by revision**: rows are shared (batch 3), records and keys are grouped by bounded runs of the layer tree, not by root layer. Today one large group gets no reuse at all.
- **Only the visible area is painted**; picking goes through a spatial index; lists materialise only their window.

## Where the bounds and costs are

| Area | Today | Why it is bounded | Grows | Change | Stage |
| --- | --- | --- | --- | --- | --- |
| Paste, import, duplicate | no layer cap on SVG bulk paste; imports check 4,096 before, not after | nothing | per action | refuse above the shown limit | 0 |
| Schema limits | persisted model: none large. Scene, paint, query, command schemas repeat 256 / 1,024 / 65,536 / 262,144 | mirror the code | – | move with the code | a, c |
| Admission, mount | `🎬️scene/🧵️mounted/🦀️.rs:56,270` 1,024 nodes, 65,536 segments, 262,144 points | prepared picture memory; segments bind first (about 3,300 paths) | per open | admit by byte budget | a |
| Scene prepare, Booleans, raster, text, trace, placement, keys | `[_; 1024]` tables; duplicate-id and reuse lookups are linear or quadratic; key walk hashes every root per edit, one root per step | fixed arrays instead of owned pages | per edit | paged tables, one id index, sliced key walk | a, b |
| First and full picture build | built and serialised inside render; receiver without content gets the whole document inline | render has no job | per edit | the geometry job publishes record chunks as they finish; manifest only | a |
| Painting | every record, every frame; new `Path2D` per record (React), flatten and tessellate per frame (wgpu) | no bounds per chunk | per frame | chunk bounds, culling, per-record and per-chunk caches, `🧩️tiles` for dense views | b |
| Per pointer move | excess walk, framing over all nodes, selection bounds scanned twice, overlay folds over all records | no id index, no memo | O(document) | memo by (build, selection), overlay by id | b |
| Picking | reverse scan of every node; 256 hits, 256 lasso points; 1,024 geometry entries | fixed lists; no index | per hover | grid over prepared bounds, built in slices | c |
| Selection | 256 layers; keyboard nudge walks the drawing and fails above 4,096 nodes even for one layer | fixed lists | per selection | all / ranges / bitset over the revision order; targets by index | c |
| Interaction topology | ids for every layer and every anchor | built whole | per revision | anchors of selected paths only | c |
| Layer list, properties | all rows built each render, groups open; search lowercases every name; lock check O(fields × selected × layers) | no window | per render, keystroke | `window_indexed_section` (48 rows, at most 128); match index by (revision, query) | d |
| Undo receipts, history | prefix ring of 8–16 snapshots, tail undo, inverses kept per edit, no byte limit; redo clone in one turn | receipts need the folded states | per edit | shared rows, byte budget for the ring, sliced redo | f |
| Snapshot and apply | 3 copies per mutation | no sharing | per edit | batch 3 and 3b (prepared); then `ColdPreparationBounds` that quote changed rows | 1 |
| Images | pixel list copied by value | by-value field | per edit | byte reference (`picture-asset`, prepared) | 1 |
| Replication, hub | 252 KiB per operation, 8,192 per batch, 64 MiB per edit; relay ring 256 frames of any size; messages above 48 KiB on the wgpu web socket unsure | one message, bounded decode | per edit, sync | list operations; byte budget for the ring; verify the socket | f |
| Save and load | archive 80 MiB; SQLite 1,000,000 rows | retained decode budgets | per open, save | numbers inline, path segments packed; row limit from the file budget | f |
| Export | 1,024 nodes and selection, `[_; 1024]` writers, 24 MiB output, one full raster frame (up to about 256 MiB) | fixed arrays, whole buffers | per export | paged tables, banded raster, streaming writers | e |
| Wasm memory | 512 MiB | host policy | whole instance | compact rows; raise only after that (32-bit ends at 4 GiB) | g |

## Stages

Each stage helps on its own and has one language-agnostic fixture at 1,025, 10,000 and 50,000 layers, from the existing generator `🕹️interaction/🧫️fixtures/🐘️large-document` (add the 1,025 row, groups and Booleans). Normal tests assert **counts**; times are asserted in release benches and Bun twins.

| Stage | Content | Helps alone because | Counted | Time target (unmeasured) | Third party |
| --- | --- | --- | --- | --- | --- |
| 0 refuse | one rule in `DrawingDiff::apply`: layer count after ≤ max(shown limit, count before), and roots + assets ≤ max(4,096, before); early refusal in the clipboard job and the import admissions | nobody can create an unusable document any more | codes at 1,024, 1,025, 10,000 | – | – |
| 1 prerequisites | batches 3, 3b, `picture-asset`; changed-row work items; store bounds | edits cost the change, not the document | copies and rows per edit | one-layer edit ≤ 16 ms at 10,000 | `structuredClone` size as reference |
| a cap 65,536 | paged tables, `🧱️paged-nodes` and `📋️prepare/🗂️id-index` wired, sliced prepare, mount, keys, publication; admission by bytes | 10,000 layers appear, with progress | every turn ≤ grant; progress monotone; nothing missing; refusal beyond budget | turn ≤ 4 ms; first content ≤ 300 ms; complete ≤ 3 s at 10,000 | three.js bounds (existing twin) |
| b cull and reuse | chunk bounds, leaf-run grouping, caches in both hosts, memos | panning and editing become fluent | records painted ≤ records in view + margin; rebuilt chunks per edit ≤ changed runs | frame ≤ 16 ms | brute-force three `Box2` |
| c picking | grid over bounds, large selections, lean topology | hover and marquee stay fast | visited ≤ candidates; pick work flat from 10,000 to 50,000 | pick ≤ 8 ms | `d3-quadtree`, `polygon-clipping` |
| d layer list | indexed window, match index job | the panel works at any size | rows materialised ≤ window | panel ≤ 16 ms | brute-force filter |
| e export | paged writers, banded raster | large drawings leave the editor | steps per export; live bytes ≤ band + window | progress at least every 100 ms | `pngjs`, `pdfjs-dist` |
| f history and data | identity compaction at checkpoints, history byte budget, SQLite packing, hub ring budget | long sessions and saving work | identities and bytes after 10,000 edits; rows per layer | save ≤ 2 s at 10,000 | `bun:sqlite` |
| g memory | compact rows (inline short strings, no 4 KiB page per small list), release archive pages while decoding | 50,000 fits | bytes per layer | – | – |

Stage a does not help without stage 1: a 10,000-layer drawing would show and then allocate 75–200 MB on every edit.

## Order, owners and what is not known

- Order: 0, 1, a, b, c, d, e; f beside b–e; g before 50,000 is claimed. Stage 0 applies to today's tree and can go in at once.
- Stage a changes the scene pipeline that several owners have prepared lists on (`outlines`, `tools`, `regions`, `orientation`, export lists): it applies after batch 14.
- Stages 0 and d are draw only. a, b, c, e touch draw and its two hosts. f and g touch the framework (causal store, sqlite model, hub) and need their owners.
- Not measured: bytes per layer, per record and per chunk, turn and frame times. The 50,000 figures are projections.
- Not verified: whether reopening from a checkpoint resets the 8,192 identities; the hydration grant (≤ 256 KiB) against a 10,000-layer open (test first); the wgpu web socket limit; whether pan and zoom rebuild the interaction topology.

## Decisions and findings, 2026-12-24

- **Stage 0 refuses only new changes** (command, paste, import, duplicate, undo of a delete that would exceed). Apply judges nothing: replay, remote edits and load accept everything once accepted anywhere. A larger drawing opens, says what is not shown, can shrink. Not met: it exports as JSON only (the other writers use the 1,024 tables), and above 4,096 root layers plus assets it cannot shrink until `changed-row-work`.
- **Content lane against the 128-node budget** (read from code): React's draw editor publishes through the lane and is not bound by it. Both wgpu targets and the viewer still publish inline under it, as do the overlay lane everywhere and images on wgpu. Before stage a raises the cap: wgpu (native and web) must advertise and receive `Canvas2d` content, the viewer moves to the manifest or keeps its own cap, and one wrapped root group must be split (today one chunk of 5–20 MB at 10,000, resent per edit). The first gate on React is the fixed capacities; segments (65,536) bind first.
- **Cold apply:** `♻️resumable-cold-apply.md`, blocker `g1-m10-860`, no store owner yet. The framework already has a retained apply family that draw implements only in part; the store owner chooses.
- **View:** `layer-view` gives stages b–e one way to read layers (`DrawingLayerView`, cursor, revision).

