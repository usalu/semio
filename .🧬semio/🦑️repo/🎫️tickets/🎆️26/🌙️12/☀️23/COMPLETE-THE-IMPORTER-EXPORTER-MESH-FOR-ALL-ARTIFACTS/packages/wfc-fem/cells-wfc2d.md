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
