# 🎬️ Scene lane report

## Built
- New crate `semio-s-artifact-stdio-dwg-scene` (`AC/🎬️scene`), registered in the DWG workspace `Cargo.toml`. API: `scene-api.md`.
- Projection of every `DwgEntityBody` variant the codec lane lists (`Opaque` draws nothing): nested inserts and MINSERT with base point, extrusion, ByBlock and layer-0 inheritance, cycle guard; dimensions through their block, else constructed; leaders; hatches (solid, gradient first colour, clipped dashed pattern lines); MTEXT runs with wrapping; layout paper outline and clipped viewports.
- Queries: hierarchical-grid index, `pick`, `region`, `snap`, `grips`, `bounds`, `length`, `area`, `visible`, scene `origin`, stepped build (`DwgSceneBuild`), incremental `update`, SVG and `preview_svg`.
- `✏️drawing/🖼️preview` removed (no callers left after the editor and viewer switched).
- Oracle: three.js (`🧪️tests/🔮️oracle/🟦️.ts`, `node 🟦️.ts --check`) writes `📏️measures.json`. ezdxf, shapely and kurbo are not available offline on this machine.

## Verification
- `node 🟦️.ts --check`: passes. `rustfmt --check` parses every module without an error.
- **The Rust crate has never been compiled, so no Rust test has run.** Every build waited for host memory (up to 30 min) or was cancelled. No timings are measured; no SVG of the real file exists or has been inspected.
- Coordinator review findings fixed, with regression tests (not yet run): `contains(*handle)`; hatch dashes iterate by integer cycle and bail out below float resolution, dots kept; `update` on a never-built scene does nothing.

## Next
`native-cargo.sh test --message-format short -p semio-s-artifact-stdio-dwg-scene -- --nocapture` (without `--locked` the first time: the new crate changes `Cargo.lock`), with `DWG_SCENE_SVG=<folder>` to write the SVG of the real file; rasterize with `qlmanage`. Timings need a release run (`--release`), where the 100,000-entity test asserts its limits.

## Not done / limits
- SHX fonts are not measured: text boxes use 0.85 × height per character.
- Linetype shapes/text inside patterns are not drawn; paper space linetype scaling covers viewports only.
- Perspective viewports are projected as parallel; non-rectangular viewport clip boundaries are clipped to the rectangle.
- MLINE, MLEADER, TABLE, images, wipeouts and 3D solids arrive as `Opaque` and are not drawn.
