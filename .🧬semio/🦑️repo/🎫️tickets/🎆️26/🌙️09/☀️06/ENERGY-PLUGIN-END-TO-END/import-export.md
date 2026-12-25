# Energy model import and export

Status on 2026-12-23: code and tests are written. No Rust or TypeScript has been compiled or run, because of the coordinator's build pause. Treat every Rust statement below as read and reviewed, not verified. `rustfmt` parses the changed files.

`E` is `✏️s/🔌️plugins/🔋️energy`, `A` is `E/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Built

- Localized reporting (`A/🚪️io/📤️export/📣️report`): every skip or approximation is a `Notice` with English and German text and the parameters `objectType` and `name`. It replaces `EpJsonDiagnostic`. The composer registry returns the notices as warnings.
- epJSON and plain JSON: the JSON import recognizes epJSON by its `Building` group and otherwise reads the native document. epJSON is registered as `s.stdio.json@rfc8259/epjson` (composer entry and capability row), so it does not take the plain JSON key.
- epJSON import: unknown types per object, unread fields, named schedules (before, every reference to a schedule not named `Schedule N` became schedule 0), `Schedule:Compact` with several periods, day types and `Until:` blocks, numeric data rows, zone lists, relative and clockwise geometry, zone totals converted to per-area loads, derived volumes, building shading.
- epJSON and IDF export: week and year schedules (before, refused, so every BIM energy export with a week schedule could not be simulated by EnergyPlus), spaces and building shading (before, silently dropped), real material roughness (before, always `Rough`), a notice for every unwritten collection, dangling interzone surfaces written as adiabatic. `Shading:Building:Detailed` added to the IDF dictionary.
- IDF import: an unsupported object type is skipped and named instead of refusing the whole file. A file without `Building` is still refused and names what was skipped.
- gbXML import (`A/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml`): SI conversion, zones, spaces, surfaces with adjacency and interzone pairs with reversed constructions, outward orientation, windows, shades, materials, constructions, window types, schedules, lights, equipment, people, infiltration from `Space/AirChangesPerHour`, thermostats, ideal loads, outdoor air.
- Editor: Open File takes `.idf`, `.epJSON`, `.gbxml` and `.xml`, recognizes the format by content, reads large files page by page and shows one localized notice with the count and the affected objects. An XML file that is not gbXML is refused whole with its own English and German message.
- Editor: epJSON is downloaded with "Export model" (format `epjson`), which names what the file does not carry. There is no separate "Export epJSON" command.

## gbXML 7.03 schema check

Checked against `GreenBuildingXML_Ver7.03.xsd` in the BIM fixtures (read only).

- `AirChangesPerHour` is a decimal on `Space` (and `Zone`). `InfiltrationFlow` holds only `BlowerDoorValue` and `Reference`. `InfiltrationFlowPerArea` is not in the schema, and no published version containing it is known here, so it is no longer read.
- `Space/AirChangesPerHour` becomes one air change infiltration per zone, weighted by space volume (plain mean, with a notice, when a volume is missing). No stated value means no infiltration and a notice, never 0. Every imported rate carries a notice that it is read as infiltration under natural conditions, for all files: the file does not say which program wrote it. `Zone/AirChangesPerHour` is reported as not carried over.
- `InfiltrationFlow` is reported and not converted.
- Other names the importer listed that the schema does not have, now removed: `Building/YearBuilt`, `Building/CADObjectId`, `Space/CADModelAzimuth`, `CADConstructionId`, `CADWindowTypeId`; `PeopleNumber` units `PeoplePerSquareM`, `PeoplePer100SquareM`, `PeoplePer1000SquareFt`; resistance unit `HrSquareFtTimeFPerBTU`. Every other element, attribute and reading of a child checked exists.
- Also corrected from the schema: `Vented` and `NaturallyVentedOnly` spaces were conditioned; `unit="Percent"` values were read as fractions; `Total` absorptances were applied as thermal; `Elevation/@unit` was ignored; `Custom` schedule days were dropped silently; missing `LPM`, `GPM`, `GPH`, `CubicMPerHourPerSquareM` and some area and volume units.
- The visible `Transmittance` of `WindowType` is read when present; 0.6 is assumed only when it is absent. The BIM fixtures do not yet contain it or `AirChangesPerHour`.

## The one framework change

The host could declare one extension per editor: `naturalFileFormatV1` (`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts`), `openWithCandidatesV1` (`🏛️ShellHost/🧭️open-with/🟦️.ts`) and `routePickedFileV1`, which refuses an unregistered extension. Added:

- An optional hidden argument `openExtensions` on an editor's Open File command (Rust: `declare_natural_open_extensions` in `🗂️natural-file-and-media-artifacts`, exported by `semio_plugin`).
- The file dialog accepts those extensions; an extension no format owns routes to the declaring editor (`openExtensionRouteV1`).
- An editor is offered for such an extension only while it is the hosted editor, or when no editor owns the format. Opening from any other editor is unchanged, and editors without the argument behave as before. One visible effect: with the energy plugin loaded, the file dialog also accepts `.epjson` and `.gbxml`.
- Tests: neutral cases in `🧪️tests/🧭️open-with`, and `🧪️tests/🔬️open-extensions` beside the Rust helper.
- Not covered: the native wgpu shell (`🧭️natural-route.rs`) does not read `openExtensions`; there the energy editor still opens only `.idf`.

## Not built

- No third-party gbXML file. The test `third_party_gbxml_files_open` is ignored with that reason; the slot is `🌿️gbxml/🧪️tests/🧫️fixtures/third-party/🔣️.json` (`name`, `file`, `source`, `licence`). This check is missing.
- No EnergyPlus run: it is not installed here. This check is missing.
- Picking `.xml` inside the energy editor shows a choice between the energy editor and the XML editor.

## Coverage

| Format | Import | Export | Reported losses | Tests written |
|---|---|---|---|---|
| Native text (`.energy`) | yes | yes | none, exact | round trip of 15 examples |
| Native JSON | yes | yes | none, exact | round trip of 15 examples |
| ZIP | yes | yes | none, exact | round trip of 15 examples |
| epJSON 25.2 | yes | yes | per object and field | round trip of 15 examples, foreign document, existing unit tests |
| IDF 25.2 | yes | yes | per object and field; object types outside the dictionary are skipped | round trip of 15 examples, unsupported object |
| gbXML 7.03 | yes | no | per element | imperial and air change fixtures, BIM box, stack and zoning, export to epJSON and IDF |

Known gaps: doors, windows in interior walls, HVAC other than ideal loads, daylighting, mechanical ventilation, humidistats and plant or air loops are reported, not carried. Windows with more than four corners from gbXML become rectangles. Holidays are not written to EnergyPlus files. The gbXML time zone is estimated from the longitude.

## Commands still to run, in order

```sh
M='✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.toml'
B='repo cargo --store=shared --configuration=prototype --'
$B test --manifest-path "$M" -p semio-s-artifact-energy-model-export --jobs 4
$B test --manifest-path "$M" -p semio-s-artifact-energy-model-import --jobs 4
$B test --manifest-path "$M" -p semio-s-artifact-energy-model-io --jobs 4
$B check --manifest-path "$M" -p semio-s-artifact-energy-model --jobs 4
$B test --manifest-path Cargo.toml -p semio-plugin-decl-natural-file-media --jobs 4
$B test --manifest-path "$M" -p semio-s-artifact-energy-model-editor --jobs 4
repo test-file '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧭️open-with/🟦️.ts'
repo test-file '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/💾️media-export-and-natural-files/🟦️.ts'
```

In zsh write `$B` as `${=B}` or spell the command out. Then typecheck the changed TypeScript of the renderer.

Also unverified: the artifact declaration accepts the new `epjson` subset claim; `Cargo.lock` picks up the new `stdio-xml` dependency of the import crate and the `examples` dev-dependency of the io crate; the committed BESTEST epJSON fixtures still match the exporter; the shell's Save still works now that the energy codec is declared binary (needed for paged reading).

## Run

| Command | Result |
|---|---|
| `python3 .../🌿️gbxml/🧪️tests/🔬️unit/🐍️.py --check` | pass: the expected values of the imperial and BIM fixtures, read with Python's XML parser and its own unit factors |
| `python3 .../⚡️epjson/.../🧪️tests/🔬️unit/🐍️.py` | pass: arithmetic of the foreign epJSON fixture |
| Static check of the BIM energy fixtures `room`, `pair`, `stack` | names unique and free of delimiters, interzone layers reversed and faces opposed, floors face down |

A first `cargo check` of the export and import crates was started before any edit and stopped when the pause began.

## BIM findings (no BIM file edited)

- No geometry or construction defect found in the three energy export fixtures.
- They use week schedules, which the energy exporter refused until this change.
- They carry no infiltration (documented as lossy in `🚪️io/📤️export/🔋️energy/🦀️.rs`, line 6), so an EnergyPlus run on them has none. Proposed: write the authored air change rate as an `Infiltration` entry.
- gbXML fixtures: `Surface` roof of `box` references `construction-unspecified` without layers or U-value (the importer assumes 200 mm concrete and says so); `WindowType` states no visible transmittance (assumed 0.6). Proposed: write a `Transmittance type="Visible"` in `🌿️gbxml/🎟️openings`, and a U-value for unspecified constructions in `🌿️gbxml/🎟️constructions`.

## Check in the browser

1. In the energy editor use Open File and pick an `.epJSON`, then a `.gbxml`, then a gbXML saved as `.xml` (choose the energy editor when asked). Each opens with one warning listing what was lost.
2. Pick an unrelated `.xml`: nothing is imported and the message says it is not gbXML, in English and in German.
3. Open an `.xml` while a different editor is hosted: no energy choice appears.
4. Run "Export model" with format `epjson`: the file downloads; on a BIM-derived model a notification names what was not written.
5. Open an IDF containing `Boiler:HotWater`: the warning names it. Save and reopen: no warning.

## Changed files

Under `A/🚪️io`: `🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml`, `🧪️tests/🔬️round-trip` (new), `📤️export/{🦀️.rs, 📣️report (new), ⚡️idf/{🦀️.rs, 🧬️.rs, 📚️.rs}, ⚡️epjson serializer: 🌉️bridge, 🏷️names, 🧬️encoder, unit test}`, `📥️import/{🦀️.rs, 📦️packages/🦀️rust/Cargo.toml, ⚡️idf/🦀️.rs, 🗂️any (new), 🔤️txt deserializer, ⚡️epjson deserializer with 🔎️audit and 🗓️schedules (new) and its tests, 📰️xml/🔖️1.0/🌿️gbxml (new)}`.

Elsewhere: `E/🗿️artifacts/🔋️model/{🦀️.rs, Cargo.toml}`, `A/✏️editor/🖥️editor-impl/🦀️.rs`, `A/✏️editor/📄️natural-file/🦀️.rs` (new).

Added for Open File and epJSON export: `A/✏️editor/{🎮️commands, 🧮️reduce-and-helpers, 🎛️retained-commands, 📚️examples-and-manifest, 🖥️editor-impl, 📄️natural-file, 🧪️tests/🔬️unit}`. Framework: `🗂️natural-file-and-media-artifacts` (helper and test), `🔌️plugin/🦀️.rs` (export), renderer `🧭️open-with`, `🧾️transfer-checkin-tutorial`, `📤️document-transfer-tabs/🔶️scope`, `🧪️tests/🧭️open-with`.
