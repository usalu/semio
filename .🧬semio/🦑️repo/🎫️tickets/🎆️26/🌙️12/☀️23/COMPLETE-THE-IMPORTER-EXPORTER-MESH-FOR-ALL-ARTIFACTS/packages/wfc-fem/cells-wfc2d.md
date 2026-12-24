# wfc 2d and grid2d cells (agent wfc2d)

State is `written` until a test run proves it. Fleet: skipped on this machine (network-volume consent prompt holds the shared fleet store), so tests run locally or on the fleet after the coordinator refreshed the locks (requested).

| artifact | format | direction | state | evidence |
| --- | --- | --- | --- | --- |
| wfc 2d | json, txt | import + export | written | declared and mounted (`mesh-matrix.py`: complete); not run |
| wfc 2d | svg, png, pdf, dxf, dwg | export | written | declared and mounted (`mesh-matrix.py`: complete); not run |
| grid2d | json, txt | import + export | written | declared and mounted (`mesh-matrix.py`: complete); not run |
| grid2d | svg, png, pdf, dxf, dwg | export | written | declared and mounted (`mesh-matrix.py`: complete); not run |

## n/a (both wfc 2d and grid2d)

"import svg": "a picture holds rectangles and colours, not the slots, tile alphabet, adjacency rules or weights of a WFC problem"
"import png": "a raster picture holds pixels only, not the slots, tile alphabet, adjacency rules or weights of a WFC problem"
"import pdf": "a page holds drawn shapes only, not the slots, tile alphabet, adjacency rules or weights of a WFC problem"
"import dxf": "DXF entities hold geometry only, not the tile alphabet, adjacency rules or weights of a WFC problem"
"import dwg": "DWG entities hold geometry only, not the tile alphabet, adjacency rules or weights of a WFC problem"

## 2026-12-24 02:30, mounts merged with g1-m17's hubs

wfc 2d `🚪️io/🦀️.rs` had been replaced by g1-m17's `🌉️hubs` version; grid2d and bitmap had lost the `🌉️hubs` mount. Both sets are now mounted and registered in all three (`orphans.py 🀄️wfc`: 0). In wfc 2d the txt rows are implemented and registered by `io::hubs`; the txt leaf files re-export them. Test run for wfc 2d submitted, no result yet. Never compiled so far.

Fleet run of the wfc 2d lib tests (g1-m16, about 02:45): failed in framework value crates on the worker (`field_nests` / `forwards_child` trait members missing, 34 errors) before reaching wfc code. No cell is proven yet.

Resubmissions of the wfc 2d lib test until about 04:10: no fleet worker accepted the job within 60 minutes (memory / headroom / replica-behind refusals). No cell is proven yet.

Open state: wfc 2d and grid2d are written and mounted (`orphans.py`: 0, `mesh-matrix.py`: complete), never compiled or tested. Last wfc 2d submission exited 75 without a test run. Next: run `◻️2d/…/🚪️io/🧪️tests/🔬️unit/🦀️.rs` on the fleet, fix errors, then grid2d.
