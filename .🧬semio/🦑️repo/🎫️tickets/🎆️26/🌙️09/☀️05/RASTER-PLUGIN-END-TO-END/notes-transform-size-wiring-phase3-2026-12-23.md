# Wiring of transforms, canvas and image size, crop, clipping and view aids

Nothing Rust was compiled or run. Only the Bun config test ran (22 pass, 0 fail), before later edits by others.

## Done

- `setSizeOption` command and `RasterConfig.size_options` (schema leaves in Rust, GraphQL, Proto, JSON, TypeScript) hold the Canvas Size and Image Size form state.
- `RASTER_GEOMETRY_COMMANDS` (geometry crate) and `RASTER_VIEW_AID_COMMANDS` drive the app-assembly registrations; `RasterGeometryJobFactory`, proofs and job branch are in the app.
- Tools `transformMove` (q), `transformFree` (shift+t; `t` is reserved for the text tool), `transformCrop` (c): rows live in `modes/edit` as `RASTER_TOOL_DEFINITIONS`.
- Inspector: clipping toggle; View, Canvas Size and Image Size sections, mounted only for an empty selection (128-node document cap); at most 12 guides listed.
- Layer tree marks clipped layers with a description prefix and an icon.
- Wire and action-bridge law rows.
- `apply-inspector-sections.py` is the script that applied the inspector change. It has run; do not run it again.

## Open

1. Done: the inspector `properties` overflow. Properties, transform, mask, layer actions and colours are separate sections. Paint target `mask` shows the mask geometry and hides colours and filter; `pixels` shows only mask present and enabled. Move-into rows, then swatch rows, take what remains of the 128 nodes, so in the tightest case (masked layer, colour-balance filter, many groups) the recent or swatch row is left out. Windowed tree sections (`window_section`) would remove that limit but need the host's tree windows passed from `🖥️app`.
2. Done: the selection fixture states the paint target and the row count per section; a test covers a masked pixel layer with every filter.
3. Open: `🎚️config/🌱️initialization/🦀️.rs` (held by `rust-host`) must budget 60 instead of 33, both `copy_bytes` `+60` and `capacity_bytes:60`: brush, secondary and recent colour 21, paint target 6, filter 6, size anchor and filter 13, gradient shape and tonal range 14. `initialOwnedBytes` in `fixture.json` (26, read by no test found) is equally out of date.
4. wgpu Tab and Escape for paint2d not added: the Shell wgpu staging folder is held by `raster-s4a`.
5. `Cargo.lock` does not yet list the two new editor dependencies (`editor-commands-2`, `editor-geometry`).
