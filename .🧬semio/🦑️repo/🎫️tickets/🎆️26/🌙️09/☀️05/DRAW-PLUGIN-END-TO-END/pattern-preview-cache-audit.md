# Pattern preview cache audit

The picture cache stores either flat RGBA or shared paged RGBA. Scene preparation replaces the cache entry with pages, but the prior picker lookup excluded pages and generated a transparent preview. The lookup now shares either representation and samples pages without flattening; thumbnail sampling is bounded by the existing thumbnail edge and per-pixel sample limits. The model exposes a bounded PNG preview for the inspector. The regression uses the existing sharp-derived RGBA fixture and reads the emitted PNG with the third-party png decoder.

The pattern picker module is currently not registered or called by the active properties inspector. Its preview change therefore requires integration before it is user-visible. A cold asset-only import has no decoded pixels: the sole AssetPixelsJob driver is scene preparation, which only handles referenced scene assets. The picker omits the image for a cold cache and keeps Apply available; a localized unavailable label and asynchronous asset-only decoding require editor lifecycle integration.

The targeted native test was submitted via repo test_rust and remained queued under managed capacity and was cancelled for handoff. No red or green native result is claimed; rerun the targeted regression when capacity is available.
