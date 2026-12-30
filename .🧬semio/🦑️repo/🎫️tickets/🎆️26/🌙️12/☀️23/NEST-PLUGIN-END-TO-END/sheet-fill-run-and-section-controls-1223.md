# Sheet fill, live previews, and spatial section controls

Nest2D starts a cancellable sheet run when Fill Remaining is requested in an idle sheet editor. Each turn advances the warm solver within its work budget. The candidate stream shows retained placements and additions as they become available. An open artifact gesture pauses the run. A committed edit causes the run to retract the old proposal and resume against the new head.

The run stages its additions as one final edit. It splits the operation into bounded chunks, guards the first with the complete packing source, and keeps copy and stock inventory guards on each chunk. The acceptance check rejects stale sources, repeated copies, invalid copy transitions, and unexpected operations. The existing active Nest command path still fills synchronously from the running solver’s best candidate. Spatial fill remains synchronous at the editor command boundary.

The Nest3D inspector now exposes X, Y, and Z section planes and the active plane position. The spatial engine skips collision preparation when every warm placement is fixed, because the subsequent prune retains all fixed placements.

## Verification

The standalone harness compiled the production chunking and acceptance functions with typed stand-ins for the store and codec. It checked the 80-copy fixture, size limits, the first-chunk guard, stale source and duplicate rejection, and preview byte reassembly. An independent SQLite check verified that each copy appears exactly once and only the first chunk carries the source guard. The focused real-engine checks for planar warm fill, spatial warm fill, and curve warm fill passed. Rust syntax and diff whitespace checks passed.

Mounted-editor behavior, the native test with the real store and codec, and the browser build remain unverified. The Pages worktree was clean during this pass. The local capacity sample recorded 6,250,708,992 bytes free against the 8 GiB compiler gate, and the fleet scheduler returned HTTP 401.
