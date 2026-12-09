# Raster Hot-Path Performance Audit

Static read-only audit, ranked by expected impact. R = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster`, S = `R/🏅️standards/🔖️1/🪆️subsets/✳️any`, P = `🧰️framework/🔨️modules/🗺️surface/🎨️paint`.

1. Stroke commit replaces the whole layer image: full compare, copy and SHA-256 per stroke, plus a full-canvas asset per history step (`R/🔨️modules/🏠️host/🧰️owned/🔲️pixel-publication`, `🔲️pixel-result`). Fix: dirty-rect `WritePixelRegion` commits, and tiles in the longer term.
2. The live preview re-rasterizes the whole accumulated stroke every 16-sample tick, which is O(N²) per stroke (`S/✏️editor/🎮️commands/🖌️paint-stroke/🧵️work/🦀️.rs:60,128-137`). Fix: rasterize only the new segment into a retained overlay.
3. Document sync or upload calls `composite.invalidate()` and recomposites every layer, and each job clones the layer tree (`P/🖥️raster-host/🦀️.rs:219-261`, `P/🧩️compositing/🦀️.rs:48,60`). Fix: per-layer revision cache and dirty-rect invalidation.
4. Composite completion clones the full canvas (`P/🧩️compositing/🦀️.rs:105`). Fix: move it or share it through `Arc`.
5. Cold `paint()` clones the canvas, builds a dense mask and does a full compare (`S/🧬️schema/🧬️mutations/🖌️paint-stroke/🦀️.rs:122,158,163`; `S/🧬️schema/🔺️diff/🖌️repaint-canvas/🦀️.rs:101`).
6. `diff` and `inverse` each call `paint()`, and `changed_region` scans the full canvas (`paint-stroke/🦀️.rs:175-262`).
7. Every tick clones the stroke and the gesture state, and compares them with `PartialEq` (`paint-stroke/🦀️.rs:202-207`, `🧰️framework/🔨️modules/🛠️tool-machine/🌊️gesture/🦀️.rs:89,226-265`).
8. Marquee dashes scale with zoom × perimeter, up to about 130k segments per frame (`P/🖥️raster-host/🦀️.rs:374-398`).
9. PNG decode on the host call path is synchronous, with no progress or cancellation (`P/🖥️raster-host/🦀️.rs:245-261`).
10. The composite advances inside scene build every frame, and the budget unit is unverified (`P/🖥️raster-host/🦀️.rs:326-330`).
11. The JSON undo bridge clones the snapshot on each step (`S/🚪️io/📝️text/🧬️mutations/🦀️.rs:442-523`). It has no live caller found.
12. Every commit reparses the whole document JSON (`P/📄️document-json/🦀️.rs:197-203`).
13. Strokes truncate silently at 2048 points (`P/✍️gesture/🦀️.rs:121`).

Already sound: budgeted pixel compute and result with cancellation, staged stroke work, chunked hashing, the cursor-based base64 import, camera-only pan and zoom via a shared `Arc` image, and O(1) image-key undo.
