# 📐️ 18: DXF import keeps what real files hold (patch only)

`18-dxf-import.patch`, `patch -p1 -F0`, after the whole `apply-all.sh` list and `17`. `apply-all.sh` was not edited: append `2d:18-dxf-import`.

## Added
- `LWPOLYLINE` (bulges, closed, constant width), `INSERT`/blocks (nested, scale, rotation, arrays, base point, layer 0 and ByBlock inheritance, `ATTRIB`), `HATCH` boundaries (polyline and line/arc/ellipse/spline edges; solid fills even-odd), `MTEXT` (lines, attachment, rotation), fit-point splines (cubic through the points), colours (ACI, true colour, ByLayer, ByBlock), off and frozen layers as hidden, mirrored and tilted entity planes.
- The snapshot codec already retained these entities verbatim; its only change is skipping a byte order mark.
- Notices `import.dxf.*` (en, de) for everything adjusted or left out; nothing is refused. `drawing_from_dxf_reporting`, `deserialize_noticed`, `decode_drawing` carry them.
- generation2d uses these notices; a coloured line without a stated width gets the hairline instead of 1 unit.

## Round trip with our DXF export
- Kept: layers and visibility, canvas size, lines and bulged arcs, circles, solids, widths, text placement.
- Found and fixed: the writer stated no colour for text (now group 62 unless default).
- Inherent in the R12 writer, unchanged: colours quantised to the colour index, `CIRCLE` has no width, curves are sampled.

## Cases and independent comparison
- `…/dxf/🔖️r12/✳️any/🧫️fixtures/🔣️.json`: lwpolyline, insert, hatch, mtext, spline, colours, in a plain line notation.
- Unit tests compare points and colours with **dxf-rs 0.6** (new dev-dependency; needs a lock refresh). dxf-rs reads no `HATCH`.
- `🧪️tests/🐍️.py` compares all cases, hatches included, with **ezdxf** (`uv run --with ezdxf==1.4.5 python -I 🐍️.py`). ezdxf is not installed here: **never run**, and no runner is wired.
- Export round trip: one new test in the drawing export tests.

## Verified
- Applies with `-F0` to a scratch copy of the current list plus 17; changed Rust parses with rustfmt.
- The importer was type-checked and run with `rustc` against hand-written stand-ins of its dependencies; the fixture is its output, checked by hand. Not a build of the real crates.
- Not compiled or run: the real crates, all unit tests, the dxf-rs calls, generation2d and export changes.

## Open
- `decode_world_drawing` (gis, raster) still discards notices.
- Not read: `DIMENSION`, `LEADER`, `POINT`, `3DFACE`, polyface meshes (the typed `POLYLINE` loses flag bits, so a mesh is drawn as a chain), lineweights, hatch patterns, line types.
- Aligned text uses an estimated glyph width (0.6 of the height); multiline text is not wrapped.
- A frozen layer of an `INSERT` does not hide the block's content on other layers.
- Reading stays one synchronous step: no progress or cancel inside it.

## Review by a second reader (careful reading, nothing compiled or run)
- No fix needed; the patch is unchanged.
- Applies with `-F0` to a scratch copy of the current `apply-all.sh` list. Shares no file with the `185`–`189` patches, so it can be listed in `apply-b.sh` as `2d:18-dxf-import` (not edited).
- Checked against the patched tree: signatures, imports, match arms, struct literals, `Notice::new`, existing unit tests.
- dxf-rs 0.6.0 fields used by the tests (`color_24_bit`, `extrusion_direction`, `fit_points`, `Insert` rows/columns) match docs.rs; the crate is not in the local cargo cache, and the ✏️s lock needs the refresh.
- Recomputed by hand: bulge arcs, arc placement under affine maps, page mirroring of texts, OCS planes, nested/arrayed `INSERT`, ByBlock/layer-0 inheritance, the fixture cases, the generation2d DXF cases, the export golden (black text still states no colour).
