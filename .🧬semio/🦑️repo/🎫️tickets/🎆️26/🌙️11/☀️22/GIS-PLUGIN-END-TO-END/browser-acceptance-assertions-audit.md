# Browser Acceptance Assertions Audit

- Signed Map acceptance checks only the position count after reload and Viewer roundtrip; the generated unique label is never read back. An unrelated position could satisfy the count. Assert the exact new label and coordinates in a persisted document projection, and prove that the Viewer scene contains them using a scene witness or native scene law; the canvas and document ID alone do not prove content.
- Terrain exchange imports and validates the 64 KiB grid, then undoes it before reload. The post-reload check verifies restored overlay labels and history, but does not prove that the imported raster survives persistence. Leave the imported grid applied for reload and compare a fresh export with expected; additionally verify undo/redo across reload.
- Viewer checks same document and Terrain features, and absence of one Raise Terrain button, but does not prove other mutating actions are unavailable. Check the entire Viewer action surface or verify rejection of representative mutations; similarly Map Viewer checks no read-only enforcement.
- Space Index verifies both kinds and creates/reopens both artifacts, but matching rows use hasText and do not assert row identity or exact document ID before opening. Assert each row identifies the original artifact, then confirm document ID after reopening; current document ID check already catches an incorrect opened document.
- Browser stages are independent: shell-first and shell-index omit exchange, while shell includes it. A pass of one stage alone is not full role, raster, Studio and Index acceptance; require all three and the GIS2D/GIS3D suites. Static review only; no live run.

## December 3 Implementation

The warm `shell` exchange now leaves the imported raster applied, reloads the same Terrain document, exports and compares the full grid, and exercises undo and redo with full exports after reload. The extra downloads occur only with `--exchange`. Both the wrapper and sibling script passed `node --check`; no browser or service was started. Live execution must validate that the restored action pane is ready and history replay survives reload.

Map inspection source exposes count, selected feature ID and kind only, not position labels or coordinates. Viewer scene content and mutation controls likewise lack a stable established browser witness. No speculative selector, undocumented API or debug hook was added; exact Map content remains unverified.

## Viewer Scene Law

Extended the existing Viewer no-interaction law with a distinct Map position and parsed the actual rendered `TiledMapScene.map_descriptor_json` using serde_json. The law requires exactly one matching ID and the exact label and longitude/latitude for both default and retained cameras. Existing native Viewer test dependencies already include serde_json. A static source check confirmed the assertion and expected coordinate shape; no compilation or runtime test was started. This demonstrates projection of the supplied native snapshot, not content of the signed browser document.
