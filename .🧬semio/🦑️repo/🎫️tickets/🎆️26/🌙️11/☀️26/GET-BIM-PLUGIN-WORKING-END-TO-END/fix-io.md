# Fix round: interchange io (IFC export, IFC import, BCF, energy export)

Root = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/` (abbreviated `io/`). No Rust was built; every fix is from reading code, fixtures and the log.

## IFC export

| Test | Cause | Fix |
|---|---|---|
| `ceilings` level ceiling extrusion depth; sloped "no extrusion" | Test searched the non-existent entity `IFCEXTRUSIONAREASOLID`; the writer (correctly) writes `IFCEXTRUDEDAREASOLID`. The sloped assertion passed vacuously. | Test uses `IFCEXTRUDEDAREASOLID` (2 places). |
| `ceilings` hole test (`left: 8, right: 1`) | The house already holds 7 profiles with voids (slab holes). Test counted absolute. | Counts the delta against the same model without the hole (`whole + 1`). |
| `frame` `beams_extrude_along_their_axis...` and `a_plain_beam_stays_a_swept_extrusion...` | The house beam `b-1` ends at the centre of column `c-1`, so the design joins and cuts it back and exports it as a brep with a `Beam` record (`beam()` in `🏗️frame/🦀️.rs`, `uncut` check; module docs say joined beams are breps). The ifcopenshell table agrees: `b-1` = 0.009561528, not area x 2 m. The tests predate the join. | Tests now use `with_free_beam`, which moves `b-1` clear of all columns, so they test the plain swept beam. Export code unchanged. |
| `frame` oracle volumes `assert_eq` | Committed table is rounded to 9 decimals, the report to 12, and the kernel differs from the analytic value around 1e-9 (c-lean 0.275491488 against 0.275491488634). | Per-key comparison with the oracle tolerance `1e-9 * max(|v|,1)`, same as the ceilings and walls cases. Keys still compared for equality. |
| `ifc4` project/library `IFCRELDECLARES` order | Order of two independent relations is the stage order (library stage runs before links). Test pinned the order. | Test sorts before comparing. |
| `projection` ceilings containment | Fixture puts `c-curved` and `c-diagonal-slope` on `st-first`. The test expected all four on `st-ground`. | Test asserts the two storeys separately. |
| `ramps` `no entry found for key` | `ramp_runs` has no node for a ramp on a missing storey (`on_storey` filter in `model-graph/🧭️plan`), test indexed it. | `runs.get(id).is_some_and(...)`. |

Files updated: `io/📤️export/🏗️ifc/🔲️ceilings/🧪️tests/🔬️unit/🦀️.rs`, `.../🏗️frame/🧪️tests/🔬️unit/🦀️.rs`, `.../📚️ifc4/🧪️tests/🔬️unit/🦀️.rs`, `.../🔬️projection/🧪️tests/🔬️unit/🦀️.rs`, `.../🛝️ramps/🧪️tests/🔬️unit/🦀️.rs`.

## IFC import

- `zoning` byte-stable and `energy` derived rows (same cause): the export writes `Pset_ZoneCommon.Reference` (= zone id) as a derived row, the importer read it back as an authored property, and the second export wrote it twice. Fix in `io/📥️import/🏗️ifc/🧬️data/🦀️.rs` `read_attached`: a `Pset_ZoneCommon.Reference` row equal to the element's own id is not user data (foreign values stay).
- `attach` `w-ceil` axis `y = 3.0000000000000018`: wall axis points went through the building rotation with float noise although the file stores 1e-9 reals. Fix in `io/📥️import/🏗️ifc/🧱️walls/🦀️.rs`: the mapped axis points are rounded to 1e-9 (the writer's precision, `writer/🦀️.rs:76`).
- `ceilings` (`back.ceilings.is_empty()`, `an_untyped_ceiling...`): tests searched `"=IFCCOVERING("` / `"=IFCRELDEFINESBYTYPE("`, but the writer and the committed fixtures write `#n= IFCxxx(` (with a space), so nothing was edited. Tests now match `"IFCCOVERING("` and `"IFCRELDEFINESBYTYPE("` (the type entity `IFCCOVERINGTYPE(` is not matched).

Files updated: `io/📥️import/🏗️ifc/🧬️data/🦀️.rs`, `io/📥️import/🏗️ifc/🧱️walls/🦀️.rs`, `io/📥️import/🏗️ifc/🔲️ceilings/🧪️tests/🔬️unit/🦀️.rs`.

## Energy export

- `the_house_is_written_with_its_roof_space_floating...`: the test used the svg testkit `house()`, the IFC house with no `space_conditions`, so the build rightly refuses ("no space with a thermal envelope"). The intended house (roof space `sp-a1` without conditions, all other spaces with) is the committed gbxml house. The test now loads `🧪️tests/🧫️fixtures/🌿️gbxml/🏠️house/📸️snapshot/🔣️.json` through `fixture_text!` (same depth as the neighbouring statics) with a local `house()`.
- `the_committed_files_are_the_current_export` (`🏠️room/🔋️model.json` drifted): NOT resolved. The failure message gives no diff and the fixture was last blessed in 7cfd33e7b906; without a build I cannot see what changed (suspect last-digit float noise in the vertex coordinates, e.g. `0.1499999999999999`, from the wall or room inference). Listed under bless, but the coordinator should diff the blessed result against the committed one before accepting it.

File updated: `io/📤️export/🔋️energy/🧪️tests/🔬️unit/🦀️.rs`.

## BCF

`the_committed_container_is_the_current_export_of_the_frame`: the zip entries are identical (same CRC32 and uncompressed size for `bcf.version` and `markup.bcf`); only the deflated sizes differ by a few bytes, so the compressor of the framework zip writer changed after the container was committed. No code change; bless.

## Bless list

- `io/📤️export/🔋️energy` `the_committed_files_are_the_current_export` (check the diff first, see above)
- `io/💬️bcf` `the_committed_container_is_the_current_export_of_the_frame` (writes `🧪️tests/🧫️fixtures/🚪️bcf/🏢️frame/issues.bcf`)

## Not resolved / notes

- After the walls importer rounding and the zone reference fix, `export_import_export` byte-stability of the zoned and attached models should hold; if the next cycle still differs, the first differing line is in the log of that cycle.
- `🏗️frame` `the_committed_frame_file...` and the other committed IFC files did not fail in this log; they are unaffected by my edits (no exporter code changed).
- Nothing created or removed; no temporary files or debug prints.
