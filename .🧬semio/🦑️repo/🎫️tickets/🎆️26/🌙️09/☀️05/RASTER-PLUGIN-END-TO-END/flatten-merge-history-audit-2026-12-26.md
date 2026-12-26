# Flatten and merge history audit, 2026-12-26

6195 recorded completion-unconfirmed on a 4 MP flatten, a subsequent export trap, and an authority refusal after reloading the saved document. Merge Down similarly trapped. The available acceptance trace does not isolate a bake owner, history publication, or archive reload as the cause. The captured broken IndexedDB document was wiped, and no 6195 build is available locally.

The current shared bake owner emits DeleteLayer, RemoveLayerAsset, AddLayerAsset and CreateLayer mutations after compositing and content-addressing the image. Existing mounted tests exercise flatten and merge publication and undo/redo of the initial small fixture. They do not cover the reported image size or subsequent archive reload. The old 65,536-unit bake-turn-work patch has not landed: both schemas and the Rust execution contract retain 1,024 units. The patch addresses throughput and no evidence establishes that this limit caused the reported custody fault; it was not applied.

The nested mounted-boot-laws source and its suite entry point were each rejected by repo test-file as lacking a verifiable Cargo target (runs 20261226T134152315Z-22470-tejvol and 20261226T134258879Z-23791-dy1yms). No tests ran in either attempt. The actual workspace member is semio-s-artifact-raster-raster-editor-mounted-tests; a targeted repo test-rust invocation has been submitted. The second test-file attempt waited 153 seconds for capacity. Tooling and capacity friction were reported as g1-m18-971 and g1-m18-968.

The mounted flatten and merge history laws now archive and reload their published snapshots through the actual archive door, then verify undo and redo after reopening. This is a small-fixture regression, not a 4 MP reproduction. The first targeted test-rust attempt timed out at the MCP 300-second limit; a corrected fully qualified run was submitted. No production code was changed. A reliable fix requires a current mounted or browser reproduction preserving the large document and exact original-turn failure, including whether publication, save, or reload first violates custody. Small-fixture undo/redo passing alone cannot validate 6195.

## Workspace prerequisite

The managed native test 20261226T140039998Z-51594-p1lw9v could not load the Raster workspace: stdio semio image export's pdf feature referred to a missing optional dependency. The svg feature also referred to a missing optional dependency. Both cfg-gated serializers and workspace package definitions exist, so the two optional workspace dependency declarations were restored together. A fresh targeted run 20261226T140248424Z-54074-mnpmjr passed workspace target discovery and is running.

The managed serve-existing attempt waited 156 seconds for admission, then failed before listening because its selected current catalog did not contain a Raster module directory. The old cached Raster descriptor uses app channel 25 while the current host uses 27. An explicit cached-session catalog was rejected by the managed provider selector; no descriptor or channel check was altered.

The capability dependency block is generated and overwrote the first repair. The two optional declarations now sit outside that region, matching the hand-authored features; the generator's dedupe preserves outside declarations. Run 20261226T140837535Z-70175-8aeajz demonstrated the overwritten state failed Cargo discovery; 20261226T141054806Z-77391-oq7sep selected the target after the durable repair.

The mounted archive regression also loads the existing nonconstant 2×1 flatten fixture, asserts exact RGBA before and after the archive and after redo, and checks undo restores the input. Its language-agnostic expected output is independently checked by the existing Sharp/libvips fixture law. Rust and independent oracle runs are pending admission.

The existing independent Sharp/libvips fixture law passed (run 20261226T141309736Z-83343-29jxmt: 1 test, 8 assertions). Both native Cargo runs remain queued for memory; this is not a pass of the mounted tests.

## Pending native verification

Both unadmitted Cargo requests were cancelled to allow release preparation through the scheduler. No mounted test ran. Re-run these exact tests:

- `semio_s_artifact_raster_raster_editor_mounted_tests::unit_tests::flatten_retained_publication_restores_the_original_stack_through_history`
- `semio_s_artifact_raster_raster_editor_mounted_tests::unit_tests::merge_down_retained_publication_keeps_other_layers_and_round_trips_history`
- `semio_s_artifact_raster_raster_editor_mounted_tests::unit_tests::flatten_nonconstant_pixels_survive_archive_and_history`

Runs 20261226T140248424Z-54074-mnpmjr and 20261226T141054806Z-77391-oq7sep exited 130 while awaiting capacity. The independent Sharp/libvips fixture law passed in 20261226T141309736Z-83343-29jxmt.
