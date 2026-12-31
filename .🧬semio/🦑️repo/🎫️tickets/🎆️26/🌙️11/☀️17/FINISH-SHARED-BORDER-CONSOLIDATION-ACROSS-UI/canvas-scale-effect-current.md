# Shared canvas scale and filter bounds

Canvas hosts use one display scale observer, including when a canvas belongs to a document with no browser window. The detached canvas has no display scale subscription. Mounted canvases keep their existing media-query and resize subscriptions. The unused second implementation was removed.

Nested canvas groups now use directional blur and shadow outsets from the shared compositor. A shadow expands its painted side while the original content keeps its own bounds. The compositor exposes the same outward extent in TypeScript and Rust.

## Verification

- The detached canvas test reproduced the null view crash before the fix. Both display-scale tests now pass.
- The Canvas2d paint integration initially failed to load the missing export. The staged compositor package exports and bounds implementation pass 14 Bun tests, including nested effects and retained path bounds.
- SQLite and the compiled native Rust functions matched all three direction fixtures. The focused run exercises the shared function outside the whole Rust crate.

## Sources

- [Display scale fixture](../../../../../../../🧰️framework/🔨️modules/🖼️canvas/📏️pixel-ratio/🧪️tests/🔣️.json)
- [Shared effect bounds fixture](../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/🧪️tests/effect-outsets.json)
- [SQLite and native check](verify-canvas-effects.py)
