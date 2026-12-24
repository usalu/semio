# 🔭️ Node canvas at every level: harness, pictures, fixes (23/24 Dec 2026)

Short names: `DAG` = `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag`, `T` = this ticket folder.

## Harness

- `DAG/🧭️host/🧪️tests/🖼️scene-pictures/🦀️.rs` (test target `board_dag_host_scene_pictures`)
  - `the_whole_board_keeps_text_apart_at_forty_zooms`: all 30 fixture cases plus 7 state nodes (ok, selected, dimmed, queued, computing, error, blocked), wired, en and de, light and dark, 40 zooms. Judges the frame the host publishes: no two rows overlap, text 11 to 20 px, inside its node, no empty or lone "…", something drawn for every node from zoom 0.4, footprints apart and independent of zoom, draw list not truncated.
  - `canvas_scene_picture_sheets`: with `SEMIO_CANVAS_PICTURES` set, writes SVG sheets (engine draw list, rows on top, stand-in for the HTML slider) at 0.1, 0.25, 0.5, 0.7, 0.8, 0.86, 1.1, 1.56, 2 and 3.
- `T/levels-png.cjs`: rasterizes the sheets with the cached headless Chromium (`repo tools exec --light node -- levels-png.cjs <svg> <png>`).
- `DAG/🗃️model/🧪️tests/📐️layout-check`: new law that every kind has its own glyph and shows it at all six levels.
- Comments and frames are not engine nodes (the NodeGraph annotation layers draw them), so they are not in the harness.

## What ran

| run | what | result |
| --- | --- | --- |
| 1 | whole `dag-host` package | did not compile: 6 errors in `🎛️input` tests (`from_value_controlled`), not from this work |
| 2 | `board_dag_host_scene_pictures` | **2 passed**; 160 frames judged; 196 pictures, looked at (samples of minimap, far, overview, compact, fade, normal, detail, micro; en/de; light/dark) |
| 3 | same, after the fixes below | did not compile: `semio-os-io` half replicated (`🚪️io/🧭️route` missing), blocker g1-m22-133 |
| 4 | same | did not compile: value decode traits half replicated |
| 5 | same | **queued** for memory when this was written |

Never run: the DAG model tests (including `layout_check`), DAG graph, flow host, any TypeScript test or type check, the wasm build.

`T/levels-after-run.sh` is running detached (`nohup`): it waits for run 5, writes the pictures, then queues the DAG model tests (`rust-local/levels-model.log`).

## Pictures

`T/🗑️generated/levels/<en|de>-<light|dark>-<sheet>[-r<row>c<column>].png`, host log `levels/host.log`. **None are on disk now**: the run 2 set was removed before queueing the re-run. They reappear when run 5 finishes green.

## Fixed

Written before run 2, so compiled, checked and seen:

- Every kind has its own outline and glyph (`🗃️model/🔷️silhouette`), from minimap to micro, without colour. Hosts name call, loop, variable and artifact read/create/update through `DagNodeFacts.shape`; the rest follows from node kind and control. The flow host sets it (`🌊️flow/🖥️host/🧾️node-facts`, **not compiled**).
- Body, strip, minimap block, header rule, handles and wire width cross-fade between levels.
- A title ends in a short code instead of nothing, a port label in a dot; overview draws the icon before the mode word; an unpaintable operator icon falls back to a glyph.
- Error text also on hover below Detail. The HTML slider gets the node's opacity and disappears with its controls (`NodeGraph/🖼️dag-overlays`, not run).

Written after looking at run 2, **not compiled, not seen**:

- Footprint measured with the translated title (German nodes showed English abbreviations such as "New", "Tgl", "Date") and with control values (date and choice boxes were empty, slider read 42.2 for 42.25); " ?" of unresolved ports counted.
- Dimmed was a black block in the light theme: now ground fill, dashed outline.
- Blocked is a full dashed border (it looked like queued); errors known only from facts get the error border and hatch.
- Detail showed a dot instead of an output value that fits.
- Micro showed `!` as cardinality: now `1`, `0..1`, `0..*`, `1..*`.
- Empty image and screen frames show their glyph; the unresolved port cross no longer reaches into the label.
- Harness: control text centred instead of stretched.

## Painter audit findings not (fully) done

- Focus mark: not added. Machine g1-m07 has unreplicated mark painting with a `focused` tone (double outline, target glyph); a second ring would compete with it. Keyboard focus still has to be fed into it.
- Error text stays visible from Normal for a missing extension (`persistent`), as before.
- Row cache keyed on exact zoom and cloned per frame; full node scan while the index is behind: unchanged (performance, not appearance).
- Displays still cut at 40 characters; the layer also truncates by width with CSS.
- Date is produced (`FlowControlKind::Date`) and now has a glyph and a control mark.

## Seen and still open

- Compact nodes are mostly empty below the header (the header stays put so nothing moves between levels).
- At 0.1 glyphs are too small to draw; kinds differ by outline only, and several share one.
- Queued and computing are partial arcs on a still frame.

## Merge risk with g1-m07

Their `🧭️host/🏠️host-core-impl`, `🧭️host/🦀️.rs`, host state records and `🗃️model/🦀️.rs` differ from ours. This work also edits host-core (handle fade, wire width, cross size, two imports) and `🗃️model/🦀️.rs` (the `silhouette` module lines). If their files overwrite these, the build loses the `silhouette` export or the handle fade. `node-visual-paint` and `node-rows` are untouched there.
