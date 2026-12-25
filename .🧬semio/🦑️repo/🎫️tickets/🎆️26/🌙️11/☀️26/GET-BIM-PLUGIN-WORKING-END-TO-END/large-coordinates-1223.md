# Large coordinates: measures, IFC import, DXF underlays (2026-12-23)

Copy `~/.frz/features1223-r1`. **Nothing was compiled and no Rust test was run.** Checked: the Python reference passes (`python3 -I …/🧪️tests/📍️origin/🐍️.py check`), every Rust file newer than the first apply script parses with `rustfmt`, and `git apply --check` accepts the framework patch on the live tree. File list for `🚪️io`: `large-offset-files.md`.

## Not in the copy: apply to the live tree

`large-coordinates-1223-framework.patch` (the copy holds no `🧰️framework`):

- `📐️geometry/➰️loops` `signed_area` and `centroid` measure from the first vertex.
- `📐️geometry/🕸️mesh` `signed_volume` measures from the first corner.

Without it, the new rings test fails at the national offset, and BIM code that uses `loops` (spaces, roofs, roof forms, wall attach, coverage, IFC frames) stays wrong there.

## Measures

Measured from the ring's own origin: outline validity, `set-site`, `create-space`, `set-space`, sun shadows, energy envelope, view cut, components, detailing scallops, wall joins, stairs, wall openings' moment, wall sweeps, gestures plane, drafted annotation, plan picking, SVG ring area, gbXML and render-envelope area vectors, quantity group volumes, MEP prism orientation. Near the origin results differ only in the last bits.

## IFC import

- Every site's georeference is `IfcMapConversion` (else its `ePSet` sets) composed with the world coordinate system and the site placement, including rotation; true north is turned back by the same angle.
- No conversion and a placement 10 km or more away: a georeference with CRS `unknown`.
- A nearer offset without a georeference is reported as not kept (EN/DE).
- A file without a building now places the default building at the site, so the offset is not counted twice.
- A conversion without a projected CRS is kept as `unknown` instead of being dropped.

## DXF underlays

Only DXF with a unit in the file is placed by coordinates:

1. Lands near the window as local coordinates: unchanged.
2. Site has a georeference that puts it within 1 km: placed through it.
3. Drawing 10 km or more from its origin, no georeference: the gesture also sets one (`unknown`), whole metres, so the drawing is centred and later drawings align.
4. Otherwise: centred as before, with a notice when it is far. The file coordinates stay in the content.

Replacing a far drawing with a new version keeps the file coordinates where they were. Six EN/DE notices; the "re-centred" one is `bim.underlay.imported-far`.

## Fixture and tests

`🧪️tests/📍️origin/` (schema, Python reference), `🧪️tests/🧫️fixtures/📍️origin/🔣️.json`: rings at 0 and 2,600,000 / 1,200,000, six IFC site cases, four drawings. Rust tests appended to the components, IFC import and underlay unit tests.

## Open

- **Units:** the IFC importer treats lengths as metres. A millimetre file without a map conversion would store an `unknown` georeference 1000 times too large. Left to the unit-handling session, as instructed.
- A large offset in the *building* placement still stays in `Building.origin` (not lost).
- glTF export stores positions as `f32`: about 0.25 m resolution at 2,600,000. Not changed.
- PDF underlays and pictures carry no map coordinates and behave as before.
- The new viewer dependency on the georeference crate changes `Cargo.lock` and the crate graph.
