# Viewer cold photo preflight

## Render-turn original decode

The resource-backed Viewer Model invokes remodeling_photo_planes_with_preview when photos are shown (👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️model/🦀️.rs:219–220). If the selected camera is not yet rendered and the document has no thumbnail bindings, 🚪️io/🎥️views/🦀️.rs:434–437 calls remodeling_camera_picture. Lines 443–456 assemble original bytes with remodeling_asset and downscale synchronously in the render. This remains reachable on a cold selected photo while the funded preview job runs; the one-entry LATEST cache is displaced by selecting a different camera. An unrelated thumbnail binding disables the fallback globally. The resource-backed path should wait for its bounded preview; retain a full-image inline path only for callers that explicitly require it and cover selected-photo cold-to-ready and selection changes.

## Identity, repeat work and independent visibility

The model resolves capture by stream ID, frame index and asset ID, refusing missing or changed records (🧬️schema/📸️snapshot/📊️reconstruction-results/🦀️.rs:195–210). Its language-neutral fixture covers source changes and order at lines 214–227. Both preview scheduler and projection consume remodeling_photo_plane_frames, which resolves that same live association (🚪️io/🎥️views/🦀️.rs:377–386; 👁️viewer/🗓️photo-preview-schedule.rs:44–50).

The scheduler intentionally schedules supported original PNG/JPEG even when a saved thumbnail is present: metadata alone cannot verify a valid PNG (schedule lines 12–18, 44–56). The per-instance ready/in-flight/attempted cache prevents repeated work for an unchanged plan, but a new cold instance can redundantly decode an original whose saved thumbnail already rendered successfully. Prior investigation concluded the renderer-local verification cache is not currently exposed as a safe live evidence query; no assertion of an existing solution is made here.

The Viewer separately gates camera frustums and photo planes (model lines 217–220), and config test lines 36–42 covers the four boolean states. Browser journey 📜️shot-workspace.mjs:193–238 checks all four combinations and cold multi-plane distinct resource keys. It does not check exact camera-to-source image identity or that the first render remained responsive; resource keys can differ due to lens geometry. Strengthen the acceptance oracle with known camera-to-capture IDs and decoded thumbnail content, and exercise a cold selected photo before completion.

Static inspection only; no browser, native build, or product source edits were run.
