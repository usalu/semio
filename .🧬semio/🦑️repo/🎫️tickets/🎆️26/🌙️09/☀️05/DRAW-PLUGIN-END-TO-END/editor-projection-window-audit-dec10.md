# Editor Projection and Window Patch Audit

Read-only review of the staged projection, window and guarded borrowed-lane patches. No patch was applied or mounted behavior tested.

## Lane reuse and visual lineage

SceneDelta is meaningful evidence: `🧬️schema/🎬️scene/🔑️keys/🦀️.rs:80–105` hashes every snapshot asset ID, dimensions and samples, refuses changed asset digest, and refuses dirty image/trace roots, changed root IDs and layer counts. Ordinary same-ID pixel replacement or asset removal triggers a full candidate, assuming the digest behaves as designed. This is digest equality rather than an allocation identity proof.

The staged patch() checks that the prior lane is complete, but does not check previous.projection == EditorSources; OwnedLane::rebind checks readiness, prior stamp, same instance and nonzero build only. A ViewerLayers lane has different JSON from EditorSources. If an app instance can change projection kind, an eligible delta can rebind a viewer lane as source pairs. Prove role/instance isolation or require matching prior projection. Test Viewer-to-Editor, same-ID replacement, removal, and image-bearing roots.

Successful delta invokes transfer(false) (projection patch around lines 166–183); the live State::transfer marks the state cancelled and marks JSON and assets for retirement. The patch clears retire_json afterward to keep the moved lane, but leaves cancelled true. This is not alone proof of failure: with_visual does not check that flag. Audit maintenance, future reuse, cancellation and close against that state and test repeated delta, supersession and close. The patch mutates the old scene and rebinds/moves its lane before cx.consume_retained settles the movement; an unexpected settlement refusal aborts after the old owner was changed. Establish why this cannot fail after the precheck or make the mutation transactional.

## Old visual with current snapshot

Window patch lines 48–53 passes the old prepared scene and its lane from with_visual while continuing to pass doc.snapshot, even when fresh is false. It suppresses gesture preview and selections, but artboard_scene_records(document) and bounds(document.artboard.as_ref(), &scene_nodes) still derive artboard geometry from the newer snapshot. An artboard edit can display a newer frame/bounds with old scene and raster lane; maintain the exact visual artboard/framing owner or withhold the mixed projection until coherent. Active utility and viewport are current UI state and should be assessed independently.

Window patch lines 39–44 refuses rendering when a raster lane exists and WindowResourceRequests::scene is absent. The latter requires a window ID and exact advertised support request (`🪟️window/🦀️.rs:166–173`). This capability gate creates a refusal for non-advertising contexts; test ordinary Editor launch, window changes and unsupported hosts. When no lane is supplied the patch emits assetId records with no source; verify this fallback cannot silently replace an already visible image during preparation.

## Borrowed lane budget

The guarded patch counts paged_text_carrier_nodes(&spine.layers_json) and rejects segments + inline_nodes above canvas2d_borrowed_page_segment_limit before building the inline carrier. The limit reserves the surface/lane roots and one maximum resource-page carrier. This addresses inline-node budget arithmetically; it does not demonstrate the resulting full tree fits under real host grants. Test the exact limit and one beyond, inline layers plus one and multiple segments, full tree node count, UTF-8 boundaries and receiver reconstruction.

The helper still builds the Layers String and its carrier and hashes it synchronously. Its paged-source page_text constructs a temporary String of up to one resource page, then paged_text_carrier builds owned text nodes; cost and retirement are not covered by the candidate lane owner. Verify per-render allocation budget and cancellation/close, particularly on repeated page requests. The page request owner key includes window ID and lane segment, but callers must keep the captured lane immutable and bind inline layer content and raster source generation to one atomic surface publication.
