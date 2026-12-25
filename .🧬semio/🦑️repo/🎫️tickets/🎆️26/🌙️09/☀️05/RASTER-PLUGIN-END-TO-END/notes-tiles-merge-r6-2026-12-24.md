# 🧵️ Tile switch merged on one base (2026-12-24)

## l1, the landing state: ready, do not change

`/private/tmp/l1` = clone of live (2026-12-24, about 05:40; no `.cache`, `node_modules`, `target`, `🗑️generated`; no key file was found in the root), then:

1. **Stdio** plugin replaced by the one of `/private/tmp/live-1` (751 files differed).
2. **Raster export change** taken out: 29 raster files from live-1, 5 files it added removed (`l1-base-files.md`).
3. **Fixes of `live-fixes-2026-12-23.md`:** `Notice`, `Noticed`, `IoFidelity` re-exported in the plugin crate root (added by hand; the other two framework fixes are already in live); jpg and lopdf come with stdio and raster from live-1.
4. **`second-wave-mount-live.patch`:** applied with `-F0`; 10 hunks in 4 export files did not fit a tree without the export change. `📤️export-formats`, `📤️export`, `🧵️work` and `🎮️commands/🦀️.rs` are the `r5` copies (live-1 equals `r2` for them, so `r5` = that plus the wave). In the wire and action bridge law the three document export rows are out and the counts are 102.

The target check finds 38 unresolved references in the touched files, all already unresolved on live: see `l1-unresolved-references.md`.

### Open in l1

- **Cargo locks not refreshed or verified.** Run `repo cargo … -- update --workspace --offline` for the raster and the root manifest first.
- **Over the crate limits:** from the wave `semio-framework-pixels` lib-test (262,958 bytes; live 259,568) and `semio-renderer-wgpu-shell-window-actions` lib and lib-test (278,639 and 301,966 bytes); already over on live `semio-ui-retained-tree-tree` and `semio-framework-surface-paint` (lines and, for paint tests, bytes), which the wave makes larger.
- **Other plugins** (writer, mathematical, flow, trinity, dag, gis, …) stay at live and expect the new stdio: their own workspaces do not load. Neither the raster nor the root workspace reaches them.

## r6 (clone of l1): state after each part

Tools: `scratchpad/s1/r6/apply.py <part> <patch>` (pre-state under `pre/<part>`), `check.py` (compared with the same check on `l1`), `reach.ts`.

| Part | Rejected | How resolved |
| --- | --- | --- |
| accessor | 0 | |
| overlay (`tiles-overlay.py`) | 0 | |
| S1, stage 1, stage 2, testsplit | 3 (stage 1, SQLite snapshot) | the wave already has 29 tables: only `raster_asset` 9 → 10 columns, and the TypeScript reader reads `tiles` |
| part A | 35 hunks in 21 files | three-way merge (base: `r2` with accessor and stages). Both sides kept: wave's mutations (alpha lock 30, erase similar 31, layer style 32) and A's `set-layer-image` 33, `seal-layer-image` 34 (proto 34, 35); paint stroke keeps the pen (`pressures`, then mask and witness: binary rows 12–16); wave's pixel computation in `paint-stroke` and `apply-filter` removed as A requires; `repaint-canvas` and `kernel-job` deleted; test rows carry both field sets. **Open until the materialize wave:** `erase-similar` still calls the removed canvas helpers (its tile leaf is `tiles-wave-erase-similar.rs`); alpha-lock refusals of the removed computation |
| local edit limit, refusal, document references, tiles references | 0 | blob transfer references skipped: already live |
| part C, manifest fix | 4 hunks in 3 files | `composite-and-media` keeps the wave's `into_job(anchor)` and takes the `AssetSource` argument; the wave's `raster_composite_image_with` takes it too (caller in `🧿️image-hub`: `InlineAssets`); the artifact package script lists the tile import crate |
| part B | 5 hunks | the wave had changed `pixel-compute`, `pixel-work`, `stroke-performance`, `undo-regions`, which B removes: deleted; candidate arms resolved by hand; `EraseSimilar` added to `image_mutation` |
| part D | 0 | |
| materialize wave | 0 | |
| wave wiring | 38 hunks | three-way merge; duplicates it left (magic eraser arms, alpha lock / layer style rows and arms) removed by hand; `EraseSimilar` text variant got mask and witness. `stroke_segment_coverage`: the wave already takes the pen through `pen_segment_coverage`, hunk skipped |

**Tile stack merged. Not portable by merging, `r6` does not compile there** (they use the inline canvas helpers part A removes, or literals without `witness`): `resize-image`, `transform-selection`, `draft-preview`, `paint-stroke` command work, and the editor commands and editor tests that build pixel mutations directly (`pixel-edit`, `paint-gradient`, `magic-erase`, `delete-selection`, clipboard mutation, config, app). List: `scratchpad/s1/r6/literals.py`, `removed.py`. Part D left these open; they belong to the commands-crate and painting steps.

## Result

`tiles-complete-on-l1.patch` is the whole difference `l1` → `r6` (applies to `l1`, dry run clean). It replaces the older tile patches (`tiles-switch-*`, `step-d-asset-accessor-2`, `local-edit-limit`, `refusal`, `framework-*-references`), which stay in the ticket.

It is a merge, **not compiled**: beside the unported producers above, `cargo` locks are not refreshed.

TypeScript tests of the changed test files: 19 files run, all pass except one law in `🧬️schema/🧪️tests/🚪️asset-door`: `📌️panels/🗿️artifact` and `🚪️io/🧿️image-hub` still read the inline image past the door (they would see nothing for a tiled image). Three stale carriers of deleted files were removed from its fixture. Not run: materialize oracle, `command-rejection`, `document-load-effects` (not `bun test` files).

Not started: commands crates, the paint-stroke commit, import wiring.

Crate limits on `r6` (186 targets touched): over are `semio-framework-pixels` lib-test (263297 bytes), `semio-os-store-durable-group-tests` lib-test (271136), `semio-renderer-wgpu-shell-window-actions` lib and lib-test, `semio-plugin-reactor-lifecycle` lib-test and `semio-plugin-reactor-turn` lib-test. All six were already over on `l1`; the merge made each a little larger. `reactor-split.patch` is not in `r6`.

## Port step 1 and start of step 2 (Rust)

- Plan: `plan-pixel-command-crates-2026-12-24.md`.
- New crate `semio-s-artifact-raster-raster-editor-authoring` (`E/🪄️authoring`): `Authoring` (host-free: compute, fetch, store, witnesses last) and `AuthoringJob` (blob port). One test with fixture: an edit inside one tile of 1024×1024 fetches and stores at most 3 blobs. Registered in the raster `Cargo.toml` and the package script; reachability check 0 problems. **Not compiled, test not run**, no language-neutral second implementation, not in `📋️build-owners.json`, lock not refreshed.
- Not done: moving the command payloads, every producer port, paint-stroke commit, import wiring, editor tests.
- `surface-paint`, `window-actions`, pixels tests, retained-tree: not touched in this step.
- `tiles-complete-on-l1.patch` does **not** contain this crate.
- Removed a stray `🫙️image-tiles/🦀️.rs.orig` left by my merge.

## Port: `editor-authoring` finished to the three decisions (Rust, not compiled)

- `📝️planned`: `PlannedEdit`/`PlannedKind` state a pixel edit without witness; only `Authoring` turns one into a `RasterMutation` (`seal` is private to the crate). `Authoring::step` answers mutations only after every made blob is stored.
- Each pixel leaf now has a free `intent_of(…)` that its own `intent()` and `PlannedEdit` share. Signature changes: `apply_filter::effect(filter, params)`, `apply_filter::operation(filter, amount)`, `transform_image::operation(name, origin, size)`, `paint_stroke::operation_of(target, tool, brush, points)` replaces `operation_with_points`.
- Selections above `MAXIMUM_INLINE_SPANS` (512) runs become a tiled mask with the framework's `MaskJob`, one tile per step; the threshold is decided in `PlannedEdit::masked_runs` alone. Test at 512 and 513.
- The test compares the written pixels with `image::imageops::replace`.
- Listed in `📋️build-owners.json`. Lock not refreshed. `tiles-complete-on-l1.patch` not regenerated: no command group is finished.
- **Limit of decision 3:** the leaf structs and `RasterWitness` keep public fields because the wire decoders, text grammar and tests build them. A producer that goes through `PlannedEdit` cannot emit a mutation without an authored witness; other code still can construct one.
- **Next:** payload crate `editor-pixel-commands`, `pixel-works` with `AuthoredLeafWork` over `AuthoringJob`, then the stroke works and `TileImport`.

## Interfaces to the second agent

Nothing needed from your files so far. I have not touched `📌️panels/🗿️artifact`, `🚪️io/🧿️image-hub`, `🎞️scene-projection` or the JSON snapshot schema and its twin in this work.

### From the tile-loading side (2026-12-24), for raster-build

**1. Edits on tiles that have not arrived must wait, not fail.** In `editor-session` (`image_states`) and the model:

| Call | Meaning |
| --- | --- |
| `demand_tiles(instance, vec![(child_id, [x, y, width, height])])` | read these first; an empty list withdraws the demand |
| `asset_region_arrived(&asset, [x, y, width, height]) -> bool` | every tile there is here (inline images: always) |

A tool that finds `false` states the demand, stays pending with the visible words "Waiting for parts of the image." / "Teile des Bildes werden noch erwartet.", retries after the next load pass, and withdraws the demand when it commits or is cancelled. It must still give up with the refusal if `asset_fault(&asset)` says `Damaged` there. Flattening, merging and export demand the whole image (`[0, 0, width, height]`) of every image they read and wait for `asset_pixels` to succeed. Note that `asset_region_arrived` speaks of the tiles; `asset_pixels` still refuses until the image is whole, so a tool that edits a part has to read it through `EditAuthor` and the blobs, not through `asset_pixels`.

**2. Fault notices.** No authoring code fails the law in r6 that does not also fail in `l1`.

## Backlog

- A streamed stroke without a canvas needs no live preview as long as progress is shown and the result appears on commit.

## Correction: waiting for tiles (2026-12-24)

A command never "demands tiles and stays pending": all commands of an instance, `loadImageTiles` included, share one queue, so the waiting command blocks the loader it waits for. **Commands fetch their own blobs.** `demand_tiles` is only for display order. This replaces the rule under "Interfaces to the second agent".

## Decided: import metadata (2026-12-24, after the remaining commands)

- Own crate `…-raster-asset-metadata` next to the model; the model only holds the field; tests in the new crate.
- Typed value, no free map: resolution (x, y, unit), source profile name, original bit depth, text entries (bounded in number and length), original file name. Orientation is applied to the pixels and not stored.
- No location or device data from EXIF (GPS, serial numbers); the type's docstring says so.
- The importer extracts it; export writes resolution and text entries back. Export colour profiles belong to `feature-export-profile-on-l1.patch`: only provide the name.
- All twins, SQLite and wire laws.

## Backlog (2026-12-24)

- Per-layer lanes for the command queue (`design-retained-undo-wake-2026-12-24.md`, part c): only after the tile switch has landed, and only if browser measurements show that one queue slows painting.
- Committing several queued strokes of one layer in one go: not offered by the queue, not planned. Smallest hook would be `ArtifactApp::absorb_typed_command(head: &mut Command, next: &Command) -> bool` (default `false`), asked before the head command mounts, for queued entries with the same verb, instance, actor and window. Absorbed entries must retire through the close ladder, and the head must publish one transaction per absorbed command so undo still takes back one stroke. Only worth it if browser measurements show the one-queue rate (1 / store delay) slows painting.

## Order for the rest (coordinator, 2026-12-24)

1. Metadata. 2. Every import path produces tiles through `editor-image-store`/`TileImport` (image-hub, composite-and-media, `image:in`, clipboard, file drop, other plugins handing over raster images), with a law against new inline constructors. 3. Mounted tests with blobs. 4. Certain findings of `review-r6-uncompiled-2026-12-24.md`. 5. `tiles-complete-on-l1.patch` anew. `🎞️scene-projection` and the changed-tiles message are with the second agent.

Before step 5: raster-colour is adding symmetry, pattern fill and quick mask in r6 (`raster-colour-features-r6.md` in the group notes folder). Their uncompiled work does not belong in `tiles-complete-on-l1.patch`: wait for their message, or leave out their files and hunks.

## From the tile-loading side (later, 2026-12-24): for raster-build

- A tile-backed asset now holds its arrived pixels as shared tiles. `asset_pixels` / `asset_carried` still work, but **put the whole image together on first use** (a copy of every tile, kept on the asset). Where only "is it here?" is asked, use `asset_arrived(asset)`; where tiles will do, `asset_tiled(asset)` (`TilePixels`).
  - To change: `🪄️image-store/🫴️whole/🦀️.rs` lines 50, 63, 109 (`asset_pixels(..).is_ok()` / `is_err()`). Please check `🪄️image-store/📚️document/🦀️.rs` for the same.
- New crate `…-raster-tile-delivery` (raster `Cargo.toml`, `📋️build-owners.json`; lock not written). `RasterTileAsset` dereferences to it, so `deliver`, `batches`, `damage`, `report` work as before.
- Changed by me in files near yours: `🖼️asset-pixels` (after your metadata edit, which is kept), `💡️inferences` (one line), `📌️panels/🔍️inspection` (one line, `asset_arrived`).
- Found while measuring: `editor-commands` `🧪️tests/🥣️companion` names a module `samples` that does not resolve, so the crate measure cannot read `…-command-tests`.
- Fixed a wrong oracle: `🪄️edit-author` TypeScript composited with sharp `blend: "source"`, which clears everything outside the patch; the fixture hash was of that blank picture, and the Rust law would have failed against it. Now `over`, hash `780ea8af…`.


Colour finished: symmetry and pattern fill are written (uncompiled) and go into l3 with the tiles; quick mask has no code. New workspace members: tile-cover, symmetry, pattern. So step 1 takes all of l1→r6.

l3, after the features (from raster-colour, final): (1) `raster-colour-after-0818.patch`, (2) `raster-colour-keys.patch` (last). When the pen lands, bind it to P; leave out `feature-view-rotation-keys-on-l1.patch`.

Rule for every feature (2026-12-24): no new dependency of the raster component on `semio_s_artifact_stdio_semio` or other foreign formats; PSD, OpenRaster and SVG export use the image, zip and svg crates directly. A closure law against an allow list of stdio crates guards it.

## l3: bounded compositor (after the features; notes-bounded-compositor-2026-12-24.md)

- `bounded-compositor-a-on-l3.patch`: apply, then raise the per-process ceiling from 1,536 to 2,560 MiB until eviction exists (PNGs count now); on machines reporting 4 GB or less keep 1,536. One constant, with the reason.
- `bounded-compositor-host-on-l1-tiles-host.patch`: with the surface-paint patches.
- `bounded-compositor-b-on-l3.patch` (Rust twin, unused): only if it builds.

## Backlog, first item after the first green build of l3

- Eviction (40 layers shown and exported within 512 MB), order as in the compositor notes.
- (3) `raster-colour-quick-mask-limits.patch` after (1) and (2); it adds a generic undo hook in the plugin framework: check it against the retained undo changes (`command_is_edit`, `command_withdrawn`, `withdraw_waiting`). Pen on P, not shift+P.
- (4) `raster-colour-quick-mask-steps.patch` after (1)-(3). When pen and view rotation are in, check keys against `shortcut-overview-raster-2026-12-24.md` (pen P, rotate view R).

## Blob pin collection (after the reserved-job fix; coordinator 2026-12-24)

A blob is kept while a document history (undo included) refers to it or an edit in progress has pinned it; everything else is collected in small steps in idle time, never while a document using it is opening. Several tabs must not collect each other's blobs (Web Locks or a lease). Storage full: visible message, what can be deleted, no silent loss; `navigator.storage.persist` at the first real edit. Tests with counters, including two tabs.
- (5) `raster-colour-quick-mask-announce-merge.patch` after the quick-mask steps; (6) `keybinding-label-on-l3.patch` (framework, directly on l3) and then `raster-colour-binding-labels.patch` (needs it to build). After all: regenerate the hand-edited TS manifest type; refresh the Cargo lock.

## Tile blobs: guest to IndexedDB and back

Checked 2026-12-24 in l3. **The suspected browser hang of import/paste/copy (and `effects` missing from `job-step-call`) is not there.** Line numbers are l3 on that day.

Short names: `P/` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`, `H/` = `…/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/`, `R/` = `✏️s/🔌️plugins/🖨️raster/…/✳️any/✏️editor/`.

### Why there is no hang
- Import and copy/cut/paste are **mounted typed operations**, not spawned jobs: `P/🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs:459` (Worker stage), `:478` `dispatch_import_media`; `P/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs:112` (clipboard). Reactor turns step them.
- `framework.reserved.tool` is spawned only for the other reserved verbs (`reserved-routes/🦀️.rs:134`). Its job (`P/⚛️reactor/💼️jobs/🏛️reserved/🦀️.rs`) copies its input to its output and cannot ask the host for anything. Plugins cannot replace it. So `commitReservedToolJobWhileSerialized` (`H/🚚️handle-turn-drive/🟦️.ts:335`) never waits on a blob, and its `running` answers are slices of work, not waits.

### Store before emit
1. Cut, then one blob per step: `R/🪄️image-store/🦀️.rs` (~110-122, `BlobOrder::Write`); document-wide `R/🪄️image-store/📚️document/🦀️.rs:157`; surface tiles `R/🫙️image-tiles/⚙️job/🦀️.rs:145`. The asset row is answered (`ImageStoreStep::Done`) only after the last write was acknowledged.
2. `BlobTransfer::send` puts `Effect::BlobWrite` into the request registry (`P/🌐host/🫙️blob-port/🦀️.rs`); the work parks (`P/🌐host/⏰️wake/🦀️.rs`).
3. The same turn drains it: `P/⚛️reactor/🔄️turn/🔦️more-work-sources-and-tracing/🦀️.rs:155`.
4. Browser host: `routeHostEffects` (`H/🚚️handle-turn-drive/🟦️.ts:417`) → `createGuestBlobServer` (`H/🧩️module-loader/🟦️.ts:415`) → `answerGuestBlob` (`H/🛰️runtime-singletons/guest-blob-effect.ts:26`) → `store.pin` (`:37`), strict IndexedDB transaction in `semio-blob-cache` (`🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts:186`). The address is answered after the pin resolved.
5. Completion: `completed` event on the command lane (`H/🧩️module-loader/🟦️.ts:383`); the reply wakes the parked work.
- wgpu web: `🧊️wgpu/🐚️plugin-bridge/🫙️guest-blobs/🟦️.ts` (every turn, `🧵️shard-and-actor-calls/🟦️.ts:171`). wgpu native: `serve_guest_blob` (`🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🛰️background-settle/🦀️.rs:84`) and `settle_guest_blobs` (`🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/🦀️.rs`).

### Load after open or reload
`R/🖥️app/🦀️.rs:249` `pending_effects` → `R/🫙️image-tiles/🔔️trigger/🦀️.rs` `load_effect` (once per revision, retries with backoff) → load command → `R/🫙️image-tiles/⚙️job/🦀️.rs:155`/`:178` (`BlobOrder::Load`) → same path as above → `store.get` (`guest-blob-effect.ts:31`).

### Static site
- A blob the browser lacks: `store.get` → `/semio-blob/<hash>` → refused at once (`fetchWantedBlobBytes` skips the hub channel when `staticSiteV1()`).
- Document rows **do** persist there, per the site tooling of this ticket (read, not re-run): `site/routes.js:41` answers `/semio-backbone` from IndexedDB `semio-static-store` (`:7`), `:94` `/semio-blob`. Only with `S_DATA_DIR=/semio` in the build; without it a reload loses the document (`site-plan-2026-12-24.md`). Guest tile blobs live in the other database, `semio-blob-cache`.

### Reserved jobs: state after this pass
No production behaviour changed. New: `H/🧪️tests/🫙️browser-host-harness/🟦️.ts` (real turn pump, job driver, command lane and blob server over a fake actor; blobs answered only through the effect path) and `H/🧪️tests/🫙️guest-blob-turns/🟦️.ts` (4 pass; all 4 fail with the blob server switched off). `createGuestBlobServer` is now exported.

### Open
- **Latent host deadlock** (shown with the fake actor, not seen with a real guest): while a command is not `command-complete`, `runQueuedTurn` holds the lane and routes effects only afterwards, so a command that waits for a blob reply never gets it. Real guest trigger I know of: all 64 typed-operation slots busy (`hold_command`, `ARTIFACT_LIVE_OUTPUT_SLOTS`) with blob-parked operations.
- A plugin's own spawned job (`BoundedJob`) that asked the host for something would never be drained (`job-step-call` carries no effects). None does today (read: layout, fem, draw).
- **Guest blob pins are never collected**: nothing in production calls `collect`, and nothing acknowledges the `guest:<plugin>` holder, so they grow without bound.
- Rust tests that answer `REGISTRY` themselves skip the reactor's drain and parking. No Rust harness was built (no guest change, no compiler allowed).
- Other plugins with the suspected pattern (reserved job waiting on an effect): **none**. Plugins with reserved works (grep of `ArtifactReservedWork` / `build_reserved_tool_job`, all run as mounted typed operations, so unaffected): animate, cad, draw, gis, layout, norm, procedural, process, puzzle, raster, sequence, stdio. Only raster asks for blobs.

## Backlog after the first green build of l3 (coordinator 2026-12-24)

- Import limit of 16 MiB is too low for PSD (50 to 500 MB is ordinary): read the file in slices, never whole in memory.
- Show the content fill's intermediate pictures.

After the lib splits (from content): apply `mounted-tests-split-on-l3.patch` (if l3 moved: `python3 -I <ticket>/mounted-tests-split.py /private/tmp/l3 <ticket>/mounted-tests-split-on-l3.patch`); it contains the reopen crate and the probe, do not apply those separately (notes-mounted-tests-split-2026-12-24.md). l3 also got queued_strokes, changed-tiles, stored-references and a larger sweep fixture in the mounted crate: check they end up in one of the new crates.

- Native memory maximum: a natively hosted guest refuses pictures above 256 MiB (finding 7 of review-l3; backlog, the website is not affected).

## lopdf taken out of l3 (coordinator 2026-12-24)

restore on landing: the lopdf dev-dependency, its tests and lock entry stay as in live; at landing this manifest is taken from live, not from l3; the independent PDF export check did NOT run here. Removed lines: `l3-lopdf-restore-on-landing.patch` (apply with `patch -p1` in l3 to restore them).

## Content rebase in l3

`l3-long-operation-rebase.patch` and `l3-type-errors.patch` are in (uncompiled). The old law `an_undo_between_long_turns_holds_and_the_outdated_import_publishes_nothing` (import-turns) was removed: the rebase changes that behaviour, and `an_undo_during_an_import_keeps_the_photo` (import-rebase) states the new one.

## Landing note from content (2026-12-24)

Live got the real mounts at 15:42/15:46 (ShellHost, core, shell-uri-documents). `lost-mounts-on-l3.patch` is only a stopgap: at landing take live's versions of those files and merge l3's changes into them; never overwrite them with l3's.

## l3 site delete (coordinator, 2026-12-24)

With l3's site (not version 2): restore DELETE in `site/routes.js` as a real removal of document, images and meta row; no tombstone, no 410 (one tab at a time, fixed ids stay reusable). Then l3's catalogue may call it instead of removing the rows itself.
