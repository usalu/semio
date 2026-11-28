# Fix report: exports, render world, examples

Nothing was compiled or run (brief rule). Every fix is read-verified.

## PDF font encoding (`cannot show "20.16 m²"`, sheets x5, tests-5 sheets:64, export-sheets commands)
- Cause: the WinAnsi table `WIN_ANSI_ENCODING` in the stdio.pdf font module listed codes 178, 179 and 185 as `bullet`. PDF 32000 Annex D / Windows-1252 has `twosuperior`, `threesuperior` and `onesuperior` there, so `FontCodec::encode("²")` found no code. I checked all 224 entries against cp1252 through the Adobe glyph list: only these three were wrong (127 bullet is correct).
- Fix: table corrected, no character substitution. `win_ansi` in the sheets writer already keeps U+00B2.
- Added test `the_win_ansi_table_shows_every_latin_1_symbol_by_its_own_byte` (encodes every Latin-1 symbol 0xA1..0xFF except soft hyphen, plus "20.16 m²").
- Files updated: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🔤️fonts/🅰️tables/🦀️.rs`, `.../🔤️fonts/🧪️tests/🔬️unit/🦀️.rs`.

## SVG style (`.sheet{font-family:sans-serif}`, incremental-tests)
- Cause: the style sheet had `.plan{font-family;font-size}`, but the root carries class `sheet` (views export) or `sheet-page` (sheets export) and `.plan` matched only plan views. The font size had been moved off `text{}` (a CSS rule overrides the `font-size` attribute of annotation texts), so inheritance from the root is right.
- Fix in `🚪️io/📤️export/🎨️svg/🎚️style/🦀️.rs`: `.sheet{font-family:sans-serif}` and `svg{font-size:3.2px}` (inherited by texts of both exports, still overridable by attribute).

## SVG notation counts (utilities-tests svg:207)
- Cause: wrong expectation. The committed oracle table `🚪️svg/🪧️notated/🔬️measure` (lxml) says dimension-line 7, dimension-text 8, tag-text 4, note-text 1, leader-line 1, leader-text 1. Test pinned an older smaller room (1,1,1,0 / 0,0).
- Fix: test now asserts (7, 8, 4, 1) and (1, 1). File: `🎨️svg/🧪️tests/🔬️unit/🦀️.rs`.

## SVG projection (tests-5, two lines)
- `a sampled area` (projection test): the test iterated every view of `compute_view_linework`, including the perspective camera view `v-3d`, which is not drawn and not in the oracle. Fix: iterate `is_drawn` views only. File: `📏️projection/🧪️tests/🔬️unit/🦀️.rs`.
- `v-elevation-east.lines` 2395 (oracle) vs 1196 (subject): not a bug. Commit 7cfd33e7b906 added `unique_strokes` to hidden-line removal (each interval drawn once, silhouette contours), which about halves the elevation lines. The oracle table is derived from the old committed svg, so it is stale. Resolved by bless plus regenerating the measure tables (see below).

## Drifted committed exports
All drift for a known reason, new output is right (style change above, `unique_strokes` in elevations/sections, other solid changes):
- svg: house, notated (blessed with the older `.plan{...font-size}` form), components, sheets `A-101.svg`, `A-901.svg`, `A-902.svg`, `sheets.pdf` (also the pdf is now writable at all).
- glTF: house.glb, components.glb: derived from element solids that other groups changed (walls, roofs, wall layout); cannot be attributed to one edit without running. Bless after the wall/roof fixes land.

## Render world `placed-demo`
- Cause: the rotation quaternion differed in the last ulp (0.24740395925452296 vs ...294); sin/cos is libm dependent and the fixture was blessed elsewhere. Positions are rounded in the vector, rotations were not.
- Fix: the Rust comparison uses a structural `near` (relative 1e-12) instead of `assert_eq!`; the TS oracle still reads the fixture unchanged (its unit-length check at 1e-12 keeps full precision). Also fixed `bless_the_world_fixture`, which wrote to `…/🧊️world/🧫️fixtures` (missing `🧪️tests/`), now `…/🧊️world/🧪️tests/🧫️fixtures/🔣️.json`. File: `🖌️render/🧊️world/🧪️tests/🔬️unit/🦀️.rs`.

## Examples
- `DegenerateProfile` (12 tests, one cause): the office beams `bm-canopy-1/2` use `bt-hea-300` with `Profile::Family`. `profile_polygon` returns an empty outline for family profiles (size comes from the family solids), so extents were (0,0) and the validity rule flagged every family profile. Fix in `🧬️schema/💡️inferences/⚠️diagnostics/📐️validity/🦀️.rs`: helper `without_size` skips `Profile::Family` for columns, beams and curtain mullions.
- `replaying the creates reproduces the committed example` (house, office): the replay never recreated `space_conditions` (11 and 28 records; demo has none), a collection without a create kind. Fix in `📚️examples/🧰️checks/🦀️.rs`: replay applies `SetSpaceConditions::stating(id, record)` per record (the constructor documented to recreate the record exactly), seeded if the kind were absent.
- `no authored view equals what the command makes` (house): the `createView` camera computes `target_height` as 3.9499999999999997 (sum of heights 2.4+2.8+2.7, halved); the asset had a hand-cleaned 3.95. The office asset already stores the raw float (8.299999999999999). Fixed the house asset: `🖼️assets/🏡️house/📸️snapshot.json` and `🗣️.dsl.semio`.
- house line 276 (`FireRating` source Own instead of Type): the test (since commit c44e964) expects the south wall to inherit `FireRating` from `wt-ext-37` and `LoadBearing` to come from the template default, but `w-g-south` stated both itself. Removed both own properties of `w-g-south` (IsExternal and the 0.18 ThermalTransmittance override stay) in snapshot.json and dsl.semio. Side effect: the example IFC fixtures and the schedule outputs that include the south wall properties change; bless list below.
- house line 83 (attic wall heights within 0.9..2.4): NOT resolved. `wall_layout.height` of attached walls follows the roof underside (`roofs::underside_pieces`); the same roof group already fails in wall-geometry (`r-gable.surface_area`). Attach logic itself is unchanged since October, so this should follow the roof fix; recheck after the wall-geometry cycle. If it stays, the expectation (gable walls rise to the ridge, far above 2.4 m for a 35 degree, 8 m roof) needs review against `🐍️.py` of the roof oracle.

## Bless list (coordinator: BIM_BLESS=1, then rerun the python `write` of each oracle to rebuild the `🔬️measure` tables)
- `🚪️io/📤️export/🎨️svg` tests: `the_committed_house_file_is_the_current_export`, `the_committed_notated_file_is_the_current_export`, `the_committed_components_file_is_the_current_export` (then oracle `export-bim-1-svg` write for house, notated, components; fixes `v-elevation-east.lines`).
- `🚪️io/📤️export/📄️sheets` test `the_committed_room_files_are_the_current_export` (A-101.svg, A-901.svg, A-902.svg, sheets.pdf; then the `🔬️measure-svg` and `🔬️measure-pdf` tables).
- `🚪️io/📤️export/🧊️gltf` test `the_committed_house_file_is_the_current_export` and the components glb equivalent (then the gltf measure tables).
- Maybe after the house property edit: the IFC/example fixtures under `🧪️tests/🧫️fixtures/🏢️ifc4/🏡️example-house` (not checked).
- Render world fixture needs no bless.

## Files
- Updated: the 9 files named above plus `🖼️assets/🏡️house/{📸️snapshot.json,🗣️.dsl.semio}`.
- Created/removed: none besides this report.
