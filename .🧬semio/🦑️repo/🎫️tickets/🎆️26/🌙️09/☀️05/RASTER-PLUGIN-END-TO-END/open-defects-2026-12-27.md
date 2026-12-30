# Open Raster defects, read-only audit, 2026-12-27

Scope: the defects recorded in the ticket from real browser use (site-acceptance-6193/6194/6195, flatten-merge-history-audit, import-cancel-review, retained-fallback-audit, open-drawing-work, rapid-tool-switch-gate-analysis, backlog-current-source-review, opacity-release-gate), checked against the current source.

Method and limits:
- Browser results are quoted from the notes. Nothing was run, built or reproduced in this audit.
- "Live" means the current source under `✏️s/🔌️plugins/🖨️raster` and `🧰️framework`. Paths below are relative to `/Users/ueli/Documents/semio`.
- Patch status was scored by reading each `.patch` in the ticket. For every patch, each added line (20+ characters) was searched for in the live file its header names, and each removed line was searched for too. APPLIED means all added lines are present and no removed line remains. ABSENT means none of the added lines are present. PARTIAL is anything between. This is inference from substring presence, not a compile or test result.
- Items marked "undeterminable" need a run to settle.

Status key: OPEN = change absent or not in live source. FIX-PRESENT = fix is in live source by reading, not verified in a browser. UNDETERMINED = needs a run.

---

## Data loss

### D1. Flatten Image on a 4 MP photo loses the document. OPEN
- Symptom (6195, 2 of 2): `flattenLayers refused: completion-unconfirmed`. The next PNG export traps (wasm `unreachable`). The document never opens again; every reload ends in "This plugin stopped". The first run gave `original-turn.native-return-refused: authority (invalid-value)`, and Export Document from there was 573 bytes.
- Numbers: 4 MP JPEG (4000×3000, scaled to 2364×1773 on import); flatten fails 2 of 2.
- Live source: the flatten and merge contract uses 1024 work units per step. `🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-commands/🦀️.rs:58` and `…/✏️editor/🖥️app/🦀️.rs:113`. The flatten schema also has `maximumSelectedLayerNodes: 1024` in `…/🎮️commands/🥞️flatten-layers/🧬️schema/🔣️.json`.
- Patch: `bake-turn-work-on-l2n.patch` is ABSENT (+0/8 added lines, 5/5 removed lines still present). It would set `RASTER_PIXEL_TURN_WORK_UNITS = 1<<16` in place of 1024 and the `65536` values in the schema.
- Cause: not established. The flatten audit says the patch addresses throughput, and that no evidence ties the 1024 limit to the custody fault. Inference: the document-loss path is custody or publication, not the work budget.
- Regression tests named by the audit exist in the live tree: `flatten_retained_publication_restores_the_original_stack_through_history`, `merge_down_retained_publication_keeps_other_layers_and_round_trips_history` and `flatten_nonconstant_pixels_survive_archive_and_history`, all in `🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🏔️mounted-boot-laws/🦀️.rs`. They have not run (audit: pending native verification), and they use a small fixture, so they do not cover this 6195 case.
- Fix: no patch targets the cause. Reproduce on a current build with the large document, then fix the custody path. The throughput patch is `bake-turn-work-on-l2n.patch`, applied to `retained-commands/🦀️.rs:58`, `app/🦀️.rs:113` and the flatten schema.

### D2. Fast input: strokes never reach History. OPEN
- Symptom (6194): in a fast run without pauses, several pencil and brush strokes never reached History. 6193 saw three `refused: completion-unconfirmed` (one undo, two transformSelection).
- Live: the `completion-unconfirmed` refusal string is in `🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📮️requests/🟦️.ts`. No patch targets it.
- Related patches (all PARTIAL or ABSENT, see table below): `input-order-on-l2n.patch` (+1/41), `queued-input-waits-on-l2n.patch` (+2/37), `tool-keys-everywhere-on-l2n.patch` (+2/31), `dropped-stroke-notices-on-l2n.patch` (ABSENT, +0/13).
- Fix: no complete patch. Start with the queued-input and input-order patches, then add a terminal result per gesture (the rapid-tool-switch note says this is missing).

### D3. Undo across a reload: first ⌘Z has no effect. UNDETERMINED
- Symptom: 6193 and 6194 both saw the first one or two ⌘Z after a reload do nothing visible. 6193 saw the second ⌘Z revert the bucket fill.
- No patch in the ticket covers this. Cause not found in the audit notes.

---

## Crashes and traps

### C1. Merge Down on a 4 MP photo kills the plugin (wasm `unreachable`). OPEN
- Symptom (6195): `mergeDown refused: completion-unconfirmed`. Inspection goes empty. `raster (raster#1): shard 0 worker fault [handler/turn]: wasm trap: wasm unreachable instruction executed`. Whether the document reopens was not checked.
- Live: `mergeDown` command `…/✏️editor/🔌️app-assembly/🦀️.rs:173-175`, action bridge `…/🔁️action-bridge/🦀️.rs:176`, contract at `retained-commands/🦀️.rs:58` (1024 units per step, see D1).
- Patch: `bake-turn-work-on-l2n.patch` ABSENT, as for D1. Nothing else targets the merge trap.
- Fix: as D1. No patch for the trap itself.

### C2. Intermittent "step demand exceeds what the finite stock can ever supply" trap on 4 MP into a document with an image. OPEN
- Symptom (6194): 4 MP into an empty document traps 1 in 3 with `WorkLimit: original close demand exceeds the remaining Source grant`. 4 MP into a document holding a 700×700 image fails 2 of 2 with `OwnershipLimit: step demand exceeds what the finite stock can ever supply`. A second 4 MP import stays stuck 196 s ("has not answered importPngFile"). A 4000×3000 PNG of 10 MB traps after 14 s with `OwnershipLimit`.
- Live: the OwnershipLimit text is at `🧰️framework/🔨️modules/🧵️job/⏱️context/📒️ledger/🦀️.rs:252`, guarded by `RetainedWorkBudget::can_enter` at line 246. The WorkLimit close text comes from `🧰️framework/🔨️modules/🧵️job/♻️retirement/🎟️context/🦀️.rs:14` and `:42` (`retained_clone_grant_admits`).
- Patches: `memory-1gib-archive-128-on-l2n.patch` ABSENT (+0/45, 22/41 removed still present). `raster-close-copy-grant-on-l2n.patch` ABSENT (+0/5, 1/1 removed still present). `grant-law-follows-1gib-on-l2n.patch` ABSENT. `image-limits-four-megapixels-on-l2n.patch` ABSENT (+0/46).
- Inference: the live grant or budget is the 1 GiB-or-less stock the patches would raise, so the traps follow from it. Not run.
- Fix: apply `memory-1gib-archive-128-on-l2n.patch`, then `raster-close-copy-grant-on-l2n.patch`, then `image-limits-four-megapixels-on-l2n.patch`. Re-run the 6194 cases.

### C3. Second 4 MP import stalls ("has not answered importPngFile"). OPEN
- Symptom: stuck 196 s, then the "Cancel command" traps.
- Patch: `progress-refresh-pacing-on-l2n.patch` PARTIAL (+1/106). No patch targets the stall.

### C4. Retained surface render fault in the Inspection panel while Colour balance is selected. OPEN
- Symptom (6194): one `retained surface render fault`.
- Live: `console.error` at `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🖼️surface-refresh/🟦️.ts:294`.
- Patch: `surface-engine-fix-on-l2n.patch` ABSENT (+0/8).

### C5. Silent cancel of an import leaves the next import doing nothing. FIX-PRESENT (by reading), UNVERIFIED
- Symptom: 6194 (3 of 3) and 6195: after a cancel as soon as Cancel appears, the next import does nothing, with no message, until reload.
- Live framework fix: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📥️original-media/📥️natural-source.rs:291-301`. `cancel` now calls `self.terminal_receipt(cx)` and returns Accepted only after `terminal_receipt_sent` is set (line 160), otherwise Pending. This is the change the import-cancel review describes.
- Not verified: `prepare_file_action` clearing the old source on `settled()` was not located in the live tree. The review's native test `cancel_during_staging_reaches_the_terminal_receipt` timed out and has not been confirmed. The browser band was never seen (see P6), so the next import's silence may come from the UI, not the guest. UNDETERMINED for the UI half.
- Patch: `import-cancel-every-stage-law-on-0533.patch` PARTIAL (+21/37; the test law is partly present).

### C6. Cancel refused: "operation cancellation authority does not match". FIX-PRESENT (by reading), UNVERIFIED
- Symptom: 6193 and 6195. A cancel after the import has run to the late stage is refused and the import completes.
- Live: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📥️staging/⏳️operation-progress/🦀️.rs:56` presents `admission_generation`, and the check at lines 99-116 compares `admission_generation` (line 115) in place of the mutable generation. This is the change the review describes.
- Patch: `cancel-refusal-names-authority-on-l2n.patch` ABSENT (+0/2). The live message still does not name which field failed. This is polish.

### C7. Tool switch then drag: a stroke is drawn with the previous tool. OPEN (inference)
- See W1.

---

## Wrong pixels

### W1. Strokes drawn with the previous tool after a quick switch (Brush → Eraser, Pencil → drag). OPEN (inference)
- Symptom: 6193 bucket clicked immediately after its key does nothing. The rapid-switch note says a stroke right after a tool key can use the old tool and reduce alpha; Pencil must never reduce alpha.
- Live: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🟦️.tsx`. `down` at line 842 uses `utilityVersion()` and `gestureGeneration` (lines 845-849, 869, 913) to cancel a stale gesture. There is no check that the editor has redrawn for the chosen tool before the press.
- Patch: `tool-key-same-instant-on-l2n.patch` ABSENT (+0/7; the `flushSync` redraw guard and `downRef` are not in live).
- The rapid-switch note says the host records a verdict in `data-utility-input` at pointer-down. That attribute does not exist in either tree (0 matches). The note's claim cannot be checked against live source.
- Related: `tool-keys-everywhere-on-l2n.patch` (+2/31), `held-strokes-react-on-l1.patch` (+1/15), `dropped-stroke-on-l1.patch` (+10/34, mostly absent), `l2n-press-no-gesture-fallback.patch` (ABSENT).
- Fix: apply `tool-key-same-instant-on-l2n.patch` to `Paint2dHost/✍️editing/🟦️.tsx`. Then build the opaque-fixture gate from the rapid-switch note, which needs a terminal gesture result. The gate does not exist yet.

### W2. Brightness typed 40 has no effect; History records "Brightness 0". OPEN
- Symptom (6193): the field keeps 40, the pixels do not change, and no message appears. Per colour the range is −1 to 1.
- Live: `filter_range` exists at `…/✏️editor/🎚️config/🦀️.rs:504`. The clamp that stages the nearest limit is absent in `…/✏️editor/🎮️commands/🎚️set-filter-parameter/🦀️.rs` (no `typed.clamp` or `nearest limit` there).
- Patch: `filter-amount-limits-on-l2n.patch` PARTIAL (+4/25; the `set-filter-parameter` hunk is only partly present; its clamp lines are not). The companion `filter-unchanged-and-limit-notice-on-l2n.patch` is ABSENT (+0/43).
- Fix: apply `filter-amount-limits-on-l2n.patch` and `filter-unchanged-and-limit-notice-on-l2n.patch`, then the notice patch.

### W3. Exports differ from the source: JPEG mean 2.67 (max 45), GIF mean 11.96 (max 49). NOT A DEFECT (inference)
- These are lossy (JPEG) and palette (GIF) formats. PNG, BMP and WebP were identical. Treat as expected unless the spec requires otherwise.

---

## Slowness

### S1. Import is slow: 23 s for 4 MP, 12 s for a 4000×3000 JPEG, no progress for the first 9 to 13 s. OPEN
- Numbers: 6195 import of the 4 MP photo 23 s. 6193 4000×3000 JPEG about 12 s. 6194 no band for 9 to 13 s.
- Live: the import progress band component is absent (`OperationImportBand` and `data-semio-import-band` have 0 matches in `🧰️framework`). `ShellHost/🏁️operation-settle/📥️handoff/🟦️.tsx` has no import band.
- Patches: `import-visibility-on-l2n.patch` ABSENT (+2/48; the band, the 12 s notice and the view fit from the 6193 note are not in live; this is the file the 6193 note names). `import-progress-band-on-l2n.patch` PARTIAL (+1/36, the band component is not in live). `png-runs-on-l2n.patch` PARTIAL (+15/70, 47/47 removed still present). `jpeg-runs-on-l2n.patch` PARTIAL (+5/83, 21/21 removed in one hunk still present). `jpeg-row-streaming-on-0533.patch` PARTIAL (+1/40). `l3-jpeg-rows-import.patch` PARTIAL (+12/135). `progress-refresh-pacing-on-l2n.patch` PARTIAL (+1/106).
- Fix: apply `import-visibility-on-l2n.patch` first (band, 12 s notice, view fit), then `import-progress-band-on-l2n.patch`, then the PNG and JPEG run patches for throughput. Measure against the 23 s baseline.

### S2. Filters are slow: Invert on 4 MP has three `renderFrame` calls of 10.0, 7.5 and 2.5 s. OPEN
- Also: Invert, Blur 5, Rotate 90° on the 4 MP photo take 30 to 70 s including export.
- Live (inference from patch absence): no identity-stable image upload change is in the renderer. `engine-image-identity-on-l2n.patch` PARTIAL (+1/28, 6/6 removed still present, targets `🧰️framework/🔨️modules/🖼️canvas/🎬️scene/🖌️renderer/🎨️paint-values/🦀️.rs`). `filter-draft-preview-retired-on-l2n.patch` PARTIAL (+4/17).
- The renderFrame cost is undetermined: the open-drawing note says it has not been identified in the engine build.
- Fix: apply `engine-image-identity-on-l2n.patch`, then measure Invert at 4 MP with `profile/colour/count.ts`. Then decide on the partial texture upload plan (S5).

### S3. Flatten and merge cost: 1024 work units per step. OPEN
- The contract is in the live source (D1). The 65536 change is absent (`bake-turn-work-on-l2n.patch` ABSENT). Throughput was not measured.
- Fix: `bake-turn-work-on-l2n.patch`.

### S4. Cancel takes time to take effect: about 8 s when cancel appears at 13 s, 2 s midway. UNDETERMINED
- Inference: each cancel waits for the in-flight turn. The 1024-unit steps (S3) and the missing `intent-waits-for-admission-on-l2n.patch` (ABSENT, +0/16) may add to this. Not measured.

### S5. Partial texture uploads are not started. OPEN (planned work)
- Open drawing note: the plan to update only the changed rectangle of a composite texture is not in live. No patch.

### S6. Undefined slowness at 1 MP and above during fast input. UNDETERMINED
- The notes say "painting works afterwards" but no latency numbers are recorded. Not measured.

---

## Polish

### P1. Scaled-down notice lasts 4 s (the 6193 note says 12 s in its patch). OPEN
- Patches: `import-visibility-on-l2n.patch` ABSENT (+2/48) carries the 12 s duration per the 6193 note. `raster-image-limit-notice.patch` ABSENT (+0/9).

### P2. View is not fitted after an import. OPEN
- Patches: `import-visibility-on-l2n.patch` ABSENT (+2/48; its `Paint2dHost/🖼️canvas-fit` module does not exist in live). `fit-step-work-units-on-l2n.patch` ABSENT (+0/1, 1/1 removed still present).

### P3. "no pixel layer yet" stays during import. OPEN
- Patch: `no-pixel-layer-notice-on-l2n.patch` ABSENT (+0/50, 3 target files not in live). The text "no pixel layer" has 0 matches in the live tree.

### P4. Silent drops of large images: 6000×4000 JPEG (4.3 MB) and PNG (25 MB) give no message. OPEN
- Live: the budget refusal text exists in `🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/🪜️base64/📏️image-storage/🦀️.rs:47-49`, with `IMAGE_BYTES_BUDGET` at line 10 (`DOCUMENT_ARCHIVE_MAXIMUM_BYTES / 4 * 3`, about 60 MiB) and `SYNCABLE_IMAGE_BYTES` at line 14 (the 262,144-byte backbone operation payload minus a sync envelope reserve). Inference: the refusal is not surfaced because the import band is absent (S1, P6). Not run.
- Patch: `image-limits-four-megapixels-on-l2n.patch` ABSENT (+0/46, its `IMPORT_FIT_PIXELS = 4_194_304` and `/8*3` budget are not in live).

### P5. Export refused with "no visible pixels" and no message seen. UNDETERMINED
- Live refusal: `raster.export-no-visible-pixels` at `…/📤️export/🧵️work/🦀️.rs:116`. The user-facing notice was not located in the fault-notice catalog by grep.

### P6. No transfer band during import (the UI, not the guest). OPEN
- Live: `OperationImportBand` absent (S1). The import-busy notice patch `import-busy-notice-on-l2n.patch` is ABSENT (+0/12).

### P7. Set Active Example with no example chosen is refused with no visible message. UNDETERMINED
- Refusal text `missing field example_id` was not located in the live tree by grep. Not run.

### P8. Fresh load shows "Set Active Example" in History while the document is empty. UNDETERMINED
- Not located in the ticket's patches. Not run.

### P9. Shape and text tools show an outline but draw nothing within 8 s. UNDETERMINED
- The note says "not concluded". Not run.

### P10. Dropped-stroke notices. OPEN
- Patch: `dropped-stroke-notices-on-l2n.patch` ABSENT (+0/13).

### P11. `window-transient` refusal "transient publication generation is stale" (once). UNDETERMINED
- The live tree has `raster producer generation is stale` in a wgpu test, not the transient text. Not reproduced.

### P12. Opacity release gate not run. UNDETERMINED
- The opacity gate and fixture exist (`opacity-release-gate.md`), but the browser scenario was not run. No defect recorded.

### P13. Retained fallback: no complete validated browser generation on this machine. UNDETERMINED
- Not a source defect. Release blocker: no matched host, program and asset set exists in the ticket or the managed cache (retained-fallback-audit-2026-12-27.md).

---

## Patch table (patches tied to open defects)

Scores are added-line presence / removed-line presence in the live file named by each patch's header. Scores only; not compiled or tested.

| Patch | Score | Targets | Defect(s) |
| --- | --- | --- | --- |
| bake-turn-work-on-l2n.patch | ABSENT (+0/8; -5/5 present) | flatten/merge contract (retained-commands/🦀️.rs:58, app/🦀️.rs:113), schema | D1, C1, S3 |
| memory-1gib-archive-128-on-l2n.patch | ABSENT (+0/45; -22/41 present) | archive and budget | C2 |
| raster-close-copy-grant-on-l2n.patch | ABSENT (+0/5; -1/1 present) | close copy grant | C2 |
| image-limits-four-megapixels-on-l2n.patch | ABSENT (+0/46) | image-storage 🦀️.rs | C2, P4 |
| cancel-refusal-names-authority-on-l2n.patch | ABSENT (+0/2) | operation-progress | C6 (polish) |
| import-cancel-every-stage-law-on-0533.patch | PARTIAL (+21/37) | natural-source test law | C5 (test only) |
| import-visibility-on-l2n.patch | ABSENT (+2/48; -1/10 present; its new `Paint2dHost/🖼️canvas-fit` module is not in live) | ShellHost/Paint2dHost tsx, canvas-fit | S1, P1, P2, P6 |
| import-progress-band-on-l2n.patch | PARTIAL (+1/36) | ShellHost handoff tsx | S1, P6 |
| png-runs-on-l2n.patch | PARTIAL (+15/70; -47/47 present) | import 🦀️.rs | S1 |
| jpeg-runs-on-l2n.patch | PARTIAL (+5/83) | import 🦀️.rs | S1 |
| jpeg-row-streaming-on-0533.patch | PARTIAL (+1/40) | import 🦀️.rs | S1 |
| l3-jpeg-rows-import.patch | PARTIAL (+12/135) | import 🦀️.rs | S1 |
| progress-refresh-pacing-on-l2n.patch | PARTIAL (+1/106) | progress tsx | C3, S1 |
| raster-image-limit-notice.patch | ABSENT (+0/9) | image-storage | P1, P4 |
| fit-step-work-units-on-l2n.patch | ABSENT (+0/1) | fit step | P2 |
| no-pixel-layer-notice-on-l2n.patch | ABSENT (+0/50) | pixel layer notice | P3 |
| import-busy-notice-on-l2n.patch | ABSENT (+0/12) | busy notice | P6 |
| filter-amount-limits-on-l2n.patch | PARTIAL (+4/25) | set-filter-parameter 🦀️.rs | W2 |
| filter-unchanged-and-limit-notice-on-l2n.patch | ABSENT (+0/43) | filter 🦀️.rs | W2 |
| filter-draft-preview-retired-on-l2n.patch | PARTIAL (+4/17) | filter 🦀️.rs | S2 |
| engine-image-identity-on-l2n.patch | PARTIAL (+1/28; -6/6 present) | canvas paint-values 🦀️.rs | S2 |
| surface-engine-fix-on-l2n.patch | ABSENT (+0/8) | surface engine | C4 |
| tool-key-same-instant-on-l2n.patch | ABSENT (+0/7; -1/1 present) | Paint2dHost/✍️editing/🟦️.tsx | W1, C7 |
| tool-keys-everywhere-on-l2n.patch | PARTIAL (+2/31) | Paint2dHost | W1 |
| input-order-on-l2n.patch | PARTIAL (+1/41; -12/15 present) | input tsx/rs | D2 |
| queued-input-waits-on-l2n.patch | PARTIAL (+2/37) | queued input | D2 |
| dropped-stroke-on-l1.patch | PARTIAL (+10/34) | paint 🦀️.rs | W1 |
| dropped-stroke-notices-on-l2n.patch | ABSENT (+0/13) | notices | P10 |
| held-strokes-react-on-l1.patch | PARTIAL (+1/15) | paint tsx | W1 |
| held-strokes-wgpu-on-l1-split.patch | ABSENT (+0/24) | wgpu held strokes | W1 |
| l2n-press-no-gesture-fallback.patch | ABSENT (+0/1) | press fallback | W1 |
| operation-bound-follows-edit-on-l2n.patch | PARTIAL (+16/49) | operation bound | D1 |
| one-operation-limit-on-l2n.patch | PARTIAL (+1/13) | operation limit | D1 |
| local-edit-limit.patch | PARTIAL (+1/196; 4 files absent) | local edit limit | C2 |
| l3-long-operation-rebase.patch | ABSENT (+0/310) | long operation rebase | D1 (rebase path) |
| cancel-after-rebase-on-l2n.patch | ABSENT (+0/4) | cancel after rebase | C5/C6 |
| refused-import-law-fills-first-on-l2n.patch | PARTIAL (+3/16) | import law 🦀️.rs | C3 |
| worker-close-never-stalls-silently-on-l2n.patch | ABSENT (+0/9) | worker close | C3 |
| intent-waits-for-admission-on-l2n.patch | ABSENT (+0/16) | intent admission | S4 |
| signed-actor-mailbox-barrier.patch | PARTIAL (+1/14) | actor mailbox tsx | D2 |

Patches with no live match at all (path absent): `lifetime-totals-u64.patch` (3 files), `l3-large-import-rotation.patch` (3 files), `retained-source-snapshot-request-l3.patch` (1 file), `paint-only-fallback-law-on-l2n.patch` (1 file).

---

## Not defects, not evidence

- The 6194 "Verdict: not publishable with large photos" stands as a release gate, not as a fixed defect.
- Band theory (the trap following the progress band by 1 s) is not established (6194 notes). Undetermined.
- The 6195 mounted flatten and merge regression tests are present in source but have not run. Passing them would not validate the 6195 large-document case.
- Opacity gate and rapid-tool-switch gate are not run and do not exist as passing gates.
