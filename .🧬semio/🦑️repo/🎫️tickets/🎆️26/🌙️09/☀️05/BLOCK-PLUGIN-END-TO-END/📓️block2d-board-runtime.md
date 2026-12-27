# Block 2D board runtime

The editor and viewer previously declared Board2d windows but rendered text summaries. The host mounts the board through a scene surface and consumes a directed-port snapshot and nodeKinds/handleKinds catalogs. The shared Block 2D model now projects one node-kind definition and its handle templates into that contract; the editor enables host interaction and the viewer is read-only. The viewer test checks projection through serde_json and surface mounting.

The release run-many retry failed during graph planning, before compilation: the graph directory measured 6245 MiB against its 6144 MiB limit. Lease-aware graph GC reclaimed 0 bytes because retained entries were referenced or recent and scoped image recovery requires exclusive access. A targeted board test exited 75 without running: the current tool implementation could not be sealed because native-entrypoint imports a missing `📦️modules/🎫️generation/🟦️.ts` in its source snapshot. It also waited for memory. No end-to-end rendering or compile pass is established by this report.

Selection is disabled: the host sends selection via `applyBoardEvents`, which this app does not register. Camera changes are also host-local because `setCamera` is unregistered.

## Board session admission

Board2dHost reads only BoardSessionFactoryContext and throws when absent. Resolution matches exact plugin ID and app ID; hub program IDs are normalized to their plugin ID. Puzzle registers four Puzzle app IDs, but Block registers none, and the shared surface loader has no BoardSession constructor. The Puzzle WASM wrapper consumes the generic directed-port snapshot through the framework board loader, but lives in the Puzzle artifact and includes Puzzle-only DSL parsing, themed icon lookup, and placement naming. Registering it for Block would introduce a Block-to-Puzzle runtime dependency.

A clean independent implementation requires moving the 561-line session wrapper to a framework/OS board WASM package, separating the Puzzle DSL export and injecting the themed host construction and naming from Puzzle, then preserving Puzzle's exported JS factory and build assets. The neutral factory must be registered for both Block 2D and Block 5D editor/viewer app IDs in the Block browser composition, with its WASM build and static-site assets included. Validate native host snapshot admission and React and WGPU rendering, plus Puzzle's existing session, themed icons, naming, and lifecycle tests. The repository test runner currently cannot seal its implementation and graph admission fails; this cross-package extraction cannot be verified in the present session. No shared or Block composition files were changed for this investigation.

## Canvas2d preview

Block 2D editor and viewer now publish Canvas2dScene layers instead of Board2dScene. The shared canvas host supplies its own session on React, and the WGPU renderer consumes the same paths. Shape and handle outlines use absolute move/line/close segments with normalized color; the camera comes from the Block document. A shared JSON fixture and viewer test cover the projection and surface mounting. Domain editing remains in the existing panels; no direct handle interaction is claimed. The previously documented Board2d factory gap no longer blocks these Block 2D surfaces.

The targeted test and compile have not completed since this change; the previous test attempt failed during tool sealing.

The editor now emits Canvas2d meta for handle-only interactionSelect picking. Body and label use role overlay, excluded by both React and WGPU pick filters; handle IDs match the existing interaction topology. The viewer omits the picking meta. Runtime selection styling and dispatch remain unverified. Six Cargo.lock files containing the 2D model received only the missing semio-ui-contract dependency edge; each already had the package entry. Cargo lock resolution has not been rerun.

The repository limits check for Block 2D passes with no over-limit findings after a separate existing inferences edge was restored in the Block 2D lock, where its package already existed. Fixture-sweep and Block bridge also lack the inference package itself and need full lock regeneration; they were not fabricated. Fleet memory data was unavailable to the limits check.
