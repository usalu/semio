# 🖼️ Pictures: what the five withdrawn lists still hold (2026-12-24, ~20:05)

For a431ec3b93d3a0c22, first update. The lists `publication-path`, `asset-rules`, `stream-mount`, `dead-code` and `picture-clean-paths` are withdrawn: they were written against `samples` pictures and the import code that `picture-bytes-*` and `paged-imports` replaced. Their files stay in `🧾️edits/`. Read in the live tree; nothing compiled.

## Covered by what is applied

| From | Item | Where it is now |
|---|---|---|
| stream-mount | several pictures in one pick; `importImage` and `importDocument` read through the paged source | `import-image/🦀️.rs` `picker(…, true)`, play-app `FILE_ACTIONS`, `🚪️io-commands/🧵️image_stream` |
| picture-clean-paths | metadata (location, camera) removed before a picture is kept | `picture_pixels::AdmissionJob` runs `MetadataRemovalJob`; used by the image admission, the image stream and SVG import |
| asset-rules | a picture a layer still shows cannot be removed | `remove-image-asset` refuses it |
| publication-path | content names for pictures | image **stream** route, PDF and SVG import use `asset_name` |

## Not covered: to re-author

1. **Content names on the data-URL route** (`importImage` with a payload: paste, drop on a host without paged files, agents, wgpu). `🧵️admission` still publishes through `🧵️publication` with an id from the authoring seed, so the same picture inserted twice is stored twice. Source: publication-path P2.*.
2. **Importing the identical picture again is no error** (asset-rules R-a, R-e.1). Today `import-image-asset` refuses an occupied identity. Needed as soon as names are content names; `🔬️asset-replay` (live, red) already expects it. Compare `source.hash`, never `samples`.
3. **A layer may only name a picture that exists** (asset-rules R-c, R-d): `create-layer` and `update-image` check nothing.
4. **Undo and collaboration keep every picture another edit shows** (asset-rules R-b, R-f: the rules in `🔀️rebase` and `🔀️rebase/🖼️images`).
5. **A new pattern's picture without a layer** (`assetOnly`, stream-mount A1) on the paged route: the stream does not know the argument.
6. **Dead code** (dead-code): `🎟️reserved-image.rs`, the empty `🎞️original-png.rs` and `🎞️original-jpeg.rs` in `import-image` are used by nothing. `🧵️publication` is **not** dead (item 1 first), and the bounded-commands edits must be re-read against the tree.

## `🔀️rebase/🖼️images`

It was to be mounted by publication-path W.1 to W.3 (`🚪️io-commands`, its `Cargo.toml`, the play-app hook). It is mounted by **no list now** and compiled nowhere. It cannot go in alone: the hook (`PublicationDependency`, `rebase_publication`) comes with rebase step A, which is not in the tree. So it goes with step A: whoever re-authors item 4 mounts it in the same list, after `rebase-step-a`.

## Checks to run after re-authoring
`🔬️asset-replay` (Rust and TypeScript), clipboard TypeScript test, rebase and images tests, image import and stream tests, a paste of the same picture twice (one stored asset).
