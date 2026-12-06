ready to land: GI1f TY2d US1c H445A0j SA1f N3d H448a9 HR1b (all queued, HOLD-RS38 removed, precheck OK for each; stages under /Users/ueli/semio-wave-sp/1205/RS38/<id>)

# RS38 restage (12/05)

- GI1e -> GI1f: land tests import merged (landSettleBasesV1); flow: live's overlay slots (landTakeOverlaySlotV1) replace the per-lane root + takeOverlayV1, `.base` frozen tree kept on the slot; strict composition against in-flight OV1 (overlay files: landRequireInside/ClosedOverlay kept next to the guard install). Proof: land tests 77/77 (with OV1 composed), baseline 16/16 class, guard 18/18, `repo stage typecheck` passed.
- TY2c -> TY2d: bases now TY1e's tree (typecheck texts/json/ts/tests/schema), command rebased onto current TY1e (--root kept), flow rebased onto GI1f. after TY1e,GI1f. Proof: typecheck tests 42/44 (the 2 reds are live .d.mts drift of plan/messages, same on live), --root test green.
- US1b -> US1c: chained onto N5f's tree (unit-cache script, store); merges clean. Proof: key-receipt + key-sources tests 11/11; typecheck: only the 9 known untouched-file errors.
- H445A0i -> H445A0j: dropped stage-run texts (live already refuses busy with its own text), flow import union (landJobV1+landPresentV1), resident plan.mjs wraps live's new boot-phase object in startingWaitV1, schema takes live wording, host.mjs merged with in-flight FR1 (hold field). Proof: land tests 76/76; typecheck errors only in chain-predecessor files (H444d, host-capacity) and live .d.mts drift.
- SA1e -> SA1f (+N3c -> N3d): help fixture needed N3c's tree to equal N3c-on-live, so N3d carries the help file rebased onto live + in-flight TY1e, SA1f stacks on it; launcher import conflict resolved. Proof: preflight 5, cargo-selection 2, mounted 1, file-check green; operations tests show the same 2 reds as live/N3c alone (help list, --source flag).
- H448a8 -> H448a9: editBatchV1 rebuilt on live's overflow logic with editLanesOfV1 (a manifest in registry + crate lane), tests import union, land json `links` + 🧪️tests on top of in-flight OV1's policy. Proof: edit-health 39/39, registry change 14/14, typecheck only stale-overlay artifacts.
- HR1 -> HR1b: warden loop import line takes live's two new names + generationDigestV1; store chains on FO1b/c. Proof: generation 17/17, store-policy 3/3; typecheck errors none in touched files.
- Other stale-base files of all stages 3-way rebased onto live (rb.py); all `after` columns naming old ids rewritten; overlays deleted.

Method note: overlay proofs copy stage trees verbatim, so they revert newer live edits and lack chain predecessors; reds were judged only on touched files.
