# 📐️ b5: vector import/export faults (patch only)

`b5-vector-faults.patch`, `patch -p1 -F0 -E`, after the whole `apply-all.sh` list and `18`. `apply-all.sh` and `apply-b.sh` were not edited: list it in `apply-b.sh` as `2d:b5-vector-faults`.

## The four reported gaps, checked in code first
1. **DWG arcs over 180 degrees: already fixed** by `01-export-formats-and-styles` (`arc_bulge` takes `large_arc`). No code change; added a regression test (all four flag pairs, DXF and DWG, measured by resvg).
2. **Stroked outlines imported as black fills: confirmed.** DWG paths had no style; DXF lines in the default colour had none. Every outline now has a stroke and no fill; only faces, `SOLID`, solid `HATCH` and text fill.
3. **DWG page shift: confirmed in a narrower form.** Our own AC1024 pages keep their header size. Shifted were: files of other versions (their extents are recomputed, and arcs counted as whole circles, bulges not at all) and files whose `$EXTMAX` is unset or below everything drawn. Extents are now tight; such a page size is taken from the content and reported as `import.dwg.page-size` (en, de).
4. **SVG composer route refusing bad values: confirmed** (`transform`, `opacity`, `viewBox`, lengths, `clip-path`). Unreadable values stay authored text (Rust and TS), and the importer adjusts and reports them as on the text route (`import.valueIgnored`, `import.dataTruncated`).

## Also changed
- generation2d: `import.drawing.default-outline` is now reported when a CAD line states no width (it was "no paint"). Coloured lines without a width report it too.
- The typed-attributes fixture: `invalid` became `authored`, plus four rows. The old Rust assertion could not hold for its `points` and `d` rows.
- The SVG attribute owner check accepts authored text exactly where no typed value can hold it (it already rejected `width="auto"` on re-encoding).

## Independent checks
resvg (arc bounds, unfilled centre pixel, broken SVG), Saxes corpus test (TS), updated DXF fixtures also read by dxf-rs and ezdxf.

## Verified
- Applies with `-F0` to a scratch copy of the current list plus `18`; shares no file with `c1`, `c1b`, `c3`, `c4a`, `185`–`189`.
- Changed Rust parses with rustfmt; JSON parses.
- **Not compiled, type-checked or run**: no Rust or TS test, no ezdxf script.

## Open, seen on the way
- DWG export writes an elliptic arc (`rx ≠ ry`) as a circular bulge with `rx`.
- DWG import drops polyline widths (`DwgGeometry` carries none); such lines are hairlines.
- `decode_world_drawing` still discards notices.

## Second pass: review and the three open points (in the same patch file)
Stack A is applied to the live tree; the patch is now based on it plus stack B up to `18`.

- **Elliptic arcs in DWG** are `ELLIPSE` entities (touching halves of one ellipse join); with a stroke width they are flattened into the `LWPOLYLINE`. Found on the way, same function (`paths_to_dwg_drawing`): a curve inside a path left a straight chord across it, and `straightened` did not advance past a circular arc. Both fixed.
- **Line widths** survive DWG import: `DwgGeometry::LwPolyline` has `width`, written as the constant width (the export's `widths` side list is gone). Varying vertex widths take the first and report `import.dwg.width` (en, de).
- **`decode_world_drawing`** returns `Noticed`; gis and raster `deserialize_bytes` pass it on, and their composers turn notices into warning diagnostics (`Notice::warning`, "en / de").
- Tests: ellipse cases in the arc round trip and line width (resvg), ellipse entity, chord and closure, tapered width to the world reader, gis notice.

Verified: applies with `-F0` after `18` and after the whole `apply-b.sh` list; changed Rust parses with rustfmt, JSON parses. Not compiled or run.

Open: `apply-b.sh` still has to list `2d:b5-vector-faults` (after `18`; end of list works). The GIS and raster composers still swallow import errors and fall through to "no known read dialect".

## Gis split (Dec 23, 20:5x): b5 and b5g must land together
The four gismap file sections moved out of `b5-vector-faults.patch` into `b5g-vector-faults-gis.patch.held`, because another machine is removing gis DWG (deliberate, mid-change) and rewriting the gis DXF importer. `apply-b.sh` lists `2d:b5g-vector-faults-gis?`; the `.held` suffix makes the check skip it.
b5 changes `decode_world_drawing` to return `Noticed`, so without b5g the gis DXF importer does not compile. **Do not apply b5 alone.**
b5g still needs, once the peer's change has arrived: drop the DWG importer hunk and every DWG line in the other hunks; carry the `Noticed` change over the peer's new DXF importer (keep the peer's version otherwise) and its callers; then rename to `.patch`.
