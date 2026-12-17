# Draw Viewer Patch Review

Reviewed `viewer-registry-json.partial.patch`, `viewer-framework-pages.partial.patch`, and `viewer-page-render.partial.patch` by source inspection. No production files were changed and no build was run.

## Findings

1. **Vector-only scenes bypass the prepared lane.** In `raster_phase`, `if plan.assets.is_empty() { return Ok(true) }` precedes framing, JSON, and `OwnedLane` preparation. The publication guard also checks lane readiness only when assets are nonempty. Such scenes publish without the lane and bounds, so viewer rendering falls back to `render_with_camera`. Prepare an empty raster table or treat its absence as empty, run the common framing and lane stages for every scene, and gate publication on the common stages. Cover an empty-asset vector document.

2. **Oversized lanes retry forever.** `OwnedLane::admit` rejects a lane exceeding `u32::MAX` or the bounded segment limit, but its caller restores the same string and segment vector and returns `Ok(false)` for every rejection. The same deterministic rejection repeats forever and publication never completes. Distinguish invalid size or segment count from temporary grant shortage, return a terminal error for the former, and let the existing failure and controlled-retirement path run. Cover a lane above the segment cap.

## Scope

These are static findings; no claim is made that the remaining staged patch compiles or that receiver behavior has been verified by the real Wasm metadata harness.

## Staged Corrections and Receiver Inspection

`viewer-registry-json.review-corrections.patch` is a ticket-only replacement with both corrections, preserving the original patch hunk lengths. It has not been applied or compiled.

The retained tree world resource inspector checks owner path `surface/lane/ordinal`, total segment bytes against the manifest, a lowercase 16-digit hash, and at most one active marker. The staged producer structurally meets those checks. That inspector explicitly accepts World3d surfaces, so this inspection does not establish Canvas2d handoff behavior; exercise the actual receiver in the Wasm metadata harness.
