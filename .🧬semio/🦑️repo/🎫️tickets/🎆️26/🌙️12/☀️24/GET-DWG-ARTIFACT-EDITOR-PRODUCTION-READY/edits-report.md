# 🧭️ Edits lane report (2026-12-24)

## State
**Nothing in this lane has been compiled or tested.** All files parse (`rustfmt`), and the Python oracle did not run. Treat every behaviour below as written, not verified.

## Written
- Mutation `edit-objects` (`AC/🧬️schema/🧬️mutations/✏️edit-objects`, variant `EditObjects`, binary tag 13): objects put, handles removed, owned-handle splices of block records, layer view, handle seed, current layer. Registered in the enum, `kind()`, `KINDS`, demo cases, json/graphql/proto/ts, the binary protocol and both oracle catalogs.
- `DwgDiff.objects` with composing `absorb` and exact `inverse`; `apply` now works in place and clones only changed fields.
- Crate `AC/🧭️edits` (`semio-s-artifact-stdio-dwg-edits`), API in `edits-api.md`: create, modify, curve, property, layer, block, layout and clipboard operations; typed faults with EN and DE.
- Tests: `🧭️edits/🧪️tests` (language-neutral fixtures, faults, laws including an encode/decode round trip, size bound, regressions) and `🔮️oracle/🐍️.py` (ezdxf and shapely).

`SetDrawing` is kept for whole-document replacement.

## Review findings (✂️shape)
Both reported panics are not reachable: `Curve::read` returns `Degenerate` when a polyline yields no piece, `Curve::part` refuses an empty part, and offset, fillet and chain keep pieces. A regression test pins it.
Found and fixed in the other modules: short coordinate rows panicked in grip drags (spline, leader, solid, 3D face); polar array of a vertex-less polyline produced NaN; a pasted layer naming itself as linetype recursed without end.

## Tests run
None. `repo cargo check` never reached my crates: first a wrong `workspace` path in my manifest (fixed), then an unresolvable `kurbo` lock entry, then capacity and lane-pool starvation, then the coordinator stopped the run. The combined `native-cargo.sh` run failed on the memory guard before compiling; my own `check -p …-edits` waited behind the scene test and I stopped it.
The oracle failed with `shapely was not found in the cache` (offline); no download was made.

## Next
1. `native-cargo.sh check --locked --message-format short -p semio-s-artifact-stdio-dwg-edits`, then `test` for `-edits`, `-mutations`, `-diff`.
2. Provision the declared `shapely` and `ezdxf` dependencies and run the oracle.

## Not done
- The encode/decode law may fail where the codec lane's writer does not yet cover a type or a true colour.
- Feature files were not extended (they only cover `set-version-info`); no committed before/after fixtures under `AC/🧪️tests`.
- `delete_layout` refuses the active paper space; `purge_unused` covers blocks and layers only.
- Arbitrary extrusions are refused; trim and extend do not use ellipses or splines as edges; offset does not clean self-intersections.
- The schema catalog was not regenerated.

# Review pass (2026-12-24, in /private/tmp/dwg-next)

**Nothing here has been compiled or run.** Every changed file parses (`rustfmt`); signatures were checked by reading.

| Item | Verdict | Change |
|---|---|---|
| 1 dash pattern | fixed | odd run count merges the last run into the first before rotating |
| 2 POINT / 2D vertex, extrusion −Z | POINT: no defect (WCS, map applied directly). 2D vertices: fixed | vertices are mapped with the parent's flipped map; grip drag writes OCS and skips spline frame vertices |
| 3 insert on OFF layer | fixed | `appearance` resolves paint/linetype/lineweight apart from visibility |
| 4 widths in trim/offset/join/fillet/extend | fixed | `Piece.width`, constant or per-vertex on write |
| 5 constant against per-vertex width, FILLMODE off | fixed | any per-vertex width beats the constant (DXF code 43); outlines are stroked without fill |
| 6 PSLTSCALE | fixed | dash scale 1 when on, viewport scale when off (was inverted) |
| 7 draft reorder/erase, remove/put | fixed | `erase`/`adopt` update a reordered list; `put` cancels `remove`; adopt-then-erase |
| 8 identical put and splice inverse | fixed | `inverse` |
| 9 angular decimals | fixed | DIMADEC, stored in the field named `units.alternate_decimal_places` (codec lane: rename) |
| 9 MTEXT `\c` | no defect | BGR was already handled; fixture added |
| 9 mirrored text | fixed | TEXT and MTEXT, MIRRTEXT 0 and 1; scene no longer reverses the slant of backward text |
| 9 explode attributes | fixed | attribute definitions stay (all of them), attribute values are not turned into text |

Item 10, fixed: heights (z) follow scaling for circles, arcs, inserts and elevations; hatch pattern origins move with the hatch; mirrored inserts keep their representation under moves and MINSERT column spacing mirrors; copies drop hatch boundary and leader annotation handles; extending an arc cannot pass a full turn; insert grip drag, position, rotation and scale carry attributes; new attributes keep their definition's layer unless it is `0`; the active layout can be deleted; deleting a block drops nested insert back-references; pasting anonymous blocks no longer fails or binds by name, pasting a block into itself is refused, dimension styles bring text style, arrows and linetypes; purge covers linetypes, text and dimension styles and keeps dimension arrow blocks.

Open: there is no crossing-window STRETCH operation (only grip drag); hatch grips and radial, angular and ordinate dimension point grips are not editable; `ConstantWidth` does not apply to heavy 2D polylines; purge relies on `referenced_handles` for opaque objects.

Tests added: `🧭️edits/🧪️tests` (unit), `🔺️diff/🧪️tests`, and `🧪️tests` with fixtures under `🎨️style`, `🏗️project`, `📐️dimension`, `🔤️text`.

To confirm: `check`/`test` for `-edits`, `-diff`, `-scene`; the edit tests that write and re-read the file (`committed`) with the active-layout case.
