# S5: can diff, inverse and replay stop on a missing tile? (2026-12-22)

## Verdict: not as the design words it. Step two not built

"`diff` and `inverse` gain one answer, `MissingBlobs`; the step runs again" does not work. A repaired version (below) could, at the price of rewriting the store's fold core. I recommend instead that **no fold ever reads a tile**.

Why the worded design fails:

1. **Most folds cannot stop.** Stepped callers can. The others are plain loops or one-shot functions (table). `fold_effective_edit` returns nothing and keeps a refused operation as a no-op, so an unanswered "missing" looks like "this edit changed nothing": silent divergence, not an error.
2. **"Run again" needs the whole working set resident and loses the work done.** One 8192x6144 layer is 192 MiB of tiles; the guest cache is 96 MiB. A filter or transform recomputed on rebase can never finish. Flood fill learns its tiles as it spreads, so each missing round restarts it. The step must be a job that keeps state (as `EditJob` in the tiles crate does), not a pure function called again.
3. **A tile that never arrives has no good ending inside a fold.** `Merge` replay refuses the whole batch; `Report` replay records a fatal no-op that replicas holding the tile do not record.

## Callers

`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `S` = `M/🏪️store`. Read, not run. "Change while waiting" says what exists today for that caller, not a tested behaviour.

| Path | Code | Can it suspend | State held | If the document changes while it waits |
| --- | --- | --- | --- | --- |
| Commit, one item | raster `✏️editor/📬️store-preparation`; generic `S/📬️paged-one-item/❄️cold-apply` (`diff`, `inverse`, apply in one phase) | Yes. Both are step machines; nothing is published before `Prepared` | base lease, mutation, authority, phase, raster apply job | Authority carries the generation. The publication's stale check was not traced |
| Commit, batch dispatch and member transactions | `S/⚙️engine/📥️lifted/…/📬️store-owners-batch-fold-and-history` `replay_mutations`, `M/🔌️plugin/🧵️instance/🪢️members/📥️staging/🔀️transactions` `transaction_prepare` | No. Loops over operations; `async` signatures do not help, the diff under them is not | loop locals | they hold `&mut` or a captured base; an await would freeze the store |
| Reopen (binary) | `S/🧾️document/📜️history/💧️hydration` `step_prepare_replay` -> `EditReplay` | Yes, per operation | `EditReplay`: cursor, running projection, inverses | document not live yet; queued remote input not traced |
| Reopen (text), runtime seed, state adopt | `S/🚪️io/📝️text` `loaded_history_replay`; `…/🌱️runtime-seed-construction-and-owned-close` `construct`, `adopt_state`; `fold_history` | No. `run` to completion | loop locals | not applicable |
| Store initialization | `S/🏗️initialization/🏃️runtime` `fold_forward`, `fold_reference_next_forward` | Yes, one operation per call, but the callee ignores refusals | current projection | not live yet |
| Undo, redo (fast path) | `adopt_tail_step`, `live_prefix_state`, `prefix_state_recorded` -> `fold_recorded`; `read_prefix_state` | No. Synchronous | none across calls | no wait is possible |
| Withdraw (the other agent's path) | `…/📑️delegating-operations-and-publication` `withdraw` -> `live_prefix_state` | No | none | same |
| Deferred reprojection (undo, redo, supersede, remote transitions) | `…/⏳️deferred-reprojection-and-supersede-reports` | Yes. Returns `Pending` | `PendingReprojection` + `EditReplay` | **restarts from the start** when `content_revision` moved. With a slow tile and a user who keeps painting it can starve |
| Time travel preview | `S/⚙️engine/🔭️derived-replay/🔭️history-preview` `step_derived_report_replay_in_order` | Yes. The only replay with a resumable producer installed | preview cursor, `EditReplay` | refused as stale by generation and revision |
| Time travel reads and checks | `state_before`, `refuse_blocking_history`, `derive_*_snapshot` | No | none | no wait is possible |
| Rebase for two users (remote ingest) | `S/⚙️engine/🧳️bundle` `commit_ready_remote_batch`: `fold_history`, then `replay_suffix_partitioned` = `EditReplay::run`; `accept_quarantined_events` | No. `run` | locals, `&mut` store | an await would hold the store exclusively |
| Hub codec | WIT `codec.apply-ops`, `replay-envelopes` (guest side of the two rows above) | The export is async; the folds under it are not | immutable input pair | nothing else touches it; a missing tile must fail the call |
| Other | `M/📡️spr` composite plan and `materialize`, tool machine, flow cursor steps, db path-map bridge, workflow run admission, member facets | No. One-shot | none | none of these touches raster tiles today |

Never tiled: config, presence, transient stores.

Only raster's `diff` reads pixels. Its planned `inverse` (`set-layer-image{base}`) needs none; `write-pixel-region`'s does.

## The repaired version, if the contract is kept

- The missing answer lives on the two retained preparation traits (`ArtifactReplayPreparation`, `ArtifactStoreOneItemPreparation`), which already hold state between turns, not on `MutationOutcome`. Raster already implements both.
- Attach the replay producer to every `EditReplay`, not only the preview.
- Replace every "No" row above with a stepped `EditReplay` (no `run`, no `fold_effective_edit`), and make tail undo, redo and reads asynchronous to their callers.
- Do not restart a waiting replay for an appended edit (`absorb_tail_growth` covers only a growing tail edit).
- Decide what a tile that never arrives does to each of them. I have no good answer for `Merge`.

Most of those files are the store engine the other agent is changing now.

## What I would choose: folds that never read tiles

A layer's image is a value that needs no pixels to compute:

```
LayerImage = Stored  { width, height, root }
           | Derived { id, width, height, inputs: [LayerImage], intent, witness? }
id = BLAKE3("SMTD" || input ids || BLAKE3(intent))
```

- `diff`: if the current image is the witness base, take the witness result (`Stored`). Otherwise record `Derived`. Both are pure and synchronous. `inverse`: put the previous value back.
- Pixels of a `Derived` image are produced outside every fold by one materializer: a resumable job over the tiles crate, bounded cache, progress, cancel, memo `id -> root` (a local cache, rebuildable). It first materializes the inputs; if they equal the witness bases it adopts the witness result without computing.
- A tile that never arrives leaves that layer pending. History, messages and convergence are untouched.
- Commit is unchanged in kind: the author materializes and attaches the witness in the raster preparation job, which already suspends.

Effect: **no store, replay, undo, time travel or hub codec change**, nothing for other plugins, no cost to them, and it fits the other agent's withdrawal and replay as is, because that replay stays tile-free. No hook is needed in their files.

Costs, to accept before choosing it:
- the snapshot field becomes a sum type, and every reader (S6) asks the materializer and may get "pending";
- a derived image is identified by how it was made, so equal pictures made differently do not deduplicate, and after one concurrent edit later witnesses no longer match the symbolic value, so the layer stays `Derived` in the document (the materializer still adopts their results) until a checkpoint writes the `Stored` value;
- anything that writes a self-contained document (export, checkpoint, segment seal) must wait for materialization;
- a diff can no longer report anything that depends on pixels; those checks move to the author's preparation;
- result size must follow from the intent alone (true for paint, fill, filter, transform, flatten).

## Proof to build if chosen

On the materializer: a synthetic 2 GiB of tiles generated on demand; a stated ceiling (cache bytes plus one job) asserted by a counting source; empty cache and full cache give the same root; cancel after every step; a tile that never arrives leaves "pending" and a later arrival completes. It needs no file outside a new crate, the tiles crate and raster.

## Not verified

Nothing was compiled or run for this note. The table comes from reading and name search (`fold_*`, `EditReplay`, `ColdMutation::diff`, `replay_suffix_partitioned`, `prefix_state`); callers reached through other names would be missed.

## Accepted model: design updated, proof built (2026-12-22)

Design: `design-tiled-pixel-storage-2026-12-22.md` sections 0, 3-10 (parts), 11 (S5, S5b, S6, S7), 12, 13.

One correction to the verdict above. It said a checkpoint writes the `Stored` value of a diverged layer. That is wrong: replicas loading the checkpoint and replicas replaying would hold different snapshots. Chains are folded by an ordinary edit, `settle-layer-image{id, result}`; checkpoints only follow. Whether raster can declare it "not an undo target" without store changes is assumed, not read.

### Proof crate `semio-framework-pixels-materialize` (`🧰️framework/🔨️modules/🔲️pixels/🪄️materialize/`)

Fold rules (`edit`, `settle`, ids), a resumable `Job` with progress (cancel = drop), a first-in first-out blob cache, a `BlobHost` interface, a tile-local flood. Added to the tiles crate: `TileWriter` (tile-by-tile writes); `EditJob` now runs on it with the same unit count. Not wired into raster.

Rust is **not compiled or run**. Tests written: fixture chain (13 steps; ids and roots, empty and warm cache); cancel after every step; a blob that never arrives; tiled against whole-image kernels (flood on noise, diagonal stroke); witness and settle; witness mismatch; 2 GiB document (11 layers of 8192x6144, 64 pattern tiles per layer generated on demand, peak allocation at most 24 MiB with a 4 MiB cache, measured with the requested/released meter; flood, invert, crop plus blur, rotate, four paints).

TypeScript: the fixture's expected ids and roots come from whole images through the TypeScript kernels, `sharp` (rotate, flip, crop) and `@noble/hashes` (ids); 1 pass. There is no TypeScript twin of the materializer. Regenerate with `materialize-fixture.ts`. Steps 9-12 (rotate, flip, rotate back, flip) give step 8's root under a different id: the "equal pictures, different identity" case in the fixture itself.

### Kernels: what demands the whole image, and the smallest change

| Kernel | Used on windows | Whole image needed | Smallest change (S5b) |
| --- | --- | --- | --- |
| `StrokeSweep::windowed` | yes, one tile | no | none |
| `PixelEditJob` tone, blur, sharpen | yes, tile plus halo | no | none |
| `PixelEditJob` rotate, flip | yes, preimage window | no | none |
| crop | not needed, a region read | no | none |
| `fill_in_place` | yes, one tile with its coverage | no | none |
| `flood_selection`, `PixelFloodSelectionJob`, `FloodRegionCursor` | no; `flood.rs` in the crate, checked against `flood_selection` | yes: mask, seen and queue per pixel (and the source, except `uniform`) | state per tile; move `🌊️flood` into `P/✍️editing` |
| `PixelEditJob` resize | no, refused | yes: positions are absolute in the source | a window entry point taking window origin and both full extents |
| `validate_extent` (16 Mi pixels) | only windows are passed | refuses 8192x6144 in the whole-image paths, including `paint_stroke_region` and flood | a tiled limit for window callers |

Determinism gaps still in the kernels (design section 4): `hypot` in brush coverage, `powf` in contrast and gamma. The fixture uses axis-aligned strokes and neither filter, so its roots do not depend on them.

## Settle assumption: false (read in source, 2026-12-22)

`S` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`. `settle-layer-image` cannot stay out of undo without store changes.

- Publishing any edit empties the redo stack: `S/⚙️engine/🧳️bundle/🦀️.rs` (`replace_redo_edit_ids_retained(store, Vec::new())`). A settle committed after an undo would destroy redo.
- Undo takes the last local Document-lane edit (`S/⚙️engine/📥️lifted/🏪️store/↩️supersede-undo-redo-and-backbone-pump/🦀️.rs:188-219`). A settle would be an undo step of its own.
- A non-Document lane does not help: one-item preparation admits the Document lane only (`S/📬️paged-one-item/🦀️.rs:206,217`, `🔌️plugin/♻️lifecycle/🦀️.rs:268-286`), and the wire envelope carries no lane (`📡️replication/🔗️causal/🦀️.rs:58`).
- `UndoPolicy` has no "not an undo target" value.

Replacement, no store change: there is no settle edit. A witness names the input **value id** (stored or derived). An author materializes the current value and witnesses the next edit against it, so a `Derived` layer is `Stored` again after one edit. Undo and redo behave as for any edit. Checkpoints may hold `Derived` values.
Changed: `🪄️materialize` (`Witness.base` is now `Witness.input: ValueId`, `settled` removed, schema leaves, one test rewritten) and design sections 4, 11, 12, 13, 14.

## Switch plan (S6, S7)

`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`, `H` = `.../🖨️raster/🔨️modules/🏠️host/🧰️owned`, `P` = `🧰️framework/🔨️modules/🔲️pixels`. File names below mean their `🦀️.rs`. Crate names drop `semio-s-artifact-raster-`.

Scope: raster only. No other crate reads raster assets (outside raster only `fixture-sweep` and `declared-inference` tests depend on raster crates), and the app declares no child slot. `stdio.semio.image` stays.

### Byte and file limits (262,144 bytes, 32 files; mounted non-test sources)

| Crate | Bytes left | Files |
| --- | --- | --- |
| editor-commands | 2,728 | 27 |
| editor (app) | 5,291 | 16 |
| editor-commands-2 | 181,094 | 31 of 32 |
| model | 40,254 | 19 |
| editor-clipboard | 74,552 | 23 |
| host-pixel-pipeline | 131,780 | 9 |

So: no new code in `editor-commands` or the app beyond changed calls, no second new file in `commands-2`, and the preparation driver replaces code in `host-pixel-pipeline`.

### Order, user value, owners

| Step | Needs | Owner | What the user has afterwards |
| --- | --- | --- | --- |
| A = S0 derived inverses off wire and log | nothing | store + mutations | **An ordinary painting session is safe**: every stroke and fill syncs and about 3,000 strokes fit the folder. Not flatten, merge, import; a stroke over about 12,000 points is refused with a text |
| B size admission at import and paste | nothing | import | **A large photo is no longer lost silently**: it is refused in EN and DE. In a shared space the limit is about 256x256 pixels, which is what syncs today |
| C = S5b kernels | nothing | pixels | no visible change |
| D = S6 asset accessor | nothing | raster, four owners | no visible change |
| E = S4a folder blobs, then S7 | C, D | one switch owner plus readers | **Large photos save and reopen in a local folder**; a stroke costs its tiles, not the layer. Shared spaces still refuse them |
| F = S4b hub blobs | E | replication + hub | large photos sync |
| G = S8a, S8b, S8c | E | three owners | imports above 16 MiB encoded, less memory, faster display |

A and B are independent of everything and come first. A stays useful after E (E makes raster inverses small by itself). The 3,000 and 256 figures come from the save-and-reopen note's arithmetic, not from a run.

Step B files: new check in `X/✏️editor/🎞️reserved-import/🪜️base64` (import-ingress, 204,010 left), call in `X/✏️editor/🎞️reserved-import` (app, a few lines) and `X/✏️editor/📋️clipboard/📌️paste`, code and EN/DE text in `X/🧬️schema/📢️fault-notices`, fixture plus TypeScript test beside it. Compile: import-ingress, fault-notices, editor-clipboard, editor.

### C = S5b, to finish before E (`P`, compile `semio-framework-pixels`, `-materialize`)

1. `P/✍️editing`: `sqrt` for `hypot`, first-party `pow` (Rust and TypeScript).
2. **Gap in the proof:** `paint-stroke`, `fill-region`, `fill-selection` and `apply-filter` carry `selection: Option<RasterSelectionSpans>`; `Intent` has no selection and no fill-selection form. Add it to `P/🪄️materialize` (schema leaves, value id, job, fixture). Without this S7 cannot state these edits.
3. Resize: one kernel, `P/🔁️resample` `ResizeJob` (windowed, resumable, `source_rect` names the input tiles to read). `🪄️materialize` depends on `pixels-resample` and stops returning `Unsupported`. It cannot be called from `✍️editing` (the resample crate depends on it), so `PixelOperation::Resize` is removed in S7. No second resize entry point was written. Nearest matches today's result; bilinear reduction is filtered over the footprint, so it differs from today's 2x2 and is better.
4. Flood: mount `P/✍️editing/🪣️flood/🧱️tiled` from `✍️editing/🦀️.rs` (`#[path="🪣️flood/🧱️tiled/🦀️.rs"] pub mod tiled;`), use `TiledFlood` in the job, delete `P/🪄️materialize/🌊️flood`.

### D = S6, accessor without representation change

D0 (one owner, compile `model`): new `X/🧬️schema/🖼️asset-pixels/🦀️.rs`, mounted from `X/🧬️schema/🦀️.rs`: `type RasterAsset` (today `RasterAssetChild`), `trait AssetSource`, `asset_extent`, `asset_id_of`, `asset_pixels(&RasterAsset, &dyn AssetSource) -> Result<Cow<[u8]>, AssetPending>`, `asset_from_pixels`. Today's source is `InlineAssets`. The signatures are final, so D readers do not change again in E.

Then, each set independent; compile the named crate and its dependents:

| Set | Files | Compile |
| --- | --- | --- |
| D1 io | `X/🚪️io/🧩️composite-and-media`, `.../🧵️prepare`, `X/🚪️io/🌉️semio-bridge`, `X/🚪️io/🖼️media-bridge` | io-media-bridge |
| D2 io | `X/🚪️io`, `X/🚪️io/🎞️scene-projection`, `X/🚪️io/🪪️asset-and-kind`, `X/🚪️io/🏭️format-bridges`, `.../🏛️vector-and-gif-bridge` | io, io-formats |
| D3 editor | `X/✏️editor/📋️clipboard/🖼️source`, `.../📌️paste`, `X/✏️editor/📌️panels/🔍️inspection`, `X/✏️editor/🎯️selection`, `X/✏️editor/🎮️commands/🎬️set-active-example`, `X/📚️examples/🎬️demo`, `X/🧬️schema/💡️inferences` | examples, editor-session, editor-clipboard, editor-panels, editor-commands-2 |
| D4 commands | `X/✏️editor/🎮️commands/🎭️mask-from-selection/🧵️work`, `.../🥞️flatten-layers`, `.../🥞️flatten-layers/🧵️work`, `X/✏️editor/🎞️reserved-import` | editor-commands (must not grow), editor |

Then compile `semio-s-artifact-raster-raster`.

### E = S4a then S7

S4a (store owner): the native actor writes new blobs to `FileBlobStore` before the log and refuses a shared-space edit that references one; the plugin world gets blob load and write (`🔌️plugin/🧬️schema/📜️blob-custody.wit` exists; no `import blob-custody` was found in any `.wit`, so wiring it into the raster world is part of this step).

S7 changes one type, so the raster crates do not all compile between its first and last edit. Keep it one window with one build at the end of each level. Levels in dependency order:

| Level | Files | Compile | Separable owner |
| --- | --- | --- | --- |
| 1 | `X/🧬️schema` (`🦀️.rs`, `📸️snapshot`, `🖼️asset-content-and-patch` and `map-receiving.rs`, `🖼️image-payload`, `🔑️content-hash`, `🖼️asset-pixels`, the five schema leaves), `X/🚪️io/📝️text/📸️snapshot/📦️record` and `🪄️paged-transform/🖼️assets`, `X/🚪️io/🪶️sqlite/📸️snapshot`, `X/🚪️io/💾️binary/📸️snapshot/🛬️paged` | model | model owner |
| 2 | `X/🧬️schema/🔺️diff` (`🦀️.rs`, `🌲️layer-tree-apply`, `🖌️repaint-canvas`, `🧱️delta-model`, leaves), `X/🚪️io/📝️text/🔺️diff` | diff | diff owner |
| 3 | `X/🧬️schema/🧬️mutations/`: `🖌️paint-stroke`, `🪣️fill-region`, `🫗️fill-selection`, `🌈️apply-filter`, `🔄️transform-image` (intent + witness), `🔲write-pixel-region` (bounded to 65,536 sample bytes), `🖇️add-layer-asset` and `↩️inverse`, `🗂️remove-layer-asset` and `↩️inverse`, `🎯️targets`, `🖌️pixels`, `🦀️.rs`, new `🖼️set-layer-image`, leaves; `X/🚪️io/💾️binary/🧬️mutations/{original,borrowed}.rs`, `X/🚪️io/📝️text/🧬️mutations` and `image.rs` | mutations-layer-props, mutations-pixels, mutations-layers, mutations | mutations owner |
| 4 | `H/♻️retirement`, `H/🧬️snapshot-clone` and `📜️demands`, `H/📐️bounds-census`, `H/🧱️retirement-bounds` (shrinks: no byte-wise clone or census of pixels) | host-retirement-bounds | owner A |
| 5 | `H/🔲️pixel-compute`, `🔲️pixel-publication` (+ `📜️demands`, `🧱️region-inverse`), `🔲️pixel-result`, `🔲️pixel-source`, `🖼️asset-publication`, `🖼️image-copy`, `🔲️pixel-pipeline`: replaced by one driver of `Materializer` (materialize input, compute, witness, "nothing changed", pending, progress, cancel) | host-pixel-pipeline | owner B, the core |
| 6 | `H`, `H/🧩️mutation-candidate`; `AssetSource` of the materializer cache in `X/✏️editor/🧠️session` | editor-session, host, host-navigation | owner B |
| 7 | the D1 and D2 files (only the source passed in), `🦀️.rs` of the raster crate | io-media-bridge, io, io-formats | owner A |
| 8 | `X/✏️editor/🎮️commands/🖌️paint-stroke` and `🧵️work`, `🎭️mask-from-selection/🧵️work`, `🥞️flatten-layers/🧵️work`, merge-layers work, `X/✏️editor/🎞️reserved-import` and `🪜️base64`, `📋️clipboard/📌️paste`, `🎭️modes/✏️edit/🪟️windows/🖼️composite/🫧️transient`, pending and witness-mismatch texts in `📢️fault-notices` | fault-notices, import-ingress, editor-modes, editor-clipboard, editor-commands-2, editor-commands, editor-merge, editor, viewer, raster | owner C |
| 9 | every raster fixture and example by hand, `*.ts` twins of levels 1 to 3, test crates | all `*-tests`, `fixture-sweep`, `declared-inference` | one owner per crate |

Flatten and merge keep today's meaning in E: the author computes the result and the edit states the records and the result `Ref` (no multi-input intent is needed).

Fixtures needed with E: expected ids and roots for paint, fill, filter, transform, import, flatten, merge, undo; two stores painting one layer concurrently (both strokes kept, next edit stores it); `sharp` composite check.

Not verified: the file lists come from name searches (`rgba8`, `raster_asset`, the asset and region types); a reader that only passes a snapshot through can be missing and will show at the level's compile. Byte counts follow `#[path]` mounts and skip `cfg(test)`.

## Selection gap closed (materializer, 2026-12-22)

Raster's meaning, read in `X/🧬️schema/🎯️selection`, `🖌️paint-stroke`, `🪣️fill-region`, `🫗️fill-selection`, `🌈️apply-filter`: `selection: Option<spans>`, spans over row-major pixel indices with coverage 0..255; none is everything, an empty list is nothing; soft coverage scales a brush's opacity and blends a filter; unselected pixels block a flood; a span past the image refuses the mutation; flips take none. All of it is in `P/🪄️materialize` now; the coverage goes into the existing `PixelEditJob`, `StrokeSweep` and `fill_in_place`, so the arithmetic is the same code.

- `Intent { action: Action, selection: Option<Selection> }`, `Selection::Spans` (at most 512) or `Selection::Mask(TiledImageRef)` with coverage in alpha; `MaskJob` writes a mask from spans, one tile per unit.
- Value id: after the operation bytes, nothing without a selection (ids of unselected edits are unchanged), else `1, count, (start, length, coverage)*` or `2, mask root`.
- A second user needs the input value, the intent and the mask blobs. S4a/S4b must upload mask blobs with the edit, like witness tiles; a missing one leaves the job `Pending`.
- S7: the raster commands turn their spans into `Spans`, or above 512 into a `MaskJob` result; level 3 mutations carry that instead of `RasterSelectionSpans`. Raster refuses spans by their end only; the materializer also requires them disjoint and ascending.

## Further kinds of edit: resample and adjust

Both become further `Action` variants of `P/🪄️materialize` (step C) and are wired into raster only in S7. `apply-filter` kinds, `transform-image` and the new mutations of the two other notes must not be added to the inline-pixel storage first. Adjustment layers are not edits of pixels: they stay a compositor matter (`🧩️compositing`) and need no materializer work.

| Action | Kernel | Input window for one 128 px output tile | Extent | Selection | Exact across platforms |
| --- | --- | --- | --- | --- | --- |
| `Resize{width,height,filter}` | `ResizeJob(source, destination, filter, window)` | `source_rect()`: about tile x reduction plus filter support | stated in the intent | refused | yes by construction: `f64` `+ - * /`, `sqrt`, `floor`, `ceil`, `round`, own sine |
| `Transform{matrix,filter}` (layer pixels) | `TransformJob(.., Pixels, window)` | `source_rect()`, `None` means transparent | stated in the intent | none | yes, same rules; the six matrix numbers are recorded, never angles |
| `TransformSelection{matrix,filter}` | two `TransformJob`s (`Pixels`, `Mask`) and `drop_floating` | source window of the transformed pixels and of the coverage, plus base and coverage at the output tile | grows to the stated union | the selection is the object moved | yes |
| `Effect(Effect)` (levels, curves, hue, balance, threshold, posterize, noise, gradient) | `EffectJob(effect, rect, pixels, coverage)` | the tile itself; `rect` carries absolute position for noise, dither, gradient | unchanged | coverage passed straight in | yes: integers, `sqrt` only seeding an exact integer root, gradient source-over in `+ - * /` |
| `Retouch{clone, dodge, burn}` | `BrushJob(retouch, stroke, size, BrushWindow)` | the tile; clone also the tile moved by the offset, both from the input | unchanged | `BrushWindow.selection` | yes |
| `Retouch{smudge}` | `SmudgeStroke`, one stamp per step | `window(step)` of the partial result, up to about 1025 px square at the largest brush (4 MiB) | unchanged | `apply(.., selection)` | yes |

Wiring work, per row:
- Resize and transform read more than the cache holds when they reduce strongly (a 128 px window at 16x is about 2,100 px square, 17 MiB; at 64x far more). The job must cut the output tile into sub-windows so that one source window stays near 1 MiB, or raise the cache. Resize refuses more than 64x, transform widens its filter at most 16x.
- Smudge does not fit the one-tile `TileWriter`: each stamp is an `EditJob` on the previous stamp's result, so one unit is one stamp and intermediate nodes are garbage blobs. It needs its own job state and a test that the memory ceiling holds.
- Intent bytes need a tag and field order per variant (stroke points of the adjust crate are integers in sixteenths, so nothing to round).
- `Effect` replaces the float `Threshold` and `Posterize` operations (they differ on exact luma ties); `Resize` replaces `PixelOperation::Resize`.
- "Exact" is by reading the sources and the two notes: their Rust had not been compiled or run when they were written; the recorded digests of `R/🧪️tests` are the proof once it has.

In the S7 plan above, step C item 2 is done. C is now: `sqrt` for `hypot` and first-party `pow`; the actions of this table; the tiled flood (which now takes the tile's selection in `visit`).

## Blur and sharpen performance

### Where the time went (4096x4096, smooth gradient, release, one thread, 4 MiB cache)

| Part | blur 4 | sharpen |
| --- | --- | --- |
| Whole materialization before | 6.98 s | 2.14 s |
| Kernel alone on the 1,024 windows | 5.63 s (81 samples per pixel) | 0.75 s |
| Reading the overlapping windows | about 0.6 s | about 0.6 s |
| Rest: result hashing, tiles evicted and read again from the host | about 0.7 s | about 0.7 s |

Blur was the kernel. Sharpen was the kernel plus the windows: every read hashed the whole tile again (a window touches 9 tiles, so 9 hashes per output tile), and the first-in-first-out cache let results push out tiles the next windows needed.

The fixed cost was not 400 ms of encoding and hashing: reading 1,024 tiles took 178 ms, of which 106 ms hashing; the plain invert kernel 183 ms; hashing the results about 100 ms. The 72 ms of the tile crate's timing is an encode of a different, partly uniform 4000x4000 image and is not part of an edit.

### Changes

- One box law (`fill_window`, `slide_window`, `kernel_color` in `✍️editing`): a column sum per image column and one window sum, all integers. A pixel costs the same at every radius. The pixels are byte-identical to the old kernel, so schema and fixture values did not change; five fixture cases were added. The TypeScript twin does the same.
- `TileBlobs::verified_on_entry`: the materializer cache already checks every blob against its hash when it comes in, so reads no longer hash again. Other stores keep verifying on every read.
- The cache lets written blobs leave first, so the source tiles of the neighbouring windows stay.
- Halo pixels of a window are no longer computed, only read (the materializer passes coverage 0 for them).
- The column sums live in the job's scratch buffer (`PixelEditStorage::scratch`, formerly `stroke_segments`), reserved and retired like the stroke scratch. The raster host's one use of the field is renamed with it.
- `recommended_grant` no longer lowers the grant for blur.

### After (same machine, one run; a run while other builds were active gave blur 16 = 0.95 s, so these numbers move with load)

| 4096x4096 | before (coordinator) | after |
| --- | --- | --- |
| blur 1 | - | 390 ms |
| blur 4 | 8.53 s | 413 ms |
| blur 16 | - | 481 ms |
| selected blur 4 | 3.33 s | 247 ms |
| sharpen | 2.08 s | 402 ms |
| invert | 443 ms | 329 ms |
| contrast | 515 ms | 347 ms |
| diagonal stroke | 304 ms | 214 ms |

The small growth with the radius left is the halo itself: a radius 16 window reads 160x160 pixels per 128x128 tile.

Against libvips (`sharp.convolve` box, opaque image, radius 1, 4, 16): blur differs by at most 1 level, sharpen at amount 1.5 by at most 2 levels (libvips rounds the mean before the difference is taken).

### Several threads (not built)

Output tiles of one kernel node depend only on the input, never on each other. The single owner of cache, writer and host would read each window and file each result in tile order; workers would run kernel and hash. Native: a fixed thread pool with a bounded queue of windows (about 2 per worker, 100 KiB each). Browser: Web Workers each with their own wasm instance, windows and results moved as transferable buffers; shared-memory wasm threads would need cross-origin isolation and buys little over copying 100 KiB. Cancellation is dropping the queue; progress stays one unit per tile.

Worth it: not yet. Four workers could take a 4096x4096 kernel from about 0.4 s to roughly 0.15 s (an estimate, not measured), and tiles already appear one by one. It pays off for 16384-pixel images and live previews. Before that, SIMD BLAKE3 in the hash module is the cheaper win: the portable hash runs at about 0.6-0.8 GB/s and every edit of every kind pays it.

### Checks

- Release, `test-materialize-timing.sh`: materialize 11 of 11, tiles 6 of 6.
- Release, pixel editing: the pixels companion crate (`test-pixel-editing.sh`) does not compile at the moment, three errors in its GIF and PNG decoding parts, outside this change. The six editing tests that the change touches (neutral cases, work budgets, radius independence, cancel, storage retirement, one-pixel stop and budget) were run once by mounting them in the materialize test binary: 6 of 6. The mount was removed again. The remaining editing tests and the raster host's `pixel-work.rs` have not run.
- TypeScript: editing, materialize, tiles and adjust tests, 105 of 105.

## Step C built, step D prepared (2026-12-22, evening)

### Companion crate (GIF and PNG)

The three errors were a missing dev-dependency of `semio-framework-pixels-tests` on `semio-framework-pixels-gif`. The published manifest is identical to the local one, so it was fixed here. The crate then ran 102 passed, 7 failed (all editing tests passed). The failures are in PNG decode (4), PNG encode work (1), image decode close (1) and a retirement mask lease (1). Newer published versions of `📷️png/📥️decode/🦀️.rs`, `📸️jpeg/📥️decode/🦀️.rs`, `🧩️compositing/🦀️.rs` and `♻️retirement/🖼️image/🦀️.rs` had not arrived; whether they fix the failures is not verified.

A later run of the same crate did not compile: `semio-framework-deflate` was arriving file by file (new `🧱️inflate-state`, older `🚰️inflater`). So the editing tests have not run since the `sqrt`/`pow` change unless a later entry says so.

### Built

- `✍️editing`: `sqrt` instead of `hypot`, first-party `exp2`/`power` in Rust and TypeScript; four contrast and gamma fixture cases; `TiledFlood` mounted and used by the materializer; `🪄️materialize/🌊️flood` deleted.
- `🪄️materialize`: actions `Resize`, `Transform`, `TransformSelection`, `Effect`, `Retouch`; `🪟️windowed` cuts an output tile into pieces of at most 1 MP source each and keeps a window across missing blobs; `🫳️smudge` holds at most 6 MiB of working tiles. Schema leaves, identity bytes, TypeScript oracle and `added` fixture chain.
- `🔁️resample` transform: column weights are computed once per pixel. Same bytes; the sixteenth-size rotation went from 12.4 s to 1.35 s.

### Measured (release, one test thread, 4 MiB cache, 4096x4096)

Every result has the root of the whole-image kernel result. Peak is true retained heap per job (disk blobs excluded), ceiling 24 MiB, highest seen 13.1 MB. Times moved with the raster build running beside them.

| edit | time |
| --- | --- |
| resize to 64 / 512 / 5000x3000 | 0.49 s / 0.22 s / 0.27 s |
| rotate 30 degrees, bilinear | 0.5 to 2.1 s (load) |
| rotate and shrink to a sixteenth, lanczos3 | 1.3 s |
| move a selection | 0.34 s |
| hue, clone, dodge | 0.33 s, 0.14 s, 0.02 s |
| smudge, within a mask, within spans | 0.23 s, 0.12 s, 0.04 s |

### Step D

`step-d-asset-accessor.patch` (apply with `patch -p1` at the repository root; dry run clean, not compiled). It adds `asset_owner(&RasterAssetChild) -> Option<Arc<SemioImageSnapshot>>` to the model crate and routes every non-test reader through it. Deviation from the plan: no `AssetSource`/pending signature yet, because today's readers hold the decoded owner across turns and nothing can be pending; step E changes this one function and then its callers' pending handling. Compile: model, diff, mutations-pixels, io, io-media-bridge, host-pixel-pipeline, editor-session, editor-panels, editor-commands, editor-commands-2, import-ingress, then `semio-s-artifact-raster-raster`.

### Lock file

`ttf-parser` in `🧰️framework/Cargo.lock` stays: the published manifest of `semio-framework-canvas-scene` (`🖼️canvas/🎬️scene/📦️packages/🦀️rust/Cargo.toml`) needs it.

At 19:45 `🗜️deflate/🚰️inflater/🏃️run/🦀️.rs` had still not arrived, so no crate that reaches deflate compiled. Not run in Rust: the four new contrast and gamma fixture cases and the companion editing tests after the `sqrt`/`pow` change (TypeScript passes; the materialize tests, including the stroke and flood roots, passed after the change). Run `test-pixel-editing.sh` once deflate is complete.
