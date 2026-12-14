# Signed Browser Gate Assertion Audit — 2026-12-13

The signed supervisor runs `shell-first`, `shell-archives`, then `shell-index`, requiring each child to exit successfully while its owned Hub and shell remain alive. The local session broker must offer a session. `shell-archives` enables exchange, strokes, both native document archives and Map viewer capture; `shell-index` independently creates both GIS artifact kinds from a new Space. This is a source audit, not a browser result.

The archive gates exercise real export and import, require a new visible session, and verify restored history. Map checks the exact new position ID, label and coordinates after archive import, then Undo and Redo. Terrain checks the exact exported 64 KiB raster before and after reload, and the archive-imported raster through Undo and Redo. The brush path verifies a changed raster after a committed drag, cancellation leaves no change, and Undo/Redo restores exact raster outputs.

Gaps affecting the scope of any green claim:

- Neither archive helper asserts the imported editor `data-surface-document-id`, nor its required relation to the original document ID. A new session with correct content is proved; imported artifact identity is not.
- Map reload verifies the original document ID, position count and history, but does not inspect the exact authored position ID, label and coordinates after that reload. Exact payload is checked before export and after archive import, not across the reload itself.
- Brush testing undoes the stroke back to baseline before exchange and archive export. It proves interactive brush history, while archive persistence is proved for the separately imported raster, not the sculpted stroke.
- Viewer checks enumerate visible command categories and reject editor/mutation command controls; Terrain also requires no brush binding. These establish UI affordances and scope, not authorization against direct or forged mutation calls.
- Space Index waits for the 2D Map option, chooses Terrain, then separately creates Map; Studio checks draggable Terrain Editor and Viewer catalogue rows and the Map Editor row. It does not assert a Map Viewer catalogue row. Role switching separately mounts the actual Map Viewer.

Relevant source: `supervisor.mjs`, `browser-acceptance.mjs`, and the sibling Terrain ticket scripts `verify-s-shell-terrain.mjs`, `map-archive-acceptance.mjs`, `terrain-archive-acceptance.mjs`, and `viewer-command-acceptance.mjs`. No browser or build was started.
