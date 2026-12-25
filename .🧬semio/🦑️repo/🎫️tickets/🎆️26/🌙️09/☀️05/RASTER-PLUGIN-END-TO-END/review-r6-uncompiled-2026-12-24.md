# 🔎️ Review of uncompiled `r6` (2026-12-24)

Read-only on `/private/tmp/r6` and `/private/tmp/l1`; nothing was built. State read between about 07:15 and 07:48. `raster-build` was still writing (import metadata: `asset-metadata`, image store, serializers, geometry, flatten, clipboard, reserved import), so line numbers there may have moved and those callers are only partly reviewed.

Paths: `E` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`, `S` = `…/✳️any/🧬️schema`, `F` = `🧰️framework`.

**Certain** = read in the source. **Suspected** = depends on something a compiler or a run has to show.

## Compile errors: production (certain)

1. **Duplicate modules in the pixel mutations crate.** `S/🧬️mutations/🖌️pixels/🦀️.rs:29` and `:43` both declare `pub mod erase_similar`, `:31` and `:45` both declare `pub mod change_layer_style` (merge duplicate; `l1` has each once). E0428, and every crate above it stops.
   Fix: delete lines 42–45 (the second `#[path]` + `mod` pair of both).

## Compile errors: test builds (certain)

2. **Command tests mount a moved file.** `E/🎮️commands/🧪️tests/🥣️companion/🦀️.rs:18` mounts `../../🖌️paint-stroke/🧵️work/📍️samples/🦀️.rs`, which now lives in `E/🪄️stroke-works/📍️samples` and is tested there.
   Fix: delete the whole `mod stroke_samples` block (lines 14–25, with its `#[path = "."]`).
3. **Export tests miss a dev-dependency.** `E/🧪️tests/🔬️unit/🧰️context/🦀️.rs:104` uses `semio_framework_hash` (new in r6); `E/📤️export/🧪️tests/🥣️companion/📦️packages/🦀️rust/Cargo.toml` does not declare it. The other companions that mount this file do.
   Fix: add `semio-framework-hash = { workspace = true }` to that manifest.
4. **Editor lib-test, two errors (both already on `l1`).** `E/🖥️app/🦀️.rs:637` uses `#[semio_framework_async_macros::async_test]`, but `E/📦️packages/🦀️rust/Cargo.toml` has no such dev-dependency; `:639` names `crate::editor::raster::create_raster_app`, and the crate has no `editor` module (the function is `create_raster_app` of the assembly crate, re-exported at the root).
   Fix: add the dev-dependency and write `crate::create_raster_app`.
5. **`RasterNativeAsset` literal lacks fields.** `S/../🚪️io/📝️text/📸️snapshot/📦️record/🪄️paged-transform/🧪️tests/🦀️.rs:33` sets `key`, `child`, `image`; the struct (`…/📦️record/🦀️.rs:30`) also has `tiles` and `metadata`.
   Fix: add `tiles: None, metadata: None`.
6. **Materialize stored test lacks `pen`.** `F/🔨️modules/🔲️pixels/🪄️materialize/🧪️tests/📼️stored/🦀️.rs:10` (`PixelBrush`) and `:29` (`PixelAlphaBrush`). Mounted by `📼️stored/🦀️.rs:406`.
   Fix: `pen: None` in both.
7. **Store publication test lacks `sent_maximum` (already on `l1`).** `F/🛍️products/💻️os/🔨️modules/🏪️store/📬️one-item-owners/📥️lifted/📬️publication/🦀️.rs:1026`, `ArtifactStoreBatchPublication` literal.
   Fix: `sent_maximum: None`.
8. **Backbone binding test lacks `edit_limits`.** `F/🛍️products/💻️os/🔨️modules/🔌️plugin/📡️backbone/🔗️binding/🧪️tests/🔬️unit-standalone/🦀️.rs:78`, `DocumentBackboneBindingCommandV1` literal (field new in r6, `🔗️binding/🦀️.rs:42`).
   Fix: derive it from the fixture as `decode` does, `None` for retire.

## Before the first build

9. **Both Cargo locks are stale (certain).** None of the six new crates, `raster-asset-metadata` or `semio-plugin-instance-render-work` is in the raster or the root `Cargo.lock`. A `--locked` build fails at once. Run the offline workspace update for both, as the merge notes say.

## Compile errors: suspected

10. **Native wgpu program bridge (same text on `l1`, outside the raster work).** `F/…/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🦀️.rs:757` builds `OperationPublication` without `operation`; the mounted struct (`📡️js-calls-and-operation-publications/🦀️.rs:228`) has it, and `PublishedOperation` (`🧳️wasm-program-exchange/🦀️.rs:408`) does not. Check whether this target is built at all; if so, carry the operation id through `PublishedOperation`. `📡️operation-publications/🦀️.rs` next to it declares a second struct and is not mounted.

## Logic

11. **A failed or cancelled stroke commit loses the stroke and leaves it painted on screen (certain).** `E/🪄️stroke-works/🦀️.rs`: the window state that closes the stroke is prepared at stage 14 and published only with the successful emission at stage 18 (`:243`). If `StrokeCommit::step` faults (blob refused, address mismatch, `asset.pending`) or undo cancels it, the window transient keeps the open `stroke`; the hosts go on drawing it; the next press replaces it without a word. The design note names the cancel half (item 3, held preview), not the failure half.
    Fix: retry a refused blob transfer a bounded number of times; on the final failure or cancel, publish the window state with `stroke: None, closed: Some(gesture)` together with the fault notice, or keep the draft and offer a retry. Either needs the framework to accept an ephemeral on a failed or cancelled command.
12. **Undo can be swallowed by a command the user did not give (suspected).** `E/🖥️app/🦀️.rs:414` turns every `BaseMoved` into `paintStroke{phase:"refresh"}`, which now does nothing (`stroke-works` `dispatch` answers an empty emission). `paintStroke` is a `Mutation` verb, so while it is queued or mounted, `cancel_newest_pending_command` (`F/…/🧵️instance/👷️jobs/📥️staging/⏳️operation-progress/🦀️.rs:117`) picks it: undo cancels the no-op, the last edit stays and redo is withdrawn. The abort events of the same hook and stream ticks behave alike (design item 6). To confirm: that host-event commands carry the local actor and instance.
    Fix: remove the `BaseMoved` arm and the `refresh` phase (see 16), and leave host-event and `stream` dispatches out of `document_commands`.
13. **A long commit is now exposed to any other publication (suspected).** Authoring spans many host round trips; publication rejects a moved document root (design, lanes, point 4). A collaborator's edit in between ends the stroke or fill as `interactive-job.stale`; with 11 the stroke is gone.
    Fix: on stale, plan and author again on the new root (bounded), which is safe because `PlannedEdit` carries no pixels.
   **Result (2026-12-24, on r6): refuted for commands that carry a press, open for those without one.** A rejected publication leaves the operation unpublished, the press ledger lists the press as `failed`, and the host sends the whole stroke again (`ATTEMPTS = 2`), which plans and authors on the new root; a second rejection lists it as `refused` with the fault. No second mechanism was added. A command without a press (a filter or resize from a panel, a keyboard stamp) still ends with `interactive-job.stale` and its message, nothing left on screen.

14. **Refusals lose their cause (certain).** `E/🪄️authoring/🧵️transfer/🦀️.rs:101`: a refused **write** is reported as `raster.tiles.missing` and the host's `Fault` is dropped (same pattern in `🪄️image-store/🫴️whole/🦀️.rs:79`; the store job says `raster.import.store` but also drops the fault). `:62` maps every `MaterializeError` to `raster.authoring.failed`.
    Fix: a separate notice for a refused store, the host fault as cause, and the error kind as a fault parameter.
   **Result (2026-12-24): fixed.** A refused store is `raster.tiles.store-refused` (EN/DE) with the host fault as `cause`; a refused load keeps `raster.tiles.missing` with `cause`; `raster.authoring.failed` carries `kind`; the image store job and the whole-image load keep their codes and now carry `cause`. A request is asked 3 times before its refusal ends the job.

15. **A blob request that never fits the grant spins silently (suspected).** `F/…/🌐host/🫙️blob-port/🦀️.rs:88-90` answers `Ok(false)` without saying why; `AuthoringJob` then answers `Advanced` with no work done. Neither `AuthoredLeafWork::work_demands` (default) nor stroke stage 31 quotes the send's capacity and release bytes (up to one tile). If the actor grant is smaller, the command ends as stalled.
    Fix: give `BlobTransfer` a `send_demand` and return it from `work_demands`; check the number against the real grant.
   **Result (2026-12-24): fixed, grant size not measured.** `BlobTransfer::send_demand` is quoted by `AuthoringJob`, returned by the stroke work and by `AuthoredLeafWork`, so a demand above the whole grant ends with `interactive-job.command-work-funding` instead of spinning. The grants in the plugin sources seen are at least 1 MiB against at most one 256 KiB tile; the live actor grant was not measured.

Checked and found sound: no mutation leaves `Authoring` before every made blob is stored; witnesses pair one to one with their intents and base; mask tiles are stored with the others; split stroke parts keep order and measure against the value before the first; `TileImport` cuts rows from the bottom correctly; undo redo-withdrawal is reset by the next recorded command; `Fault::from("raster.…")` strings are localized through the carrier-code rule; no crate cycle, no missing workspace dependency or member among the raster crates; no comments inside definitions in the new crates.

## Rules and leftovers

16. **Dead live-preview path (certain).** `E/🎭️modes/✏️edit/🪟️windows/🖼️composite/🫧️transient/🦀️.rs`: `RasterStrokePreview` (`:31`), `preview` (`:67`) and `cached_stroke_preview` (`:138`) can only be `None` now; `E/🖥️app/🦀️.rs` still reads it, and `BaseMoved`/`refresh` exist only for it. Remove them, or rebuild the preview on resident tiles (plan, open decision 1).
17. **Old inline form still present (certain).** `E/🎮️commands/🖌️paint-stroke/🦀️.rs`: `paint_stroke_leaf`, `RasterPaintTool`, its statechart, `handle_in_window` and `raster_tool_commit` are used by tests only; production runs `PaintStrokeWork`'s own state logic, so the tests prove the wrong implementation. In the host crate `RasterPixelSourceWork` has no user and `RasterOneItemApply` only tests. Move the laws onto `PaintStrokeWork` and delete.
18. **Folders without their node (certain).** `E/🎮️commands/🖼️pixel-edit` holds only fixtures that four tests of other nodes include; `E/🎮️commands/🖌️paint-stroke/🧵️work` only a TypeScript test. Move them to `pixel-works` and `stroke-works`.
19. **Default language (certain).** `E/🪄️pixel-works/🦀️.rs:71`: `map_or("en", …)`. Refuse without a view state, or answer the refusal with both languages.
20. **Limits (certain, measured on the mounted files).** No new crate is near a limit. Tight: `…-raster-model` lib-test 3,981 of 4,000 lines; `…-editor` lib-test 260,697 of 262,144 bytes; `editor-commands-2` 32 of 32 files. `semio-plugin-reactor-turn` lib-test is over (282,032 bytes; already over before).

## Status (2026-12-24, on uncompiled r6; nothing built)

| # | Status | Note |
| --- | --- | --- |
| 1 | done | duplicate modules removed |
| 2 | done | `mod stroke_samples` removed; no `samples` mount left outside `stroke-works` |
| 3 | done | dev-dependency added |
| 4 | done | dev-dependency added, `crate::create_raster_app` |
| 5 | done | `tiles`, `metadata` |
| 6 | done | `pen: None` |
| 7 | done | `sent_maximum: None` |
| 8 | done | `edit_limits` from the fixture row, `None` for retire |
| 9 | open | left for later (locks) |
| 10 | open | outside raster, not fixed. `OperationPublication` / `PublishedOperation`: last worked on in ticket `26/09/05/RASTER-PLUGIN-END-TO-END` (`notes-native-progress-cancel-2026-12-23.md`, which also records an unpublished half on g1-m14); the publication lane comes from ticket `26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING`, packet W2-C wave 9 |
| 11 | done | retries in the authoring job; a stroke that still fails is held in the guest with its planned parts (`stroke-works/held`), named nowhere so both canvases keep it, told by a notice and listed in the Layers and Properties panels with Try again / Discard. Undo cancels a running try (hook `command_withdrawn`) or discards the newest waiting stroke (hook `withdraw_waiting`). No failed-command ephemeral was needed. `held-strokes-kept-on-l1-split.patch` not applied; its rule is met: a refusal is told by the guest |
| 12 | done | `BaseMoved` dispatches nothing, `refresh` removed, host-event and `command_is_edit == false` operations are quiet for undo |
| 13 | refuted / open | see under the finding |
| 14 | done | see under the finding |
| 15 | done | see under the finding |
| 16 | open in part | the app no longer reads a stroke preview and `refresh` is gone. `RasterStrokePreview`, the `preview` field and `cached_stroke_preview` stay because `preview_alias_preserves_original_snapshot_until_its_last_lease_closes` tests them; removing them means deleting that test, which needs the user's yes |
| 17 | done for paint; refuted for the host crate | leaf laws run on `session_leaf` / `stroke_refusal` / `StrokeColumns`, tool laws on the mounted work; the second implementation is deleted. `RasterPixelSourceWork` is used by `select-pixels`, `RasterOneItemApply` by `store-preparation/replay` |
| 18 | done | fixtures under `pixel-works/tests`, chunked-strokes test under `stroke-works/tests` |
| 19 | done | a resize without a view state is refused (`raster-window-view-required`) |
| 20 | done (measured by a mount walk, not the repo check) | editor lib-test 259,810 of 262,144 bytes; `reactor-turn` not touched |

Limits of 11: held strokes are local and gone on a guest restart; at most 8 per instance, a further failure refuses its stroke with the fault; only a later committed pixel command (not a layer edit) makes undo mean that edit instead of the waiting stroke.

# Second round

State read 08:09–08:21 on `r6`, read-only, nothing built. Quick mask, symmetry and pattern fill are left out. Same short names; `H` = `…/🖨️raster/🔨️modules/🏠️host/🧰️owned`.

Corrections from the first round: 1–8 pass the same mechanical checks again (duplicate items, mounts, manifests, struct literals). My finding 17 was wrong about the host crate: `RasterPixelSourceWork` is used by `select-pixels` (I had read a truncated list). 9 (locks) is still open: neither lock names the new crates.

## Compile error (certain)

21. **`preview` was removed from the struct, not from its one builder.** `E/🪄️stroke-works/🦀️.rs:168` still writes `RasterStrokeToolState{…,preview:None}`; `E/🎭️modes/✏️edit/🪟️windows/🖼️composite/🫧️transient/🦀️.rs` (changed 08:10) has no such field any more. E0560, production.
    Fix: delete `,preview:None`.

## Logic

22. **Store-on-open can never publish (certain).** `E/🔌️app-assembly/🦀️.rs:279` declares `storeImageTiles` as `ActionKind::View`; `StoreDocumentWork` emits `SetLayerImage` mutations. Publication calls `require_operation_emitting_kind` for any emission with artifact mutations (`F/…/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs:438`), which refuses View and Shell (`…/🧵️instance/📄️docs/📥️staging/📨️dispatch/🦀️.rs:92-95`): "View-kind command 'storeImageTiles' must not emit operations". The work has already called `store_succeeded`, and `store_effect` asks once per revision, so nothing tries again. Every imported or codec-made document stays inline, and every pixel edit on those layers is refused.
    Fix: declare it `ActionKind::Mutation` **and** answer `false` for it in `command_is_edit`. Without the second half undo cancels the conversion (finding 12 again), and it is never restarted. Add a mounted test that opens an inline document and reads the published revision.
23. **The refutation of 13 holds for one intervening publication only.**
    - The React shell already reruns **any** command that ends `interactive-job.stale`, up to 8 times (`F/…/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts:147-240`). So panel commands without a press do not end stale there (certain). The wgpu shell has no such rerun.
    - The press ledger allows `ATTEMPTS = 2`, the shell 8. After the second rejection the ledger publishes `refused`, the canvas drops the preview and says the stroke is lost, while the shell reruns it and may still paint it (suspected, needs a render in between).
    - **Order (certain by design).** A rerun or re-sent stroke is applied after strokes the person drew later, so overlapping paint and eraser strokes composite in the wrong order.
    - The canvas re-send gives up if the session style changed, the stroke exceeds `STROKE_POINT_CAP`, or the canvas was remounted.
    Fix: let the guest do the retry (keep the planned parts, plan again on the new root before the next queued command starts), which keeps order and needs neither host mechanism for strokes.
24. **A failed retry of a held stroke becomes an automatic re-send (certain by reading).** A `retry` command is not "named", so `PressedWork::record` notes nothing. Admission has already reopened the press. If stage 33 ends with `?` (`stroke_refusal` `E/🪄️stroke-works/🦀️.rs:283`, `StrokeCommit::new` `:284`) or the publication is rejected, the ledger lists the press `failed`, and the canvas re-sends the whole stroke by itself. For a deliberate refusal (layer now locked) that re-send is refused, the canvas says "lost" and drops it, while the panels still list it with "Try again".
    Fix: on every error of the retry path call `ledger.hold` again (route stage 33 through `keep_held`, or name `retry` for the ledger).

### Verdicts on 11 and 12

- **11: solved for what it described.** A refused or failed blob transfer holds the stroke; React keeps the preview because a guest that names presses disables the expiry timers; a guest restart is told as lost; undo and Cancel discard on purpose. What still loses a stroke, always with a notice: refusals outside stage 31 (`check_target`, `StrokeCommit::new`, value errors, a rejected publication twice). Undo on a waiting stroke discards it for good, also after a later layer edit, when the person means that edit (raster-build states this).
- **12: solved.** `BaseMoved` dispatches nothing; host events, `stream` and `abort` are marked quiet at `⌨️typed-command/🦀️.rs:80` and skipped by `document_commands`. Finding 22's fix must join that list.

## New parts and the callers read this time

Read without a data finding: `TilePixels`/`diff_tiles`/`Overview`, the delta load (`Delta` reads only changed tiles and falls back to a full decode), `changed-tiles` history, `TileDelivery`, `DocumentImageStoreJob` (publishes only after every blob), `image_conversions`/`SetLayerImage::converts` (a second or late conversion is a warned no-op; undo restates the stored image, so the conversion costs one undo step that shows nothing), geometry, transform-selection, resize, flatten, paste and reserved import (rows are built only from a stored `AddLayerAsset`; an existing key is a warned no-op), asset metadata stored form and its snapshot, mutation, SQLite carriers.

Two small ones (certain): two assets with the same pixels share one key, so the second import's metadata is dropped silently (`add-layer-asset` diff answers no-op); `read.rs` does not clamp a TIFF bit depth to 1..=32 while `from_line` requires it, so such a file would be refused as a metadata invariant instead of imported without the depth.

## wasm32

25. **No `usize` overflow found.** One image is at most 67,108,864 pixels, so every per-image product is at most 2^28 bytes and fits `u32` too; the largest constant contract is 2^30; sums over a document either saturate (`held_bytes`, `admit_exchange`) or are per image.
26. **The limit is memory, not arithmetic (suspected, not measured).**
    - `asset_pixels` on a tiled asset assembles the whole image and keeps it in a `OnceLock` for the life of the asset (`S/🧩️tile-delivery/🦀️.rs` `whole`), so the image is held twice from then on. Export, flatten, resize, transform, select-opaque and the filter draft preview (inside a render) do this.
    - The compositor reserves `count*4` for **every** layer at once (`S/../🚪️io/🧩️composite-and-media/🦀️.rs:51`) beside those copies: 8 layers of 4000×4000 are about 1 GB, about 30 exceed the 4 GB of wasm32. An allocation failure aborts the guest, and held strokes go with it.
    - Resize keeps the read copy, the source window and the output at once; an authoring target keeps all made tiles (up to 256 MiB) until they are stored.
    Fix: give the assembled copy back after use (a `Weak` or an explicit release), composite from tiles, and refuse with a notice above a measured budget.

## Status of the second round (2026-12-24, on uncompiled l3; nothing built)

| # | Status | Note |
| --- | --- | --- |
| 11 (rest) | done | refusals at the target check (commit and single strokes), at `StrokeCommit::new`, on every retry path and after the last rejected publication keep the planned stroke for Try again. Still refused: a stroke whose tool or colour cannot make a draft, a value error before planning, and a ninth held stroke |
| 21 | done | `preview:None` removed |
| 22 | done | `storeImageTiles` is `Mutation`, `command_is_edit` false; mounted law `🫙️stored-on-open` (open inline, store, stroke, undo). Not run |
| 23 | done, one limit of design | The press ledger's order on a layer is the sequence (assigned when first noted, kept by later runs). A stroke behind a failed, re-sent or held one is held (`raster.paint.behind-waiting`), and the guest sends it again after the earlier one is saved. The shell no longer reruns a press-named command; the limit is `pressAttempts` in `✍️gesture/📮️resend/🧫️fixtures`, asserted by the ledger and the React resends. Limits: fills, gradients and filters are not held behind a stroke; after an earlier stroke is discarded or refused for good, the ones behind wait for Try again |
| 24 | done | every refusal of a retry holds again (`park`/`hold`), so panel and canvas show the same held stroke and nothing is re-sent by itself |
| 25 | no action | finding states no defect |
| 26 | not touched | other agent |

Hub waits (static website): nothing added here waits for a hub. One existing place does: a blob missing from the browser store (`🫧️blob-transfer/🙋️want`, `fetchWantedBlobBytes`) asks the dev route and then the hub over a channel, up to 8 s each, also in a static-site build. Not changed.
