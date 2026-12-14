# Later House space quantities

[IfcOpenShell and Shapely oracle](verify-house-later-space-measures.py) passes for all six spaces against both retained IFC4 captures. The table lists published IFC values; the independent polygon measurements read quantized coordinates and were compared within 1e-6. They are not unrounded source binary64 values. The opening deduction is independently reconstructed from captured IFC extruded opening placements and room edges within 1e-6; this does not execute the paid Rust source.

| Ordinal | Space | Outline points | Gross floor area | Gross perimeter | Clear height | Opening deduction |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 6 | sp-g4 | 907 | 30.286725362 | 22.156778552 | 2.4375 | 16.11 |
| 7 | sp-g5 | 4 | 16.58015625 | 17.65 | 2.2875 | 7.83 |
| 8 | sp-u1 | 6 | 20.40171875 | 21.885 | 2.4 | 9.375 |
| 9 | sp-u2 | 4 | 4.23030625 | 8.57 | 2.4 | 2.04 |
| 10 | sp-u3 | 907 | 27.413850362 | 21.216778552 | 2.265461575 | 8.73 |
| 11 | sp-u4 | 4 | 19.81978125 | 18.71 | 2.2875 | 6.75 |

The warm IFC writer rounds each final real to 1e-9; the raw source positions and intermediate area sums remain unavailable from these captures. For ordinal 10 the selected ceiling is raked and published net ceiling area 27.434351629 differs from net floor 27.413850362. Other selected flat ceilings may still require exact covered-area arithmetic before final rounding.

The private selected-flat-ceiling contour donor binds the typed selected-ceiling ordinal, accepts only a four-point axis-aligned flat contour without holes, and lends normalized points one at a time for a future paid region intersection. It does not itself measure covered area, authenticate the upper slab slope, or cover raked ceilings; it has not been compiled or run.

The private alpha coverage owner consumes the common typed room outline, selected flat ceiling contour, and complete zero-column census. It streams one point per turn into the same Nonzero BooleanJob intersection and measures the single positive hole-free result contour in output order. It refuses clockwise room input, holes, extra result contours, slopes and columns. It has not been compiled or run. [Independent IFC/Shapely coverage](verify-house-ground-ceiling-coverage.py) confirms that the two ground intersections each have one hole-free polygon in both retained captures: living coverage 28.64300625000001 and kitchen coverage 16.44800625000001. These are decimal-quantized captured geometry, not exact source parity evidence.

[IfcOpenShell vector oracle](verify-house-later-space-vectors.py) confirms both retained IFC captures have the following eight ordered published values (height, gross floor, net floor, gross volume, gross perimeter, gross wall, net wall, net ceiling):

- 6: [2.4375, 30.286725362, 30.286725362, 73.82389307, 22.156778552, 54.007147719, 37.897147719, 30.286725362].
- 7: [2.2875, 16.58015625, 16.58015625, 37.927107422, 17.65, 40.374375, 32.544375, 16.58015625].
- 8: [2.4, 20.40171875, 20.40171875, 48.964125, 21.885, 52.524, 43.149, 20.40171875].
- 9: [2.4, 4.23030625, 4.23030625, 10.152735, 8.57, 20.568, 18.528, 4.23030625].
- 10: [2.265461575, 27.413850362, 27.413850362, 62.105024629, 21.216778552, 48.065796562, 39.335796562, 27.434351629].
- 11: [2.2875, 19.81978125, 19.81978125, 45.337749609, 18.71, 42.799125, 36.049125, 19.81978125].

[Upper coverage oracle](verify-house-upper-ceiling-coverage.py) checks the selected authored ceiling contours and IFC space polygons in both captures. The master ceiling is a positive-oriented four-edge rectangle without holes with slope 0.04 radians; its room intersection area is 25.6095 and applying the warm cosine formula reproduces the rounded net ceiling. The child ceiling is a positive-oriented flat rectangle without holes; its intersection area is 19.512. These Shapely calculations use quantized IFC coordinates, not unrounded source coordinates.

A private replacement for the flat-only selected contour proof accepts a finite raked slope and lends its source-authenticated warm tilt factor along with the normalized plan points. It still restricts the plan to a four-edge axis-aligned rectangle without holes and has not been compiled or run.
