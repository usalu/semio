# 🏔️ Large drawings in the draw editor

## Failures and gaps first

- **The caps are not raised. Drawings above 1 024 layers still do not display.** The canvas says why, in EN or DE.
- **Nothing has been compiled or run.** Fleet calls are refused with `no-cut`; local runs are on hold.
- The new building blocks (`🧱️paged-nodes`, `🧩️tiles`) are **not wired**: mounted under `#[cfg(test)]` only.
- `IdOrder` (which replaced the two quadratic searches) is a sorted array: fine at 1 024, **wrong for 50 000**. Its replacement `📋️prepare/🗂️id-index` is written but **not wired**: it owns heap pages, so the preparation and paint jobs must fund and retire them, which changes their allocation accounting. That cannot be kept identical and checked without a compiler. Its hash is seeded per index (`new(seed)`); the job that wires it must pass a value a document author cannot know.
- `TileSchedule` limits: arranging the tiles is one step (a sort over all tiles, outside the item budget); its bins are not exact-accounted; the caller must pick a tile size of at least an eighth of the viewport, or wide nodes make the viewport loop long.
- No direct test of paint-geometry reuse at 1 024 nodes. The TS twin `📋️prepare/🎟️owned/🟦️.ts` (about line 162, `duplicate` and `lookup`) still scans linearly; it is a step machine with its own work accounting and was left as is.
- **The surface-document limit stands.** Layer chunks are still inline UI leaves under the 128-node budget (about 1.5 MB). The way past it is agreed with a328a05eb84d13993 and **not built**: one surface; a manifest lane `{key, digest, bytes, records}` in paint order; chunk bodies as content-addressed window resources (reusing the SDK `SceneContent` references), cached and parsed by digest, cut by `canvas2d_layer_chunks` at 32 KiB. That agent owns the contract, the chunker and their fixtures; none were written here.
- Requirements 2 (budgets, culling, progressive), 4 (edit cost per layer), 10 000-layer tests and the pipeline benchmark are **open**.
- Correction: an earlier version of this report said 26 test files had `fixture_text!` paths that do not resolve. That was wrong: my check took the nearest package folder, but the path resolves from the `CARGO_MANIFEST_DIR` of the calling crate. The coordinator checked it that way (367 of 378 right, ten fixed). Change none of those 26 files.
- The message canvas is not tried in a host. The viewer's test-only path `render_with_camera` has no message.

## Indexed layer delta (2026-12-23, nothing compiled or run)

### Open first
- **Across separate mutations of one edit there is no shared index.** `diff`, `inverse` and `apply` of each mutation get only the document, so 10 000 single-layer mutations still cost about 10 000 × the drawing in lookups (one working copy, but quadratic search). A cache keyed by the working copy's address could not be checked safely. The list operations (one mutation, one delta) are the answer; the benchmark measures both.
- The per-leaf `diff` builders of the single-layer mutations still search by id; they are not changed.
- `shared-rows` retypes what is in the tree when it runs; plans that add `PagedList<DrawingLayerNode>` (`🎨️plan-swatch-schema.md`, `🪡️path-operations.md`) need it to run after them.

### `apply-index.py` (after `apply-depth.py`, before `apply-shared.py`)
- **No threshold is needed.** `locate_layers` indexes only the ids the delta names, in one walk that stops when all are found; a single move costs what one search costs, whatever the size.
- **Nothing to keep up to date.** All checks read the untouched tree (base addresses, parents, slots, patches on a childless copy of each row, identities, depth), then the edit cannot fail: field patches in place, one rebuild of each list that loses rows, one of each that gains, replacements last. The journal of the earlier preparation is gone.
- Duplicate checks use sets; `absorb` (composing the deltas of one edit) had three more searches per row, now maps; `inverse` locates all its rows in one walk.
- Only groups on the way to a named layer are opened, so with shared rows siblings stay shared.
- One rare change: a patch below a group that the same delta replaces whole is refused.
- Names: `locate_layers`, `LayerPlace`, `apply_layers_delta`.
- Checked with `check-all-plans.py` (which now lists all the draw scripts in order): no script stops, no find text is off, brackets and names are clean.

### Benchmark `…/🔺️diff/🧪️tests/🏋️bulk-bench` (`apply-bench.py apply`)
Delete, move, recolour 10 000 layers as one operation and as 10 000 mutations (times 200 of them and extrapolates; `DRAW_BENCH_FULL=1` runs all), reorder and regroup 1 000.
`repo cargo --store=shared --configuration=release -- test -p semio-s-artifact-draw-drawing-diff bulk_bench -- --ignored --nocapture`

## Nesting, accounting, limits and budgets (2026-12-23, nothing compiled or run)

### Open first
- **The limits are not raised, and the structural edits for 10 000 layers are not written as a script.** What stands between is the table "Exact edits for steps 1 to 3" below (paged tables in preparation, Booleans, raster, paint and pick authority, then `IdIndex`): several hundred lines in files others are editing, not writable blind with any honesty. They need a compiler and the step 4 rows.
- **No budget is shown to be met.** Nothing has been measured.
- **The depth limit does not protect a decoder's own recursion.** A snapshot decode builds the tree before anything can measure it. JSON parsing stops at 128 levels; a nesting cap in the pack and DSL record decoders was not found and belongs there.

### Depth
| what | takes today |
|---|---|
| scene preparation (`📋️prepare`), clipboard, PDF and EPS writers, keys, region job | 32 |
| host arena walkers and digest, identity clone | 64 |
| JSON codec | 128 JSON levels, about 60 groups |
| `drop`, apply's recursive walks | a few frames a level; thousands are safe natively, a wasm stack less |

`MAXIMUM_LAYER_DEPTH = 32` (a root layer is one), what the renderers draw. `apply-depth.py`: an insert, move or replacement may not leave the tree deeper than `max(32, depth before)`, so **no drawing that exists is refused** and none is made undisplayable. It covers grouping, paste, drag into a group, masks, Booleans, imports and remote edits, all of which arrive as diffs; a whole-snapshot load is not refused. Notice `drawing.layer.too-deep`, EN and DE. One refusal fixture row.

### Accounting (`apply-accounting.py`, after `apply-shared.py`)
`Ledger` in the shared crate: a row is entered once when first seen (after apply) and subtracted once after its last holder dropped it, found by a weak witness in bounded `settle` calls. The history ring evicts its oldest snapshots while the ledger exceeds `HISTORY_ROW_BYTES` (256 MiB). Jobs share rows, so their limits stay what they allocate themselves. The observing walk is linear in root layers per edit and skips known subtrees. By hand with the compiler: re-export and register `register_history_pressure`. A witness keeps a released row's bare allocation until it is settled.

### What grows linearly (by reading; flagged ones to remove)
| operation | cost | when | remove by |
|---|---|---|---|
| canvas paint, both hosts | all shown records | **per frame** | tiles; only changed tiles repaint |
| React layer payload parse and wgpu manifest decode | changed groups; React re-parses by group | per edit | manifest lane (exists), keep groups small |
| `project`: `plan.nodes` scans for previews and `starts_with` | nodes × previews | **per pointer move** during a preview | per-build id → range index (`IdIndex`) |
| `project` node drag: `find_drawing_layer` per dragged node | nodes × dragged | **per pointer move** | same index |
| `drawing_placed_layers` | nodes × addressed ids | **per pointer press and tool step** | a set of the addressed ids; then linear |
| `find_drawing_layer` / `find_drawing_layer_location` in the gesture session | nodes per call, several calls | **per pointer move** in some tools | id index held with the gesture base |
| snapping `assemble` | all candidates | per gesture start and view change | keep; query is sorted search |
| snapping candidate index | chunked | per scene revision | keep |
| layer panel `layers_rows` | root layers | **per panel render** | windowed rows from `len` and `get` |
| layer panel search `matching_layers` | nodes, × operands for Booleans | per keystroke and render with a query | cache by (revision, query) |
| selection bounds, align, distribute | selected (≤ 256), lookups × nodes | per edit | id index |
| apply | changed rows after step 4; today whole document | per edit | steps 1 and 4 |
| duplicate-id check and depth walks in apply | all nodes | per edit | incremental with the id index |
| undo of the last edit | none | per edit | keep |

### What may be mounted before step 4
Safe, no extra cost per edit: `apply.py`, `apply-one-copy.py`, `apply-depth.py`, the benchmarks, `IdIndex` and the per-pointer-move rows above, tiles for painting. **For the read-only viewer only**, raised display limits: it edits nothing, so it copies nothing. **Not before step 4:** editor display limits and the 4 096 editing cap (tens of MB per edit at 10 000).

### Budgets and benchmarks
16 ms per frame while panning and dragging one layer of 10 000; 100 ms until an edit appears; first picture under 1 s.

| file | measures | command |
|---|---|---|
| `…/🔺️diff/🧪️tests/🏋️copy-bench` (`apply.py bench`) | publication of a move and a colour | `repo cargo --store=shared --configuration=release -- test -p semio-s-artifact-draw-drawing-diff copy_bench -- --ignored --nocapture` |
| `…/🔺️diff/🧪️tests/🏋️budget-bench` (`apply-bench.py apply`) | one move; placing a selection | same with `budget_bench` |
| `…/📌️panels/🗂️layers/🧪️tests/🏋️bench` (`apply-bench.py apply`) | panel rows and search | `repo cargo --store=shared --configuration=release -- test -p semio-s-artifact-draw-drawing-editor panel_bench -- --ignored --nocapture` |
| `📐️Canvas2dHost/🧪️tests/🏋️paint-bench/🟦️.ts` | React script time per frame | `DRAW_BENCH=1 repo test_file` on the file (check that the variable reaches the runner) |

Missing: wgpu frame time and time to first picture need a host run; no file for them.

## Step 4 prepared: `Shared<T>` (2026-12-23, nothing compiled or run)

### Open first
- **`apply-shared.py` alone will not compile.** It does the mechanical part (15 files retyped to `SharedList<DrawingLayerNode>`, the four tree walkers, the delta journal, decoded retirement, framework DSL and canonical JSON impls, manifests). `check` lists the remaining sites a compiler must settle (99 lines now, some of them false alarms): mostly `DrawingPathBody` construction (`segments` needs `.into()`), `PagedList::new/default` used for layer lists, and `iter_mut`, which `SharedList` deliberately does not offer.
- **The framework crate is unverified**, above all the `NativeReceive` receiver (modelled on `NativeBoxReceiver`, the allocation through `admit_shared_allocation_from`).
- **Not known until compiled:** whether the `DslRecord` (`statements`), `ArtifactSchema` and record-receiving derives accept `SharedList` where they saw `PagedList`; `DslOwnedReceivingField` is not implemented.

### Files
- `🧰️framework/🔨️modules/🌱️value/🤝️shared/🦀️.rs` and `🧪️tests/🦀️.rs` (unmounted); manifest `🧩️prepared-copies/shared-crate.toml`, placed by the script.
- `🧩️prepared-copies/apply-shared.py check | apply`, after `apply.py apply`.
- One difference from the proposal: rows are wrapped in **`SharedList`**, which reads like a list of plain nodes. A bare `PagedList<Shared<Node>>` would have needed a hand edit at each of about 500 read sites; this way readers are unchanged. `Shared::make_mut` is the only copy-on-write path (`SharedList::get_mut` calls it), there is no `DerefMut`, no interior mutability and no access to the `Arc`.
- A deep edit copies the rows on the way down only: the walkers find by reading first and then call `get_mut` once per level. Test `a_clone_shares_every_row_and_an_edit_copies_only_the_way_down`.
- Equality compares the handle, then the content, so `🛂️sources` comparison and scene diffing skip unchanged rows. A handle equal to itself is equal even if it holds a NaN.
- Persisted bytes: `ToValue`, serde and canonical JSON delegate to the paged list of rows. The recorded-bytes test has to prove it.

### Dropping
- The last drop of a drawing runs in one go: one walk over the handles, then every node's own allocations. For 50 000 path layers that is about 500 000 frees, an estimated 10 to 40 ms natively and more in wasm; not measured (the benchmark should time the drop too). Dropping a snapshot that shares its rows costs only the handles.
- Stack: drop recurses once per group level (a few frames each), as `PagedList` does today. Preparation and clipboard limit depth to 32; a decoded file has no such limit, so thousands of nested groups could overflow a wasm stack. This is unchanged by `Shared`.
- Bounded retirement where it exists: `retire_decoded_drawing_snapshot` takes rows one by one and dismantles only those it holds last; `RetireOwned` for `Shared` drains through `ArcLeaseRetirement`.

### Accounting
- A row is charged where it is born. A clone is charged for its handles (16 bytes a row and the list pages).
- `retirement_cold_bytes` of a holder of a shared row quotes 0 for that row; the last holder quotes the whole row. A limit that sums quotes over several holders therefore never counts a row twice, **but it undercounts while two holders each see it as shared.** So a history or job limit must not add up release quotes: it should count bytes at birth (what each edit created) and subtract at the final release.
- Today the undo cache and jobs have no byte limit of their own; publication's limit is the copy grant, which is why the bounds (open point) become honest only with these rows: the quote is the rows an edit creates.

## Open points and the second preparation (2026-12-23, nothing compiled or run)

### Open, must not be forgotten
- **Store-preparation bounds are not installed.** It matters from **a few hundred path layers** (20 segments each, 3 to 6 KB per layer): honest bounds would ask more than the 1 MiB publication copy grant and every edit would hang; without them the copy is not accounted at all. Install them with step 4, when the quote is the changed rows.

### One working copy per edit: written
`🧩️prepared-copies/apply-one-copy.py check | apply` (run after `apply.py apply`, which makes draw's apply atomic).
- Items after the first build their base from the live snapshot (unused) and take over `stage.post`, so no read lease holds a second handle. A new `adopt_staged` on the preparation, `adopts_staged` on factory and batch authority, `next_adopts_staged` on the batch source; all default to "no", so only the cold family without bounds and draw change.
- Skipped for mutations that may emit foreign steps (`original_proposal_forward` reads the prior state) and for member wire batches, which keep one copy per mutation.
- A later refusal: draw's apply leaves the post unchanged, the preparation retires it through the ordinary close ladder, the batch closes, the live document and the whole staged edit are as before. Nothing moves after the first write, so the findings of `🔎️review-store-settling.md` are not touched.
- **For others on this code:** while an item prepares, `stage.post` is `None` and the preparation owns it. A take-back must close the preparation (it does already).
- **Missing test** (needs a compiler): a batch of 5 on one document whose third mutation is refused: live document equal before and after, every snapshot lease and retirement slot back to its start value; and the same batch admitted equals five single applications.

### Step 4: `PersistentList` does not fit, a decision is needed
The earlier statement "no new structure is needed" is **wrong**.
- A `PersistentList` or `SealedShared` cannot be dropped like a value. The last holder must hand it back under a grant; a plain drop fails a `debug_assert` and leaks the payload (`♻️retirement/🔗️arc-custody/🔒️sealed/🦀️.rs:175`). A snapshot is dropped plainly everywhere in cold code (command working copies, `apply_diff_cold`, tests, importers).
- `FromValue for PersistentList` always refuses (`🔗️persistent/🔁️codec/🦀️.rs:24`), and it has no serde. Draw decodes snapshots through both.
- Cold construct and edit functions would not remove either limit without changing its custody rules.

**Proposed instead: `Shared<T>`**, a copy-on-write handle over `Arc<T>` in the value crate, used as `PagedList<Shared<DrawingLayerNode>>` and `Shared<PagedList<PathSegment>>`.
- Ordinary drop; `Deref`, and `DerefMut` through `Arc::make_mut`; serde and `ToValue`/`FromValue` delegate to `T`, so persisted bytes do not change.
- A clone costs one handle per row (under 1 MB at 50 000 layers) instead of the rows; a transform edit does not copy geometry; a group copies only its handle list.
- Precedent: `SharedUtf8` is an `Arc<String>` with the whole trait set, and `ArcLeaseRetirement<T>` already retires an `Arc<T>` generically.
- Cost in the framework: the trait set of a field in these derives: `RetireOwned` (short, through `ArcLeaseRetirement`), `ToValue`/`FromValue`/serde/canonical JSON/`DslField` (delegating), `RetainedClone` (an `ImmutableRootProjection`, about a dozen lines) and `NativeReceive`, a receiver that wraps the receiver of `T`, the one long piece. It should be written where it can be compiled; blind it is not trustworthy.
- In draw: the type of `layers`, `children`, `segments`; the walkers that find with `iter_mut` (`🌳️layer-tree`, `apply-delta`) must find by index first, or every row is copied; `match` on a row needs `&**row`. Same file list as below.
- The same type would also give images cheap copies (`Shared<PagedList<[u8;4]>>`) without changing bytes; step 3 still waits for the image reference as agreed.

## Prepared: steps 1 and 2, and what is settled (2026-12-23, nothing compiled or run)

### Open first
- **One working copy per edit needs one framework change that is designed below, not written.** The prepared edits give one copy per published mutation (3 today), so a drag over 100 layers goes from 300 to 100 copies, not to 1.
- **The store-preparation bounds are not installed**: real bounds would refuse ordinary edits (below).
- The edit script matches every anchor. No Rust was parsed: no formatter is installed here.

### Copy count, settled by reading
Three copies are separate and real for draw: (1) `apply_diff_cold` clones the base (`…/🔺️diff/🦀️.rs:120`), (2) `DrawingDiff::apply` clones that again (`apply-delta/🦀️.rs:737`), (3) `apply_layers_delta` clones the layer list of (2) (`:41`). The colour session saw the framework clone (1) only. Alive together: live, previous staged, and the three.
History: the prefix ring holds `Arc`s of folded states, at most 8 to 16, plus genesis and the tail-undo snapshot.

### `🧩️prepared-copies/apply.py`
`python3 -I apply.py check | bench | apply` from the ticket folder. `bench` mounts only the benchmark; `apply` writes everything.
- **Apply in place.** `DrawingDiff::apply` checks assets first, then edits `unpublished`. Base-address checks still run before anything changes; refusals that only appear while editing (parent absent, index, patch value or kind, duplicate identity) undo through a journal, so a refused diff leaves the document as it was. A patched layer is saved as one row (a group without its children).
- **Commands.** `apply_drawing_mutation` uses `apply_diff_cold_into`, so `move-layer` and `ungroup` copy once per command (1 + 3k before). A node-drag commit reads the rows from the diff and copies nothing.
- **Replay** (`fold_operation` for `Arc<P>`, framework, one item): edits in place when the state has no other holder, so a multi-mutation edit copies once between two retained snapshots. It relies on atomic apply, which `fold_operation_into` already requires.
- **Tests, new and unmounted until `apply`:** `S/🧬️schema/🔺️diff/🧪️tests/🛡️refusals/🦀️.rs` with `🧫️fixtures/🛡️refusals/🔣️.json` (33 rows, each comparing the document before and after).
- **One behaviour change:** when both assets and layers are invalid, the assets refusal is now reported.

### Benchmark
`S/🧬️schema/🔺️diff/🧪️tests/🏋️copy-bench/🦀️.rs` (1 000, 10 000, 50 000 layers of 20 segments; one 4096×4096 image; move and colour; milliseconds and requested bytes of inverse plus apply).
Before: `apply.py bench`, then `repo cargo --store=shared --configuration=release -- test -p semio-s-artifact-draw-drawing-diff copy_bench -- --ignored --nocapture`. After: `apply.py apply`, same command. It measures what one publication does per mutation, not the whole host turn. Steps 3 and 4 reuse it unchanged.

### Accounting: real bounds now would refuse ordinary edits
The mounted host advances publication under a fixed preparation grant of 1 MiB copy (`🔌️plugin/🏇️mounted-owner/🦀️.rs:57`, covering 688 784); only close and maintenance widen it. `ColdMutationApplyPreparation` asks for `snapshot_bytes(base)` as copy bytes in one indivisible `Decide` (`cold-apply/🦀️.rs:219–223`) and stays `Blocked` when that exceeds the grant. A path layer of 20 segments is 3 to 6 KB, so from **a few hundred path layers** every edit would hang. The replay quote would ask `release_bytes` of 4× the document against 1 MiB as well. Install bounds after step 4, when the quote is the changed path. By reading; the test to prove it is one publication of a 200-layer drawing with real `bounds`.

### One working copy per edit (framework, to agree with the bundle change)
Today each item of a batch calls `begin` with `base` = a read of the staged post (`🧳️bundle/🦀️.rs`, `batch_item_base`), so every item copies.
- Hand the staged post over instead: `stage.post.take()` into the item request as an owned `Arc<P>` without a read lease (a lease keeps a second holder). `ArtifactStoreBatchItemRequest` gets `staged: Option<Arc<P>>`.
- Cold `Decide` with a unique staged post: `diff`, `inverse` on it, then `apply_diff_cold_into` on it. No copy.
- Only when `!mutation.may_emit_foreign_steps()`: `original_proposal_forward` reads the state before the forward from `stage.post` after preparation.
- **For the take-back function:** while an item is preparing, `stage.post` is empty and the preparation owns it; closing the preparation must retire it. The live snapshot is never handed over, because item 1 copies it.
- Result: one copy per edit at any number of mutations.

### After step 4: what the history holds
One full document, plus per retained snapshot only the rows and tree pages changed since its neighbour. For 1 000 layers of 200 segments and edits of one layer each: about 13 MB once, plus at most `stride × 13 KB` per snapshot; with 256 edits that is about **17 MB instead of 100–220 MB**. An edit that moves every layer still copies every row **including its segments** unless segments are shared too, so step 4 should also hold segments in shared fixed pages (not one handle per segment). Calculated, not measured.

### Step 3, fitted to image references
Do not build pixel pages inside `DrawingImageAsset` separately from the planned byte-file and image references: the reference is the shared value. An asset then holds `{width, height, content reference}`, a clone copies the reference, and the persisted form is produced by the codec exactly as today (recorded-bytes test). ade985947885aad60 owns the reference type; until it lands, step 3 waits.

### Step 4: files to hold (tell owners of prepared edits)
Framework first, separate small edit: cold `from_iter`, replace, insert, remove on `PersistentList`, and `ptr_eq` for rows.
`S` = `🏅️standards/🔖️1/🪆️subsets`, under `🗿️artifacts/🖍️drawing`.
- Heavy: `S/✳️any/🧬️schema/🌳️layer-tree`, `…/🔺️diff/🩹️apply-delta`, `…/🔺️diff`, `…/🧬️schema` (type definitions), `…/📸️snapshot`, `…/📸️snapshot/🔎️lookup/🫴️original`, `…/🎬️scene/🧵️mounted/📐artboard-work`, `🔨️modules/🏠️host/🧰️owned/🏟️arena/{🧭️layer-locator, 🧬️snapshot-clone}`, `…/🧰️owned/🔏️digest/🪞️duplicate-rewrite`.
- Construction sites: `S/✳️any/🚪️io/📥️import/…/{🎨️svg, 📖️pdf, 📖️pdf/📥️insert}`, `…/🚪️io/🪶️sqlite/📸️snapshot`, `…/✏️editor/📋️clipboard/{🛫️encode, 🛬️decode, 🧵️job, 🧵️job/🎨️svg}`, `…/✏️editor/🎮️commands/🎛️edit-selection/🧵️region-job`, `…/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/{🌳️outline, ☑️options/🌟️shapes}`, `…/🧬️schema/{🎨️fill/🖍️swatches, 💡️inferences/🧭topology}`, `S/🔀️transform/…/📍️drag-path-points/🦠️mutation`, `✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/{🦀️.rs, 🔤️text-edit, 🧵️trace-pointer-job}`.

## Document copies: what an edit costs (read 2026-12-23, nothing measured)

**Confirmed in substance, with one correction.** A snapshot shares no pages and `clone` copies every item. Starting a job does **not** copy: `snapshot_read` hands out the store's `Arc` in O(1). The second copy appears when an edit publishes a new document while a job, the undo cache or a gesture still holds the old one.

`S` as below, `STORE` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`.

| Path | Where | Copies of the layer tree |
|---|---|---|
| one mutation, publication | `STORE/📬️paged-one-item/❄️cold-apply/🦀️.rs:236` → `…/📡️replication/🎮️mutation/🔺️diff/🦀️.rs:120` → `S/🧬️schema/🔺️diff/🩹️apply-delta/🦀️.rs:737`, `:41` | **3** (`base.clone`, `snapshot.clone` again, `layers.clone` again), assets 2, in one uninterruptible `Decide` step |
| moving k layers (planning) | `S/✏️editor/🎮️commands/🚚️move-layer/🦀️.rs:41`, `:47` via `S/🚪️io/📝️text/🧬️mutations/🦀️.rs:120` | **1 + 3k**, then 3 per published mutation (assuming one preparation per mutation, from the one-item interface) |
| ungroup | `S/✏️editor/🎮️commands/🎛️edit-selection/🧩️ungroup/🦀️.rs:25`, `:28` | 1 + 3 per planned mutation |
| node drag commit | `✏️editor/…/🖱️canvas-pointer-down/🖌️drawing-session/🦀️.rs:456–457` | 3, to read one path |
| tool commit without a retained base | same file `:510` | 1 |
| undo of the last edit | `STORE/⚙️engine/🗄️stage/📥️lifted/🗄️durable-group/🦀️.rs:212`, `:258` | none; but the previous snapshot **stays alive** (`tail_undo_cache`) |
| history replay | `STORE/⚙️engine/🧱️store-components/…/📬️store-owners-batch-fold-and-history/🦀️.rs:416` | 1 + per operation the apply above |
| job start, export, gesture base and rebase | `Arc` | none |
| presence | holds no snapshot | none |

Held after an edit: genesis, current, previous (undo cache), plus one per job or gesture still on an older revision.

**Three findings beyond the question**
- **Images are the worst case.** `DrawingImageAsset.samples` (`S/🧬️schema/🦀️.rs:450`) is a `PagedList<[u8;4]>`, copied pixel by pixel, twice per mutation, whatever was edited. A 4096×4096 image is 64 MiB of pixels, about 128 MiB of copying per edit.
- **The copy is not accounted.** Drawing uses `ColdMutationApplyFactory::default()` (`S/✏️editor/💾️store-preparation/🦀️.rs:21`), so `bounds` is `None` and the quoted clone bytes are 0 (`cold-apply/🦀️.rs:182`).
- **A third cap.** Editing is refused above 4 096 root layers plus assets (`store-preparation/🦀️.rs:44`). It belongs in the cap inventory below.

**Size per copy (estimated from page sizes; type sizes not measured).** Every non-empty default list reserves a whole 4 KiB page, and each short string is about three allocations. A path layer is about 6.5 KB, a plain shape about 2.5 KB.

| Layers | One copy | One mutation today (3 copies allocated) |
|---|---|---|
| 1 000 | 2.5–6.5 MB | 8–20 MB |
| 10 000 | 25–65 MB | 75–200 MB |
| 50 000 | 125–325 MB | 375 MB – 1 GB; with held copies likely past what wasm32 can address |

Apply also searches linearly: `at_base` walks with `nth`, `leaving.contains` and the modified-duplicate check are quadratic in the number of changed layers.

### Plan, most gain for least change first

1. **One copy instead of three (draw only, small).** `DrawingDiff::apply`: run every fallible check first, then edit `unpublished` in place; drop `let mut next`. Give `apply_layers_delta` an in-place form that takes `&mut PagedList`. Before relying on less, check that both callers of `apply_diff_cold_into` (`cold-apply/🦀️.rs:571`, `replay/…folds/🦀️.rs:271`) discard the target on error. Cuts per-edit allocation and copy time of layers by about two thirds, assets by half.
2. **No copies in commands (draw only, small).** `move-layer` and `ungroup`: one working copy, then `apply_diff_cold_into` on it (1 + 3k → 1). `drawing_rebound_points`: copy the one path layer.
3. **Images out of the copy (draw schema, medium).** Samples become immutable shared 4 KiB pages (`PersistentList<Vec<u8>>`, as the tool-run stream already does), with a hand-written codec that keeps writing the array of `[r,g,b,a]`. Shared pages are admitted once, at birth.
4. **Shared layers (the `PersistentList` part is superseded, see the top section).** `DrawingSnapshot.layers` and every `children` become `value_persistent::list::persistent::PersistentList<DrawingLayerNode>`. It **already exists**: 16-way shared pages with one shared handle per row, `splice` replaces only the changed path, `RetainedClone` shares the root in O(1), and it has `ToValue`/`FromValue` (same array, so same persisted bytes), `NativeReceive`, DSL field bindings and canonical JSON. (`semio_framework_value_persistent::list::PagedList`, which draw uses today, is the plain mutable list despite the path.)
   - Framework, missing: cold `from_iter` and cold replace/insert/remove (today only the granted builder and splice). Verify `#[dsl(statements, block)]` and the derived traits on such a field.
   - Draw: about 60 mutating sites in some 16 files (`🌳️layer-tree` 16, `apply-delta` 10, SVG import 5, locator 4, artboard work 4); `iter_mut` walks become path copies. 87 files name `layers`/`children`; most only read.
   - Accounting: unchanged rule. Each page and row is admitted when born and released by its last holder, so a shared page is charged once. Then give the cold factory `bounds` that measure the changed path, not the document.
   - Gain: a one-layer edit allocates the row plus about 4 pages at 50 000 layers instead of 375 MB or more; undo cache and jobs cost only what changed.

### How this fits `IdIndex` and the 1 024 limit

- Steps 1–3 need no new structure and can land before the caps move. **Raising the display caps without step 4 is not worth doing**: a 10 000-layer drawing would display and then allocate over 70 MB on every edit (25 MB after step 1).
- `IdIndex` replaces the linear and quadratic searches in apply: build it once per delta over the base (O(n)), then look up. In preparation and paint it goes in as described below.
- With step 4, an unchanged layer is the same row handle. Change detection (`🔑️keys`, `SceneRootMask`) can compare pointers instead of hashing content, and the scene plan can later hold the row instead of copying its segments. Needs a `ptr_eq` on rows.
- Order: 1, 2, then `IdIndex` wiring, then 4 (with 3), then the caps (including 4 096 in store preparation), then tiles.

## Where more than 1 024 root layers are refused

`S/🧬️schema/🎬️scene/🧵️mounted/🦀️.rs:272` (`prepare_source`: `document.layers.len() > SCENE_MAX_NODES` returns `false`, so no job is ever spawned). Behind it, the same limit again: `📋️prepare/🦀️.rs:256` (`document.root_count() > limits.max_nodes`) and `:263` (`layers >= max_nodes`, nested layers included).

`S` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Cap inventory

Line numbers are as read on 2026-12-22; the tree is shared and moving.

### Display pipeline (these block large drawings)

| Where (`S/…`) | Cap | Protects |
|---|---|---|
| `🧬️schema/🎬️scene/🧵️mounted/🦀️.rs:272` | 1 024 root layers, 1 024 assets | admission of a preparation job |
| `…/🧵️mounted/🦀️.rs:56` `paint_limits` | 1 024 nodes, 65 536 segments, 262 144 points, 65 536 contours | prepared picture memory |
| `…/🧵️mounted/🦀️.rs:47` | 64 instances | registry slots (not a drawing size) |
| `…/📋️prepare/🦀️.rs:50` | defaults: 1 024 nodes, depth 32, 65 536 segments, 32 768 references, 256 MiB source | preparation memory |
| `…/📋️prepare/🦀️.rs:124`, `:257` | `[_; 1024]` graph, visited, visiting | cycle check storage |
| `…/📋️prepare/🦀️.rs:256` | limits validated to `1..=1024` nodes | the arrays above |
| `…/📋️prepare/🦀️.rs:270`, `:272`, `:331` | 1 024 children per group, operands per Boolean, dash entries | per-node work |
| `…/📋️prepare/🦀️.rs:479–490` | `SceneRootMask([u64;16])`, roots below 1 024 | incremental rebuild of changed roots |
| `…/🔀️booleans/🦀️.rs:39`, `:46`, `:51`, `:54` | `[_; 1024]` results, ids, stacks, order; 1 024 nodes, assets, children | Boolean evaluation storage |
| `…/📷️raster/🦀️.rs:74–82` | `[_; 1024]` assets and closed groups; 1 024 nodes; 1 024 entries | raster compositor storage |
| `…/🔤️text/🦀️.rs:36`, `…/🔍️trace/🦀️.rs:45` | 1 024 nodes | expansion jobs |
| `…/🎨️paint/📋️prepare/🦀️.rs:33` | `REUSE_BITS` 1 024 (`[u64;16]`) | geometry reuse; above it nothing is reused |
| `…/🎨️paint/📋️prepare/🦀️.rs:101`, `:123` | `max_nodes <= 1024`, dash 1 024 | painted picture |
| `…/🎨️paint/🦀️.rs:81`, `:124` | dash 1 024, region stamp `entry < 1024` | stroke work, pick authority |
| `…/📍️placement/🦀️.rs:39` | 1 024 nodes (own `PaintedSceneLimits`) | placement job |
| `…/🔑️keys/🦀️.rs:63`, `:95` | `max_nodes`, `max_references` from the limits | change detection; refused means full rebuild |

Also quadratic, and must go before the limit does: `📋️prepare/🦀️.rs:263` searches all prepared nodes for a duplicate id on every node; `🎨️paint/📋️prepare/🦀️.rs:46–48` searches the previous nodes linearly for reuse.

### Picking, selection, editing

| Where | Cap | Protects |
|---|---|---|
| `…/🎨️paint/📋️prepare/🎯️query/🦀️.rs:64` (+ 256) | 1 024 geometry entries, 256 selected | point picking and selection bounds |
| `👁️view`, `📋️prepare/🧭️selection`, trace pointer job (`DRAWING_QUERY_HIT_CAPACITY` 256) | 256 selected layers | selection work; by a328a05eb84d13993's reading the canvas render fails above it (owned by that agent) |
| `S/🧬️schema/🧮️geometry/🎯️picking/🎨️paint/🦀️.rs:37` | 1 024 | paint picking |
| `T/🖱️canvas-pointer-down/🦀️.rs:248`, `✂️delete-selection/🦀️.rs:20` | 4 096 selected ids | keyboard move, delete |
| `T/…/🧵️trace-pointer-job/🦀️.rs:16` | 48 gesture points | freehand input |
| `✏️editor/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs:30`, `:31`, `:106`, `:389` | 64 targets, 65 536 segments, 1 024 operands, 4 096 layers + assets | region operations |

`T` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/✏️editor/🪆️1-any/🎮️commands`.

### Clipboard, import, export

| Where (`S/…`) | Cap | Owner |
|---|---|---|
| `✏️editor/📋️clipboard/🦀️.rs:11`, `:56`; `🛬️decode/🦀️.rs:85–113` | 1 024 nodes, depth 32, dependencies | free (ade985947885aad60 reads the constant, leaves it) |
| `🚪️io/📤️export/📦️owned/🦀️.rs:17`, `:130` | `SELECTION_LIMIT` 1 024, paint limits 1 024 nodes | ade985947885aad60 |
| `✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs:119` | 1 024 selected | ade985947885aad60 |
| `🚪️io/📤️export/🧵️serializers/…/📖️pdf/…/🧵️write/🦀️.rs:67`, `🧬️schema/🧮️geometry/📷️raster/🦀️.rs:98` | 1 024 | export, raster codec |
| `📥️import-svg/🦀️.rs:14`, `📥️import-image/🦀️.rs:16` | 1 024 | untrusted import |

### Schemas, panels, hosts

- Persisted model schema (`🧬️schema/🔣️.json`): **no** large `maxItems`. The only persisted-mutation one found is `🎛️field-patch` (64, a field list). Nothing to hand to the schema owner.
- Scene, paint, raster, selection, query and command schemas carry `maxItems` 256, 1 024, 65 536 and 262 144 mirroring the code; they change with the code.
- Layers panel: virtualised, no layer cap found.
- React and wgpu hosts, TypeScript twins: the TS scene modules mirror the Rust numbers. Wire limits are below.

### Host wire limits (`🧰️framework/…`, read, not measured)

The draw canvas goes through `scene_surface` (`🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🦀️.rs`): the layer JSON becomes one UI text leaf per record chunk, so React and wgpu share the UI-tree limits.

| Limit | Value | Where | Effect on a large picture |
|---|---|---|---|
| nodes per surface document | 128 | `🖱️ui/🧬️contract/📏️budget/🧬️schema` `documentNodes` | **binds first**: the leaves must fit beside the window chrome |
| text per value, values per list | 512 B, 32 | same, `textMaxBytes`, `fixedListItems` | one leaf holds 509 × 33 = 16 797 B |
| chunking | about 64 chunks, at least 1 KiB each | `…/🔲️canvas2d-scene/🧱️chunks/🦀️.rs:7,9` | above about 500 KiB the chunk size tracks length/32 |
| layer JSON, from the two rows above | **under about 1.6 MB** (≈ 100 leaves × 16 797 B), less in practice | inferred | both hosts; bytes per draw record were not measured |
| resident surface | 8 MiB, 4 097 items | `🖱️ui/🧬️contract/🎟️resident/🦀️.rs:11,19` | above the node bound |
| reconcile page | 32 KiB, 4 097 items | `🖱️ui/🧠️runtime/🧱️primitives/🚧️limits/🦀️.rs:19,91` | paging, not a picture bound |
| patch budget per turn | 2 MiB (8 MiB answer / 4) | `🎠️kernel/🖼️ui/🦀️.rs:171` | above the node bound |
| borrowed page segments (raster pictures) | under 103 nodes minus image page and inline layers | window `canvas2d_borrowed_page_segment_limit` | layers ride inline beside raster pages and share that budget |
| window resource | 4 MiB, page 128 KiB | `🖱️ui/🧬️contract/🚚️window-resource/🦀️.rs:3,4` | per resource |
| wgpu render plan | 4 MiB per JSON payload | `…/🧊️wgpu/🧮️render-plan-validator/🦀️.rs:31,45` | wgpu only, above the node bound |
| React | no Canvas2d byte or layer cap found | `📐️Canvas2dHost/🗂️layers-session/🟦️.ts:222` | parses the whole string on every change |

So even with the scene caps removed, a picture of some thousands of vector layers is expected to fail at the UI node budget. Tiles or a dedicated canvas lane (step 4) are required, not optional.

## What changed

- New `S/🧬️schema/🎬️scene/🧵️mounted/🚧️excess/`: `SCENE_MAX_NODES`, `SCENE_MAX_ASSETS`, `SCENE_MAX_SEGMENTS`, `scene_excess` (bounded walk), EN/DE message, message canvas. `prepare_source` reads the constants.
- Editor and viewer canvas render the message when a drawing exceeds a limit (also nested layers above 1 024 and authored path segments above 65 536, which failed in the job and stayed blank).
- Tests (written, not run): `🚧️excess/🧪️tests/🔬️unit/🦀️.rs` with `S/🧪️tests/🧫️fixtures/🎬️scene/🚧️excess/🔣️.json` (at the limit, one above, 10 000, nested, segments). Rust only.

## Written since the message canvas (not run)

- `📋️prepare/🗂️id-order`: duplicate, operand and cycle lookups and paint reuse search a sorted index instead of every node. Same results and messages.
- `🧱️paged-nodes`: `PagedNodes<T>` (pages of 256, `grow(granted)` / `release(granted)`, exact bytes) and `PagedBits`. Rust and TS. The accounting fixture counts pages and directory entries, so it holds for 8- and 16-byte entries.
- `📋️prepare/🗂️id-index`: `IdIndex`, a paged hash index (one page, 256 rehashed slots or one freed page per `advance(granted)`), checked against a plain map. Rust and TS.
- `🧩️tiles`: `TileSchedule` (resumable binning, visible tiles first then by distance, per-tile key and reuse, dropped tiles). Rust and TS.

TS test files to run (`S/🧬️schema/🎬️scene/…`): `🧱️paged-nodes/🧪️tests/🔬️unit/🟦️.ts`, `🧩️tiles/🧪️tests/🔬️unit/🟦️.ts`, `📋️prepare/🗂️id-index/🧪️tests/🔬️unit/🟦️.ts`.
Rust tests: the scene crate (`id_order`, `id_index`, `paged_nodes`, `tiles`), `🚧️excess`, and the editor's `🔬️snapping`.

## Exact edits for steps 1 to 3

Paths under `S/🧬️schema/🎬️scene/`. Line numbers as of 2026-12-22; a969bc9b6b52bc729 is editing `📋️prepare` and `📷️raster`, so re-read.

**First, two additions** (both are needed by the edits below):
- `🧱️paged-nodes/🦀️.rs`: implement the value crate's retirement trait for `PagedNodes`/`PagedBits` by calling `release(grant)` until it returns 0. Not `artifact_retire_leaf!`: they own heap. In `🦀️.rs` turn the `#[cfg(test)] #[allow(dead_code)] mod` lines into `pub mod`.
- `📋️prepare/🗂️id-index` in place of `IdOrder`: in the preparation cursor call `advance(grant)` until `Ready` before each node push, then `find` (duplicate, operand, cycle) and `insert`; in the paint job build it over the source plan the same way and call `find(id, …, fits)`; retire it with `release`. Delete `🗂️id-order`.

Growth rule for every table: when `push` fails, fund `next_growth_bytes()` through the job's `RetainedAllocationEffect` (as `vec_push` does), call `grow`, and yield if the grant is too small.

| File:line | Now | Becomes |
|---|---|---|
| `📋️prepare/🦀️.rs:53` | `max_nodes:1024, max_segments:65536, max_references:32768` | `1_000_000, 16_000_000, 1_000_000` |
| `:130`, `:263` | `graph:[(usize,usize);1024]`, `visited/visiting:[bool;1024]` | `PagedNodes<(usize,usize)>` (keep `graph_len`), two `PagedBits`, all empty in `new`, grown when a node is pushed |
| `:262` | ranges `..=1024`, `..=65536`, `..=32768`, `asset_count()>1024` | upper ends = the security bounds of the default; assets ≤ 65 536 |
| `:276`, `:278`, `:337` | children, operands, dash ≤ 1 024 | children and operands ≤ `limits.max_nodes`; dash stays 1 024 (per stroke) |
| `:368–375` | indexes `graph`, `visited` | `get`/`push`/`contains`/`insert`; pop = keep `graph_len` and overwrite with `get_mut` |
| `:496–502` | `SceneRootMask([u64;16])`, `nth` scans words | `SceneRootMask(Vec<u32>)`: the validated ascending list; `count` = len, `nth` = index (a bit set would make `nth` linear per root) |
| `🔀️booleans/🦀️.rs:39–40` | `values:[Option<T>;1024]` | `Vec<Option<T>>`, one funded push per indexed node (owned values, so not `PagedNodes`) |
| `:46`, `:51` | `ids`, `order`: `[usize;1024]`; `impact`, `quality`: `[f64;1024]`; `visited`, `visiting` | `PagedNodes<usize>`, `PagedNodes<f64>`, `PagedBits` |
| `:46` `stack:[Frame;1024]` | | `PagedNodes<Frame>` (derive `Copy, Default`); depth stays `max_depth` |
| `:50–51`, `:54` | `max_depth ..=1024`, `nodes/assets > 1024` | depth unchanged; counts against the scene bounds; `find` uses the id index instead of sorted `ids` |
| `📷️raster/🦀️.rs:76`, `:81` | `asset_admitted:[bool;1024]`, `closed:[(usize,usize);1024]` | `PagedBits`, `PagedNodes<(usize,usize)>` |
| `:79`, `:84` | nodes, assets, entries ≤ 1 024 | scene bounds |
| `🔤️text/🦀️.rs:72`, `🔍️trace/🦀️.rs:45` | `plan.nodes.len()>1024` | scene bound |
| `🎨️paint/📋️prepare/🦀️.rs:30–37` | `Bits=[u64;16]`, `REUSE_BITS`, `bit`, `claim` | `PagedBits` (`contains`, `insert`); delete all four |
| `:45–53` | `taken:&Bits`, `j<REUSE_BITS`, `.min(REUSE_BITS)` | `taken:&PagedBits`, no bound |
| `:101`, `:104` | `reused`, `taken` | `PagedBits`, plus `reused_count:usize` (replaces the `count_ones` at `:194` and `==[0;16]` at `:197`) and a third bit set for the local `taken` of `adopt_reused` (`:199`) |
| `:202`, `:208` | reset by `[0;16]` | release the bit sets in the job's retirement steps |
| `:105` and `🎨️paint/🦀️.rs:81,124` | `max_nodes<=1024`, `entry<1024` | scene bound; `max_segments` in paint stays per path |
| `📍️placement/🦀️.rs:39` | own literal limits | `paint_limits()` |
| `🔑️keys/🦀️.rs:63` | from limits | unchanged; follows the limits |
| `🧵️mounted/🦀️.rs:56` | `1024, 65536, 262144, 65536` | `1_000_000, 16_000_000, 64_000_000, 16_000_000` |
| `🧵️mounted/🚧️excess/🦀️.rs:10–14` | `1024, 1024, 65_536` | `1_000_000, 65_536, 16_000_000`; `scene_excess` walks a bounded 1 000 000 nodes, so call it from a job, not from `render`; update the fixture rows |
| `🎨️paint/📋️prepare/🎯️query/🦀️.rs:64` | `<1024` geometry entries | scene bound (the 256 selection cap stays with a328a05eb84d13993) |

Also mirror the numbers in the TS twins and the scene JSON schemas (`maxItems`/`maximum` 1024, 65536).

**Step 4** (a328a05eb84d13993): feed one `TileItem` per prepared node (painted bounds; key = `🔑️keys` digest of the node), publish tiles as `step` yields them, drop `dropped()`.
