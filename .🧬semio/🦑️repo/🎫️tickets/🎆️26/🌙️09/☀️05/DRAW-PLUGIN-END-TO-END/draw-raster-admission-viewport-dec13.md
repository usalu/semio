# Cull offscreen Canvas raster uploads

Canvas tests data-URL images against the raster projection before collecting an upload request or retaining the quad. This applies to transformed scene-node images and the ordinary and managed image branches. The CPU admission and GPU submission use the same bounds test and physical scissor conversion. The CPU uses the rectangular canvas scissor when there is no scanline clip, or the full target when there is a scanline clip. Frames without viewport metadata still exclude empty scissors. Visible, edge-touching and uncertain bounds remain eligible for upload.

The frame holds the exact logical viewport bits, target extent and device scale for its main and overlay draw lists. Retained frame reuse compares all three. Presenter checks prior to raster ownership and engine realization discard stale frames through the existing abort phase. The GPU checks the authority before upload and throughout prepared presentation. Viewport freshness rejects a change in logical width or height even if the target has identical physical dimensions.

The [composed candidate](🗑️generated/wgpu-mounted-canvas-raster-admission-viewport-dec13.zip) has SHA-256 `efebf351c11b244f0910fca493485b770c2f2b617998ca07de606390e63864cf`. It composes the prior [submission culling](draw-raster-viewport-dec13.md) with the [authenticated viewport and presenter gate](📓️frame-raster-viewport-stage.md), and updates the three Canvas image paths. This candidate was prepared privately on the retired replica. The live repo and peer sources were preserved.

The [upload admission fixtures](canvas-raster-admission-viewport-dec13.csv) cover absent authority, empty intersections, scanline fallback, fractional zoom and transformed images. The [freshness fixtures](canvas-raster-viewport-freshness-dec13.csv) cover logical-only resize, stale scale, absent authority and overlay disagreement. Their harnesses compile the staged Rust decisions with minimal stand-ins for the runtime owners and compare their outcomes to independent SQLite queries.

All 11 admission cases and 9 viewport freshness cases passed under 768 MB reservations. All 223 Rust sources parsed. The parent admission policy failed the new case for an image wholly outside its rectangular clip.

The [latest replay](🗑️generated/wgpu-mounted-canvas-raster-admission-viewport-dec13-final-dependencies-peer.zip) validated all 236 guarded files and two supplemental dependencies after 13,224 events across 19 origins. It preserved 23 differing local files.

Full workspace compilation, production activation, actual GPU raster readback and native and browser workflows for this composition remain unverified. The local Rust image has zero free bytes, targeted cache planning stops at the mounted lease metadata error, and remote execution is unauthorized.
