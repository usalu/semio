# Normal Image Entry Custody for VP8L

The common ImageDecodeJob owns its encoded Vec and byte-oriented RasterImage, and its child turns currently use one-item nested grants. The WebP decoder instead pins its encoded source, five rosters, pixel raster and optional cache for its lifetime and requires multi-item child grants. Embedding it as-is would retain references into the common owner's own fields. WebP has therefore not been admitted to the common decoder yet.

OwnedWebpPrelude is the first source-ownership seam: it takes the common entry shape Option<Vec<u8>> without copying the payload and reconstructs transient RIFF, header, transform and entropy cursors from scalar snapshots and offsets. It moves freely, preserves cancellation/refusal frontiers, and returns the original bytes under a paid handoff or abandonment.

RgbaTransfer provides the corresponding publication seam: it owns a decoded Vec<[u8;4]> and a caller-preallocated byte Vec, copies one pixel per funded turn, and refuses byte publication until the original pixel allocation is retired against a release-byte grant. An unfinished transfer can return both buffers for explicit cleanup. It adds no runtime dependency or unsafe code.

The two Sharp-verified neutral fixture rows cover owned-source metadata and RGBA bytes, including denied/cancelled turns and source retirement. The prototype VP8L suite passed 37/37 on 2026-12-12 (run 20261212T223513824Z-44839-et5ixw).

Remaining work: convert the description and decoder/output phases to movable state bound only transiently to the normal owner's owned workspace; add funded workspace allocation and RetireOwned cleanup; support the common job's nested work and item grants; then wire both text and encoded entry points and test PNG, JPEG, GIF, and WebP publication together. This task does not claim that common ImageDecodeJob currently accepts WebP.

Files: `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎞️job/📥️owned-prelude/🦀️.rs`, `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎞️job/📤️rgba/🦀️.rs`, and the corresponding scalar state adapters in the RIFF, VP8L header, transform tag, entropy prefix, and prelude modules.
