# Incremental block replay primitive

The isolated 0819-based source fragment `bim-dxf-replay-primitive-0832.json` SHA-256 is `3da0e8ea8ea02a60158cc3f2ddd86ee2bce86679bbb4c55a6bd7a72e4d1e574d`. Source objects are in `🗑️generated/sheet-objects`; generation passed run `20261230T083021017Z-56269-det0em`. It is not connected to the released export path.

`BlockReplay` retains only an insert's fields and a path index. A step visits at most one stored block path, including hidden paths, and uses the existing style/layer rules and affine matrix. Its caller must keep the same blocks and settings across the traversal. The SVG underlay crate already has the framework-value dependency needed for its scalar retirement; no lock change is introduced.

AJV validation and an independent Three.js affine oracle passed run `20261230T082951201Z-55090-c18x2v`. The native fixture checks one-path steps, hidden-layer skipping, ordered transforms and parity with an actual `ChunkWriter`/`read_chunk` replay; it is uncompiled and unrun.

This is not a paid or fully bounded exporter. It allocates a temporary transformed path and relies on a caller to budget the step and keep the original map and styles stable. The whole decoded `Vec<Section>` still lacks a retained owner in the underlay-kit types, `stroke_font::strokes` still emits a whole text at once, and the mounted export still calls `read_chunk` as one operation. Integrating only this primitive would not safely make that path resumable.
