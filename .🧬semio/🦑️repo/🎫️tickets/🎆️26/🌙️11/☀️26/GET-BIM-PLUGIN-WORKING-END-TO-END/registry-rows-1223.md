
## Item 28: DXF export of sheets

Paths relative to `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model`; `A` = `🏅️standards/🔖️1/🪆️subsets/✳️any`.

1. `Cargo.toml` (workspace members):
   `    "🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📄️sheets/🖋️dxf/📦️packages/🦀️rust",`
2. `A/✏️editor/📦️packages/🦀️rust/Cargo.toml` `[dependencies]`:
   `semio-s-artifact-bim-model-sheets-dxf = { path = "../../../🚪️io/📤️export/📄️sheets/🖋️dxf/📦️packages/🦀️rust" }`
3. `A/✏️editor/🎮️commands/📄️export-sheets/🦀️.rs`:
   - use: `use semio_s_artifact_bim_model_sheets_dxf::standards::v1::subsets::any::io::export::sheets::dxf;`
   - line 30: `pub const FORMATS: &[&str] = &["svg", "pdf", "dxf"];`
   - doc of line 29: `/// 🧾️ The formats of a sheet export: one sheet as SVG or DXF, the set as PDF.`; field docs `format`: add ``or `dxf` (one sheet)``.
   - `SheetsJob::fraction`: `if self.pages.only.is_some() || self.pages.format != "pdf" { 1 } else { snapshot.sheets.len() }`
   - `SheetPages::targets`: replace arm `(None, "svg")` by `(None, "svg" | "dxf")`.
   - `SheetPages::write`, before `if self.format == "svg" {`:
     ```rust
     if self.format == "dxf" {
         let id = &targets[0];
         let document = dxf::sheet_dxf(inferred, id, self.labels.as_ref().unwrap()).ok_or_else(|| fault("bim.export.sheet-missing", format!("the sheet '{id}' has no layout")))?;
         let number = snapshot.sheets.get(id).map_or("sheet", |row| row.number.as_str());
         return Ok(Advance::Done(Output { filename: format!("{name}-{}.dxf", sheets::file_stem(number)), mime_type: "image/vnd.dxf", data: document, encoding: None, notes: Vec::new() }));
     }
     ```
4. `A/✏️editor/📋️manifest/🦀️.rs` line 86: `formats(&["pdf", "svg", "dxf"])`.
5. `A/✏️editor/🗣️terminology/🔍️review-and-schedule-labels/🦀️.rs`:
   - after `export_sheet_svg`: `    export_sheet_dxf: "Sheet as DXF", "Blatt als DXF";`
   - `cmd_export_sheets_describe`: `"Writes one sheet as an SVG or DXF file, or the sheet set as one PDF file with a page per sheet, as a cancellable job and hands the shell one download.", "Schreibt ein Blatt als SVG- oder DXF-Datei oder den Blattsatz als eine PDF-Datei mit einer Seite je Blatt, als abbrechbare Aufgabe, und übergibt der Oberfläche einen Download."`
6. `A/✏️editor/🎛️chrome/🦀️.rs` line 305, in the `vec!` after the svg entry: `export("dxf", Some(shown.as_str()), labels.export_sheet_dxf.as_str(), "dxf"),`
7. `A/✏️editor/🧪️tests/⌨️completeness/🦀️.rs` line 577: `for format in ["svg", "pdf", "dxf"] {`

## Item 23: sun study (`semio-s-artifact-bim-model-sun`, uncompiled)

`A` = the `✳️any` subset. `S` = `A/🧬️schema/💡️inferences/☀️sun`.

### Workspace
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml`, `[workspace] members` (not the repo root: it excludes this workspace): add `"🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/☀️sun/📦️packages/🦀️rust",` (needed until a crate depends on it by path).
- `Cargo.toml` of each consuming crate (the one mounting `A/🖌️render/🗺️plan`, the one mounting `🧊️world`, the editor, the viewer): `semio-s-artifact-bim-model-sun = { path = "<relative>/🧬️schema/💡️inferences/☀️sun/📦️packages/🦀️rust" }`.
- Imports: `semio_s_artifact_bim_model_sun::standards::v1::subsets::any::schema::inferences::sun::{Location, Setting, path, shadows}`.

### Window config (field tables of the 3D and plan windows, `A/✏️editor/🎚️window-config` and viewer `🎚️config`)
    sun_enabled: bool = false;
    sun_date: String = "2026-06-21".to_string();
    sun_minutes: f64 = 720.0;
    sun_utc_offset: f64 = 0.0;
    sun_path: bool = true;
    sun_shadows: bool = true;
`Setting` is built from these six. The command that first enables the study writes `sun::nominal_utc_offset(site.longitude)` into `sun_utc_offset`.

### Command `set-sun-study` (mutation table, args bridge, manifest, menus, play-app)
- Window-config command of the 3D and plan windows with optional `enabled`, `date`, `minutes`, `utcOffset`, `path`, `shadows`; refuses a date `Date::parse` rejects, minutes outside 0..1440, offset outside -720..840.
- UI: toggle, date field, time slider (step 15 min), offset field, two toggles; a status text with azimuth, altitude, sunrise, sunset, or polar day / night, and "no site" when the model has no site.

### Terminology (en, de)
    sun_study: "Sun study", "Sonnenstudie";
    sun_date: "Date", "Datum";
    sun_time: "Time", "Uhrzeit";
    sun_utc_offset: "UTC offset (min)", "UTC-Abweichung (min)";
    sun_path: "Sun path", "Sonnenbahn";
    sun_shadows: "Shadows", "Schatten";
    sun_azimuth: "Azimuth", "Azimut";
    sun_altitude: "Altitude", "Sonnenhöhe";
    sun_sunrise: "Sunrise", "Sonnenaufgang";
    sun_sunset: "Sunset", "Sonnenuntergang";
    sun_polar_day: "Polar day", "Polartag";
    sun_polar_night: "Polar night", "Polarnacht";
    sun_computing: "Computing shadows", "Schatten werden berechnet";
    sun_no_site: "Add a site with latitude and longitude", "Standort mit Breiten- und Längengrad anlegen";
Cardinal letters come from `path::CARDINALS` (`E` / `O`).

### Location (`A/🖌️render/🦀️.rs`)
Site of the drawn building (`snapshot.buildings[storey.building].site`, else the first site): `Location { latitude: site.latitude, longitude: site.longitude, true_north: site.true_north }`. `true_north` is radians, as the IFC writer reads it.

### 3D window (`A/🖌️render/🧊️world/🦀️.rs`)
- `WorldView` gains `sun: Option<SunPosition>` and `true_north`. In `framed()` replace `&WorldSunConfig::default()` by `WorldSunConfig { enabled: true, azimuth, elevation, ..Default::default() }` with `(azimuth, elevation) = sun::world_sun_angles(&position, true_north)`; keep the default without a study or below the horizon.
- Shadows: `shadows::Casting::new(&position, true_north, ground)`, then per drawn solid `add_mesh(world_positions, &solid.indices)`, where each vertex is rotated about z by `placement.rotation` and translated by `placement.{x,y,z}`; `ground` is the world z of the level-0 storey. Each trapezoid becomes two triangles at `ground + 0.005` in one extra mesh `sun:shadows` plus its instance (no `interactionId`), appended like the envelope overlay in `overlays_of`.
- Sun path: centre = plan centre of `world_bounds` at `ground`, radius = 0.75 × largest extent; `path::dome(sky, …)` per curve point, drawn as thin ribbons in one mesh `sun:path`, the current sun as a small octahedron.

### Plan window (`A/🖌️render/🗺️plan/🦀️.rs`), ground storey only
- Shadows first (under the linework): one closed record per trapezoid, id `sun:shadow`, points through `canvas_point`, fill `Colour::Ink(Ink::Foreground, 0.18)`, no stroke (`Paint` is private, so the builder belongs in this file).
- Diagram above: `path::Projection::Stereographic.plan(sky, true_north, centre, radius)` per curve, month curves `Ink::Warning`, hour curves `Ink::Muted`, horizon circle, cardinal letters, the current sun as a dot.
- Sheets (`Medium::Paper`) use literal grey `[0.0, 0.0, 0.0, 0.15]`.

### Jobs (inference session / tool job)
`PathJob::step(256, …)` and `UnionJob::step(4096, …)` per tick; publish the pieces of each tick, show `progress()`, drop the job when the setting, site or solids change (that is the cancellation). Cache the path by (location, year, offset) and the shadows by (solids revision, sun).

## Item 22: calculated schedule columns (`semio-s-artifact-bim-model-calculated-columns`, uncompiled)

`A` = the `✳️any` subset. `C` = `A/🧬️schema/💡️inferences/🧾️calculated-columns`.

- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml`, `[workspace] members` (not the repo root: it excludes this workspace): add `"🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧾️calculated-columns/📦️packages/🦀️rust",` (needed until a crate depends on it by path).
- `Cargo.toml` of each consumer (schedule window, sheet schedule, CSV export), after the schema field exists: `semio-s-artifact-bim-model-calculated-columns = { path = "<relative>/🧬️schema/💡️inferences/🧾️calculated-columns/📦️packages/🦀️rust" }`.

## Item 26: IFC material colours and quantity check

Paths relative to `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model`; `A` = `🏅️standards/🔖️1/🪆️subsets/✳️any`. Apply all rows together; 1–4 need the new crates of 1.

1. `Cargo.toml` (workspace members):
   ```toml
       "🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🎨️styles/📦️packages/🦀️rust",
       "🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🏗️ifc/📐️quantities/📦️packages/🦀️rust",
   ```
2. `A/🚪️io/📤️export/🏗️ifc/📦️packages/🦀️rust/Cargo.toml` `[dependencies]`:
   `semio-s-artifact-bim-model-ifc-styles = { path = "../../🎨️styles/📦️packages/🦀️rust" }`
3. `A/🚪️io/📤️export/🏗️ifc/🦀️.rs`, body of `finish`, replace `(export.ifc.finish(head), notes)` by:
   ```rust
   let schema = export.ifc.schema;
   let colours: Vec<semio_s_artifact_bim_model_ifc_styles::Colour> = model
       .materials
       .iter()
       .filter_map(|(id, material)| export.links.material_defs.get(id).map(|instance| semio_s_artifact_bim_model_ifc_styles::Colour { material: *instance, name: material.name.clone(), rgb: [material.color.r, material.color.g, material.color.b] }))
       .collect();
   let mut document = export.ifc.finish(head);
   semio_s_artifact_bim_model_ifc_styles::apply(&mut document, schema.modern(), &colours);
   (document, notes)
   ```
4. `A/🚪️io/📥️import/🏗️ifc/📦️packages/🦀️rust/Cargo.toml` `[dependencies]`:
   ```toml
   semio-s-artifact-bim-model-ifc-styles = { path = "../../../../📤️export/🏗️ifc/🎨️styles/📦️packages/🦀️rust" }
   semio-s-artifact-bim-model-ifc-quantity-check = { path = "../../📐️quantities/📦️packages/🦀️rust" }
   ```
5. `A/🚪️io/📥️import/🏗️ifc/🧬️data/🦀️.rs`, `read_materials`:
   - before the `for (instance, args) in i.doc.rows("IFCMATERIAL")` loop: `let styled = semio_s_artifact_bim_model_ifc_styles::read(i.doc.document);`
   - replace `let colour = |channel: &str| find("Semio_Authoring", channel).unwrap_or(0.5);` by
     `let colour = |channel: &str, at: usize| find("Semio_Authoring", channel).or_else(|| styled.get(&instance.id).map(|rgb| rgb[at])).unwrap_or(0.5);`
   - replace the `color:` line by `color: Rgb { r: colour("Red", 0), g: colour("Green", 1), b: colour("Blue", 2) },`
6. `A/🚪️io/📥️import/🏗️ifc/🌊️stream/🦀️.rs`, the streaming reader must keep the style records:
   ```rust
   pub const UNREAD: [&str; 11] = [
       "IFCCOLOURRGBLIST", "IFCINDEXEDCOLOURMAP", "IFCPRESENTATIONLAYERASSIGNMENT", "IFCCURVESTYLE", "IFCFILLAREASTYLE", "IFCTEXTSTYLE", "IFCRELSPACEBOUNDARY", "IFCRELCONNECTSPATHELEMENTS", "IFCRELCONNECTSELEMENTS", "IFCPOLYGONALFACESET", "IFCINDEXEDPOLYGONALFACE",
   ];
   ```
7. `A/🚪️io/📥️import/🏗️ifc/🦀️.rs`:
   - in `map`, between `data::read_attached(&mut import).await;` + `pause().await;` and `spatial::report_unsupported`:
     ```rust
     check_quantities(&mut import).await?;
     pause().await;
     ```
   - new function after `pace`:
     ```rust
     /// ⚖️ Notes every base quantity of the file that differs from the one computed for the imported element.
     async fn check_quantities(i: &mut Import<'_>) -> Result<(), String> {
         use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::{instance, kinds};
         let rows = instance::probe::<{ kinds::QUANTITIES }, _>(None, &i.model, |inferred| inferred.quantities.elements.clone()).map_err(|error| error.to_string())?;
         pause().await;
         let check = semio_s_artifact_bim_model_ifc_quantity_check::Check::new(i.doc.document);
         let imported: Vec<(u64, String)> = i.ids.iter().map(|(ifc, id)| (*ifc, id.clone())).collect();
         for (index, (ifc, id)) in imported.into_iter().enumerate() {
             pace(index).await;
             if let Some(row) = rows.get(&id) {
                 i.notes.extend(check.element(ifc, &id, row).into_iter().filter_map(|mismatch| mismatch.message("en")));
             }
         }
         Ok(())
     }
     ```
   - in `diagnostics_of`, replace `code: semio_framework_diagnostic::FaultCode::new("bim.ifc.import.skipped")` by
     `code: semio_framework_diagnostic::FaultCode::new(if note.starts_with("quantity ") { "bim.ifc.import.quantity-mismatch" } else { "bim.ifc.import.skipped" })`

## Hatch patterns (`semio-s-artifact-bim-model-hatch`, uncompiled)

- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml`, `[workspace] members` (not the repo root: it excludes this workspace): add `"🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🏁️hatch/📦️packages/🦀️rust",` (until then Cargo refuses the crate).

- Agreed with bim-browser (2026-12-23): the world scene gets a domain-neutral prop `sunDirection: [x, y, z]`, unit vector toward the sun in the scene axes of the guest solids; absent = shell default light. They own the shell side and confirm the final field name and schema path.

## Split of the over-limit test crates (`split-tests-1223.patch`)

Not part of the patch. Paths relative to `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model`.

`Cargo.toml`, `[workspace] members`:

```toml
    "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️fixture/📦️packages/🦀️rust",
    "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust",
    "🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🧪️tests/🔬️unit/📦️packages/🦀️rust",
    "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📮️dispatch-context/🧪️tests/🔬️unit/📦️packages/🦀️rust",
    "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/🧪️tests/✂️editing/📦️packages/🦀️rust",
```

`📦️packages/🦀️rust/📜️script.ts`, `packages` list of `runArtifactRustPackageMain`:

```ts
"semio-s-artifact-bim-model-fixture", "semio-s-artifact-bim-model-editor-tests", "semio-s-artifact-bim-model-examples-tests", "semio-s-artifact-bim-model-dispatch-context-tests", "semio-s-artifact-bim-model-gestures-editing-tests"
```

`Cargo.lock` (model workspace): five new `[[package]]` entries. Not written by hand; regenerate with the repo lock stage after the members are added. The bridge lock may also need the optional `semio-s-artifact-bim-model-fixture` (unverified).

Only if the batch-0 `commands-core` change lands (its moved consumers are in these new crates): add to `[dependencies]` of `editor-tests` and `examples-tests`

```toml
# 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml
semio-s-artifact-bim-model-commands-core = { path = "../../../../🎮️commands/🧱️core/📦️packages/🦀️rust" }
# 🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml
semio-s-artifact-bim-model-commands-core = { path = "../../../../../✏️editor/🎮️commands/🧱️core/📦️packages/🦀️rust" }
```

plus the same line with `features = ["testkit"]` under `[dev-dependencies]`, and `"semio-s-artifact-bim-model-commands-core/testkit"` in their `testkit` feature.

## Units, georeference and winder inferences (uncompiled)

Paths relative to `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model`.

`Cargo.toml`, `[workspace] members`:

```toml
    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📏️units/📦️packages/🦀️rust",
    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🌐️georeference/📦️packages/🦀️rust",
    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🐚️winders/📦️packages/🦀️rust",
```

`📦️packages/🦀️rust/📜️script.ts`, `packages` list of `runArtifactRustPackageMain`:

```ts
"semio-s-artifact-bim-model-units", "semio-s-artifact-bim-model-georeference", "semio-s-artifact-bim-model-winders"
```

`Cargo.lock` (model workspace): three new `[[package]]` entries, regenerated by the repo lock stage.

## Items 15 and 18: inference crates `roof-forms` and `foundations` (design 1223 §1, §3.10, §3.14)

Written in `~/.frz/features1223`, not compiled. Paths relative to `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model`; `A` = `🏅️standards/🔖️1/🪆️subsets/✳️any`.

1. `Cargo.toml` (workspace members):
   `    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⛺️roof-forms/📦️packages/🦀️rust",`
   `    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚓️foundations/📦️packages/🦀️rust",`
2. Crate that holds `element-solids` (`diff`), when roofs are wired: `semio-s-artifact-bim-model-roof-forms = { path = "../../💡️inferences/⛺️roof-forms/📦️packages/🦀️rust" }`; in `🧊️element-solids/🏠️roofs` `surface_of`, the four new shapes are `Surface::Pitched(roof_form(shape, eave, CHORD_TOLERANCE, control)?.surface.clone())` (lift `z0` as for hip), errors mapped to `RoofFallback`; a barrel layer adds `crease_normals(35°)` (or use `RoofForm::shell`). `PerEdge` needs the offset eave to keep the authored edge count.
3. Consumers of foundations: `semio-s-artifact-bim-model-foundations = { path = "…/💡️inferences/⚓️foundations/📦️packages/🦀️rust" }`; a `Solid` node adds `foundation_mesh(&layout)` as `parts::BODY` of `layout.material` with `SolidFamily::Foundation`; its dependency is `foundations::dependency` plus the storey level and the host `WallLayout`.
4. `Cargo.lock`: two new `[[package]]` entries, regenerate with the repo lock stage.

- Superseded (bim-browser, 2026-12-23): no `sunDirection` prop. Pass `WorldSunConfig` to `world3d_scene`: `enabled: true`, `azimuth`/`elevation` in degrees (`intensity` default 0.85, `color` optional). azimuth is not compass: 0 = +X, counter-clockwise, Z up; with +Y north send (90 − compass) mod 360, corrected by true north. elevation <= 0 means no sun. Shadows are drawn by the shell.

## Item 16: terrain inference crate (`semio-s-artifact-bim-model-terrain`)

Written, not compiled; reviewed (`review-1223-terrain.md`). Rows 1 and 2 are already applied in `~/.frz/features1223`; rows 3 and 4 are open. Paths relative to `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model`; `A` = `🏅️standards/🔖️1/🪆️subsets/✳️any`.

1. `Cargo.toml` (workspace members):
   `    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⛰️terrain/📦️packages/🦀️rust",`
2. `📦️packages/🦀️rust/📜️script.ts`, `packages` list: `"semio-s-artifact-bim-model-terrain"`.
3. Consumers: `semio-s-artifact-bim-model-terrain = { path = "…/💡️inferences/⛰️terrain/📦️packages/🦀️rust" }`; import `…::schema::inferences::terrain::{TerrainModel, infer, READS}`. Keep one `TerrainModel` per terrain: `edit-terrain-points` → `edit(upsert, remove)`, pad create/set/delete → `set_pad`, `set-terrain`/boundary/interval → `new`; drive `step(budget)` in the job, `progress()`, drop to cancel. `surface()` feeds the `SolidFamily::Terrain` solid and IFC.
4. `Cargo.lock`: no `semio-s-artifact-bim-model-terrain` entry yet; regenerate with the repo lock stage (the crate depends on the path crates `semio-framework-3d-brep-vector` and `semio-framework-number`, both already locked).

## Identity table crate `semio-framework-replication-identity` (`identity-table-1223.patch`)

Written, not compiled, no consumer.

1. `🧰️framework/Cargo.toml`, `[workspace] members` (beside the other `📡️replication/🔗️causal` rows):
   `    "🔨️modules/📡️replication/🔗️causal/🌳️identity/📦️packages/🦀️rust",`
2. `🧰️framework/🔨️modules/📡️replication/🧪️tests/🧫️fixtures/🏛️crate-partition/🔣️.json`, one package row:
   `{"package": "semio-framework-replication-identity", "manifest": "🔗️causal/🌳️identity/📦️packages/🦀️rust/Cargo.toml", "entry": "🔗️causal/🌳️identity/🦀️.rs", "level": 0, "dependencies": [], "devDependencies": [], "peerDependencies": []}`
   (run `test-crate-partition` after adding; its level and lists are checked against the manifests).
3. `🧰️framework/Cargo.lock`: one new `[[package]]` entry (its dev-dependencies `fnv` and `indexmap` are already locked there), regenerate with the repo lock stage.
4. Later, with the first consumer (causal DAG, decoder, seed stage, message ledger): `semio-framework-replication-identity = { path = "…/🔗️causal/🌳️identity/📦️packages/🦀️rust" }`.

## Store publication test crate `semio-os-store-publication-tests` (`split-durable-group-1223.patch`)

Written, not compiled. Live only.

1. `Cargo.toml` (workspace members, after the durable-group companion row):
   `    "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/📮️publication/📦️packages/🦀️rust",`
2. `🧰️framework/Cargo.toml` (`[workspace] members`, same place):
   `    "🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/📮️publication/📦️packages/🦀️rust",`
3. `Cargo.lock` and `🧰️framework/Cargo.lock` (where it lists the companion): one `semio-os-store-publication-tests` entry, regenerate with the repo lock stage.
4. `📋️build-owners.json` and `🔒️dependencies.json` list the companion: regenerate them with their owners, do not hand-edit.

## Room in `-bim`: rows and lock entries for the chain, the test split and `export-commands` (2026-12-23)

Base: live + `entities-split-live-1223` + `converge-1223e-0…4` + `split-tests-1223-after-converge.patch` (rebased) + `room-bim-1223.patch`.

### Registry rows: what to paste, what is already there

| Crate(s) | Workspace member, `📜️script.ts` | Do |
| --- | --- | --- |
| `fixture`, `editor-tests`, `examples-tests`, `dispatch-context-tests`, `gestures-editing-tests` | section "Split of the over-limit test crates" above; in no patch | **paste from there** |
| `export-commands` (`🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/📦️packages/🦀️rust`) | plus the `🔮️oracles/🔣️.json` row and the manifest edges; all inside `room-bim-1223.patch` | do not paste |
| `underlay-commands`, `underlay-kit`, `graph-plan`, `mut-any-193`, `commands-core`, `layout-tests` | inside `converge-1223e-4-manifests.patch`, table "Registry rows" of `converge-1223e.md` | do not paste |
| `entities-core` | inside `entities-split-live-1223.patch` | do not paste |

`commands-core` and `layout-tests` have **no rows of their own in this file** (only the dependency note in the split section); they are in the patches and in `converge-1223e.md`. The dependency lines of that note ("Only if the batch-0 `commands-core` change lands") are now inside the rebased split patch: do not paste them.

### Cargo.lock

**First apply `converge-1223e-lock-fix.patch`**: `converge-1223e-4-manifests.patch` overwrites three third-party packages of the model lock (`num-traits` 0.1.43, `quick-xml` 0.39.4, `syn` 2.0.119) with duplicates of their newer versions. The entries below are computed from the manifests, not written by Cargo; the repo lock stage is the check.

#### Model workspace `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock`

Already written by `converge-1223e-4-manifests.patch` (compared with the manifests, do not paste): `semio-s-artifact-bim-model-commands-core`, `semio-s-artifact-bim-model-entities-core`, `semio-s-artifact-bim-model-graph-plan`, `semio-s-artifact-bim-model-layout-tests`, `semio-s-artifact-bim-model-mut-any-193`, `semio-s-artifact-bim-model-underlay-commands`, `semio-s-artifact-bim-model-underlay-kit`.

Paste (sorted by name, as Cargo keeps them):

```toml
[[package]]
name = "semio-s-artifact-bim-model-dispatch-context-tests"
version = "0.1.0"
dependencies = [
 "gltf",
 "quick-xml 0.39.4",
 "semio-framework",
 "semio-framework-2d",
 "semio-framework-2d-compute",
 "semio-framework-action-bus",
 "semio-framework-artifact-reference",
 "semio-framework-async",
 "semio-framework-async-macros",
 "semio-framework-composition-admission",
 "semio-framework-deflate",
 "semio-framework-diagnostic",
 "semio-framework-dsl",
 "semio-framework-dsl-record",
 "semio-framework-dsl-record-derive",
 "semio-framework-expression",
 "semio-framework-geometry",
 "semio-framework-io-base64",
 "semio-framework-job",
 "semio-framework-pack",
 "semio-framework-pack-json",
 "semio-framework-schema",
 "semio-framework-schema-composition",
 "semio-framework-schema-registry",
 "semio-framework-schema-state",
 "semio-framework-test-fixtures",
 "semio-framework-test-original-snapshot-owners",
 "semio-framework-value",
 "semio-framework-value-derive",
 "semio-os-kernel",
 "semio-plugin",
 "semio-s-artifact-bim-model-authored",
 "semio-s-artifact-bim-model-diff",
 "semio-s-artifact-bim-model-dispatch-context",
 "semio-s-artifact-bim-model-entities",
 "semio-s-artifact-bim-model-formula",
 "semio-s-artifact-bim-model-incremental-tests",
 "semio-s-artifact-bim-model-inferences",
 "semio-s-artifact-bim-model-interaction",
 "semio-s-artifact-bim-model-kit",
 "semio-s-artifact-bim-model-modify",
 "semio-s-artifact-bim-model-mut-any-190",
 "semio-s-artifact-bim-model-plan-linework",
 "semio-s-artifact-bim-model-quantities",
 "semio-s-artifact-bim-model-ramp-runs",
 "semio-s-artifact-bim-model-schema",
 "semio-s-artifact-bim-model-sheets",
 "semio-s-artifact-bim-model-snapshot",
 "semio-s-artifact-bim-model-spaces",
 "semio-s-artifact-bim-model-storey-levels",
 "semio-s-artifact-bim-model-tests",
 "semio-s-artifact-bim-model-tests-5",
 "semio-s-artifact-bim-model-viewer",
 "semio-s-artifact-bim-model-wall-layout",
 "semio-s-artifact-stdio-contract",
 "semio-s-artifact-stdio-gltf-model",
 "semio-s-artifact-stdio-json",
 "semio-s-artifact-stdio-svg",
 "semio-s-artifact-stdio-xml",
 "semio-ui-contract",
 "semio-ui-locale",
 "serde",
 "serde_json",
]

[[package]]
name = "semio-s-artifact-bim-model-editor-tests"
version = "0.1.0"
dependencies = [
 "gltf",
 "quick-xml 0.39.4",
 "semio-framework",
 "semio-framework-2d",
 "semio-framework-2d-compute",
 "semio-framework-action-bus",
 "semio-framework-artifact-reference",
 "semio-framework-async",
 "semio-framework-async-macros",
 "semio-framework-composition-admission",
 "semio-framework-deflate",
 "semio-framework-diagnostic",
 "semio-framework-dsl",
 "semio-framework-dsl-record",
 "semio-framework-dsl-record-derive",
 "semio-framework-expression",
 "semio-framework-geometry",
 "semio-framework-io-base64",
 "semio-framework-job",
 "semio-framework-pack",
 "semio-framework-pack-json",
 "semio-framework-schema",
 "semio-framework-schema-composition",
 "semio-framework-schema-registry",
 "semio-framework-schema-state",
 "semio-framework-test-fixtures",
 "semio-framework-test-original-snapshot-owners",
 "semio-framework-value",
 "semio-framework-value-derive",
 "semio-os-kernel",
 "semio-os-store-test-support",
 "semio-plugin",
 "semio-s-artifact-bim-model-bim",
 "semio-s-artifact-bim-model-commands",
 "semio-s-artifact-bim-model-commands-core",
 "semio-s-artifact-bim-model-coordination",
 "semio-s-artifact-bim-model-diff",
 "semio-s-artifact-bim-model-dispatch-context",
 "semio-s-artifact-bim-model-entities",
 "semio-s-artifact-bim-model-gestures",
 "semio-s-artifact-bim-model-inferences",
 "semio-s-artifact-bim-model-interaction",
 "semio-s-artifact-bim-model-kit",
 "semio-s-artifact-bim-model-move-storey",
 "semio-s-artifact-bim-model-mut-any-190",
 "semio-s-artifact-bim-model-quantities",
 "semio-s-artifact-bim-model-schema",
 "semio-s-artifact-bim-model-snapshot",
 "semio-s-artifact-bim-model-storey-levels",
 "semio-s-artifact-bim-model-tests",
 "semio-s-artifact-bim-model-underlay-commands",
 "semio-s-artifact-stdio-contract",
 "semio-s-artifact-stdio-gltf-model",
 "semio-s-artifact-stdio-json",
 "semio-s-artifact-stdio-svg",
 "semio-s-artifact-stdio-xml",
 "semio-ui-contract",
 "semio-ui-locale",
 "serde",
 "serde_json",
]

[[package]]
name = "semio-s-artifact-bim-model-examples-tests"
version = "0.1.0"
dependencies = [
 "gltf",
 "quick-xml 0.39.4",
 "semio-framework",
 "semio-framework-2d",
 "semio-framework-2d-compute",
 "semio-framework-action-bus",
 "semio-framework-artifact-reference",
 "semio-framework-async",
 "semio-framework-async-macros",
 "semio-framework-composition-admission",
 "semio-framework-deflate",
 "semio-framework-diagnostic",
 "semio-framework-dsl",
 "semio-framework-dsl-record",
 "semio-framework-dsl-record-derive",
 "semio-framework-expression",
 "semio-framework-geometry",
 "semio-framework-io-base64",
 "semio-framework-job",
 "semio-framework-pack",
 "semio-framework-pack-json",
 "semio-framework-schema",
 "semio-framework-schema-composition",
 "semio-framework-schema-registry",
 "semio-framework-schema-state",
 "semio-framework-test-fixtures",
 "semio-framework-test-original-snapshot-owners",
 "semio-framework-value-derive",
 "semio-os-kernel",
 "semio-os-store-test-support",
 "semio-plugin",
 "semio-s-artifact-bim-model-authored",
 "semio-s-artifact-bim-model-bim",
 "semio-s-artifact-bim-model-commands-core",
 "semio-s-artifact-bim-model-components",
 "semio-s-artifact-bim-model-coordination",
 "semio-s-artifact-bim-model-examples",
 "semio-s-artifact-bim-model-formula",
 "semio-s-artifact-bim-model-inferences",
 "semio-s-artifact-bim-model-modify",
 "semio-s-artifact-bim-model-mut-any-179",
 "semio-s-artifact-bim-model-mut-any-180",
 "semio-s-artifact-bim-model-mut-any-190",
 "semio-s-artifact-bim-model-quantities",
 "semio-s-artifact-bim-model-ramp-runs",
 "semio-s-artifact-bim-model-schema",
 "semio-s-artifact-bim-model-snapshot",
 "semio-s-artifact-bim-model-spaces",
 "semio-s-artifact-bim-model-storey-levels",
 "semio-s-artifact-stdio-contract",
 "semio-s-artifact-stdio-gltf-model",
 "semio-s-artifact-stdio-json",
 "semio-s-artifact-stdio-svg",
 "semio-s-artifact-stdio-xml",
 "semio-ui-contract",
 "semio-ui-locale",
 "serde",
 "serde_json",
]

[[package]]
name = "semio-s-artifact-bim-model-export-commands"
version = "0.1.0"
dependencies = [
 "semio-framework",
 "semio-framework-async",
 "semio-framework-dsl-record",
 "semio-framework-dsl-record-derive",
 "semio-framework-io-base64",
 "semio-framework-job",
 "semio-framework-pack",
 "semio-framework-pack-json",
 "semio-framework-schema",
 "semio-framework-value",
 "semio-framework-value-derive",
 "semio-os-kernel",
 "semio-plugin",
 "semio-s-artifact-bim-model-authored",
 "semio-s-artifact-bim-model-coordination",
 "semio-s-artifact-bim-model-dispatch-context",
 "semio-s-artifact-bim-model-examples",
 "semio-s-artifact-bim-model-family-tests",
 "semio-s-artifact-bim-model-gestures",
 "semio-s-artifact-bim-model-ifc",
 "semio-s-artifact-bim-model-incremental-tests",
 "semio-s-artifact-bim-model-inferences",
 "semio-s-artifact-bim-model-io",
 "semio-s-artifact-bim-model-kit",
 "semio-s-artifact-bim-model-mut-any-190",
 "semio-s-artifact-bim-model-schema",
 "semio-s-artifact-bim-model-sheets",
 "semio-s-artifact-bim-model-snapshot",
 "semio-s-artifact-bim-model-svg",
 "semio-s-artifact-bim-model-tests",
 "semio-s-artifact-bim-model-tests-5",
 "semio-s-artifact-bim-model-underlay-commands",
 "semio-s-artifact-stdio-contract",
]

[[package]]
name = "semio-s-artifact-bim-model-fixture"
version = "0.1.0"
dependencies = [
 "semio-framework-job",
 "semio-framework-pack-json",
 "semio-framework-value",
 "semio-plugin",
 "semio-s-artifact-bim-model-dispatch-context",
 "semio-s-artifact-bim-model-gestures",
 "semio-s-artifact-bim-model-inferences",
 "semio-s-artifact-bim-model-kit",
 "semio-s-artifact-bim-model-move-storey",
 "semio-s-artifact-bim-model-mut-any-190",
 "semio-s-artifact-bim-model-schema",
 "semio-s-artifact-bim-model-snapshot",
 "semio-s-artifact-bim-model-storey-levels",
 "semio-s-artifact-bim-model-tests",
 "semio-ui-locale",
 "serde_json",
]

[[package]]
name = "semio-s-artifact-bim-model-gestures-editing-tests"
version = "0.1.0"
dependencies = [
 "gltf",
 "kurbo",
 "quick-xml 0.39.4",
 "semio-framework",
 "semio-framework-2d",
 "semio-framework-2d-compute",
 "semio-framework-action-bus",
 "semio-framework-artifact-reference",
 "semio-framework-async",
 "semio-framework-async-macros",
 "semio-framework-composition-admission",
 "semio-framework-deflate",
 "semio-framework-diagnostic",
 "semio-framework-dsl",
 "semio-framework-dsl-record",
 "semio-framework-dsl-record-derive",
 "semio-framework-expression",
 "semio-framework-geometry",
 "semio-framework-io-base64",
 "semio-framework-job",
 "semio-framework-pack",
 "semio-framework-pack-json",
 "semio-framework-schema",
 "semio-framework-schema-composition",
 "semio-framework-schema-registry",
 "semio-framework-schema-state",
 "semio-framework-test-fixtures",
 "semio-framework-test-original-snapshot-owners",
 "semio-framework-value",
 "semio-framework-value-derive",
 "semio-os-kernel",
 "semio-plugin",
 "semio-s-artifact-bim-model-bim",
 "semio-s-artifact-bim-model-commands",
 "semio-s-artifact-bim-model-coordination",
 "semio-s-artifact-bim-model-dispatch-context",
 "semio-s-artifact-bim-model-entities",
 "semio-s-artifact-bim-model-gestures",
 "semio-s-artifact-bim-model-inferences",
 "semio-s-artifact-bim-model-kit",
 "semio-s-artifact-bim-model-modify",
 "semio-s-artifact-bim-model-move-storey",
 "semio-s-artifact-bim-model-mut-any-190",
 "semio-s-artifact-bim-model-mut-any-5",
 "semio-s-artifact-bim-model-plan-linework",
 "semio-s-artifact-bim-model-ramp-runs",
 "semio-s-artifact-bim-model-schema",
 "semio-s-artifact-bim-model-snapshot",
 "semio-s-artifact-bim-model-storey-levels",
 "semio-s-artifact-stdio-contract",
 "semio-s-artifact-stdio-gltf-model",
 "semio-s-artifact-stdio-json",
 "semio-s-artifact-stdio-svg",
 "semio-s-artifact-stdio-xml",
 "semio-ui-contract",
 "semio-ui-locale",
 "serde",
 "serde_json",
]
```

In the existing entry of `semio-s-artifact-bim-model-mut-any-193` replace `"quick-xml",` by `"quick-xml 0.39.4",`. Add to the `dependencies` of existing entries:

| Entry | Add |
| --- | --- |
| `semio-s-artifact-bim-model-bim` | `semio-s-artifact-bim-model-export-commands`, `semio-s-artifact-bim-model-fixture` |
| `semio-s-artifact-bim-model-v1` | `semio-s-artifact-bim-model-export-commands` |
| `semio-s-artifact-bim-model` | `semio-s-artifact-bim-model-entities-core`, `semio-s-artifact-bim-model-export-commands` |

#### `🌎️hub/Cargo.lock`

BIM packages reachable over normal dependencies and not in the lock. Optional dependencies are left out (hub does not turn on `testkit`); test crates and `fixture` are not reachable. The bridge lock needs nothing: it holds neither `-bim` nor a new crate.

```toml
[[package]]
name = "semio-s-artifact-bim-model-commands-core"
version = "0.1.0"
dependencies = [
 "semio-framework",
 "semio-framework-2d",
 "semio-framework-2d-compute",
 "semio-framework-action-bus",
 "semio-framework-artifact-reference",
 "semio-framework-async",
 "semio-framework-composition-admission",
 "semio-framework-deflate",
 "semio-framework-diagnostic",
 "semio-framework-dsl",
 "semio-framework-dsl-record",
 "semio-framework-dsl-record-derive",
 "semio-framework-expression",
 "semio-framework-geometry",
 "semio-framework-io-base64",
 "semio-framework-job",
 "semio-framework-pack",
 "semio-framework-pack-json",
 "semio-framework-schema",
 "semio-framework-schema-composition",
 "semio-framework-schema-registry",
 "semio-framework-schema-state",
 "semio-framework-value",
 "semio-framework-value-derive",
 "semio-os-kernel",
 "semio-plugin",
 "semio-s-artifact-bim-model-authored",
 "semio-s-artifact-bim-model-components",
 "semio-s-artifact-bim-model-curtain-walls",
 "semio-s-artifact-bim-model-diff",
 "semio-s-artifact-bim-model-dispatch-context",
 "semio-s-artifact-bim-model-entities",
 "semio-s-artifact-bim-model-inferences",
 "semio-s-artifact-bim-model-interaction",
 "semio-s-artifact-bim-model-kit",
 "semio-s-artifact-bim-model-modify",
 "semio-s-artifact-bim-model-mut-any-112",
 "semio-s-artifact-bim-model-mut-any-113",
 "semio-s-artifact-bim-model-mut-any-114",
 "semio-s-artifact-bim-model-mut-any-127",
 "semio-s-artifact-bim-model-mut-any-128",
 "semio-s-artifact-bim-model-mut-any-131",
 "semio-s-artifact-bim-model-mut-any-132",
 "semio-s-artifact-bim-model-mut-any-133",
 "semio-s-artifact-bim-model-mut-any-134",
 "semio-s-artifact-bim-model-mut-any-136",
 "semio-s-artifact-bim-model-mut-any-137",
 "semio-s-artifact-bim-model-mut-any-138",
 "semio-s-artifact-bim-model-mut-any-139",
 "semio-s-artifact-bim-model-mut-any-140",
 "semio-s-artifact-bim-model-mut-any-141",
 "semio-s-artifact-bim-model-mut-any-146",
 "semio-s-artifact-bim-model-mut-any-159",
 "semio-s-artifact-bim-model-mut-any-160",
 "semio-s-artifact-bim-model-mut-any-162",
 "semio-s-artifact-bim-model-mut-any-172",
 "semio-s-artifact-bim-model-mut-any-173",
 "semio-s-artifact-bim-model-mut-any-175",
 "semio-s-artifact-bim-model-mut-any-186",
 "semio-s-artifact-bim-model-mut-any-190",
 "semio-s-artifact-bim-model-mut-any-30",
 "semio-s-artifact-bim-model-mut-any-37",
 "semio-s-artifact-bim-model-mut-any-4",
 "semio-s-artifact-bim-model-mut-any-86",
 "semio-s-artifact-bim-model-mut-any-94",
 "semio-s-artifact-bim-model-plan-linework",
 "semio-s-artifact-bim-model-quantities",
 "semio-s-artifact-bim-model-ramp-runs",
 "semio-s-artifact-bim-model-schema",
 "semio-s-artifact-bim-model-snapshot",
 "semio-s-artifact-bim-model-storey-levels",
 "semio-s-artifact-bim-model-tests",
 "semio-s-artifact-bim-model-viewer",
 "semio-s-artifact-bim-model-wall-layout",
 "semio-s-artifact-stdio-contract",
 "semio-s-artifact-stdio-gltf-model",
 "semio-s-artifact-stdio-json",
 "semio-s-artifact-stdio-svg",
 "semio-s-artifact-stdio-xml",
 "semio-ui-contract",
 "semio-ui-locale",
]

[[package]]
name = "semio-s-artifact-bim-model-entities-core"
version = "0.1.0"
dependencies = [
 "semio-framework",
 "semio-framework-2d",
 "semio-framework-2d-compute",
 "semio-framework-action-bus",
 "semio-framework-artifact-reference",
 "semio-framework-async",
 "semio-framework-composition-admission",
 "semio-framework-deflate",
 "semio-framework-diagnostic",
 "semio-framework-dsl",
 "semio-framework-dsl-record",
 "semio-framework-dsl-record-derive",
 "semio-framework-expression",
 "semio-framework-geometry",
 "semio-framework-io-base64",
 "semio-framework-job",
 "semio-framework-pack",
 "semio-framework-pack-json",
 "semio-framework-schema",
 "semio-framework-schema-composition",
 "semio-framework-schema-registry",
 "semio-framework-schema-state",
 "semio-framework-value",
 "semio-os-kernel",
 "semio-plugin",
 "semio-s-artifact-bim-model-authored",
 "semio-s-artifact-bim-model-formula",
 "semio-s-artifact-bim-model-inferences",
 "semio-s-artifact-bim-model-mut-any-100",
 "semio-s-artifact-bim-model-mut-any-102",
 "semio-s-artifact-bim-model-mut-any-104",
 "semio-s-artifact-bim-model-mut-any-105",
 "semio-s-artifact-bim-model-mut-any-106",
 "semio-s-artifact-bim-model-mut-any-108",
 "semio-s-artifact-bim-model-mut-any-115",
 "semio-s-artifact-bim-model-mut-any-116",
 "semio-s-artifact-bim-model-mut-any-117",
 "semio-s-artifact-bim-model-mut-any-118",
 "semio-s-artifact-bim-model-mut-any-119",
 "semio-s-artifact-bim-model-mut-any-120",
 "semio-s-artifact-bim-model-mut-any-121",
 "semio-s-artifact-bim-model-mut-any-122",
 "semio-s-artifact-bim-model-mut-any-123",
 "semio-s-artifact-bim-model-mut-any-135",
 "semio-s-artifact-bim-model-mut-any-136",
 "semio-s-artifact-bim-model-mut-any-137",
 "semio-s-artifact-bim-model-mut-any-138",
 "semio-s-artifact-bim-model-mut-any-139",
 "semio-s-artifact-bim-model-mut-any-140",
 "semio-s-artifact-bim-model-mut-any-141",
 "semio-s-artifact-bim-model-mut-any-142",
 "semio-s-artifact-bim-model-mut-any-143",
 "semio-s-artifact-bim-model-mut-any-145",
 "semio-s-artifact-bim-model-mut-any-146",
 "semio-s-artifact-bim-model-mut-any-147",
 "semio-s-artifact-bim-model-mut-any-148",
 "semio-s-artifact-bim-model-mut-any-149",
 "semio-s-artifact-bim-model-mut-any-150",
 "semio-s-artifact-bim-model-mut-any-151",
 "semio-s-artifact-bim-model-mut-any-152",
 "semio-s-artifact-bim-model-mut-any-153",
 "semio-s-artifact-bim-model-mut-any-154",
 "semio-s-artifact-bim-model-mut-any-155",
 "semio-s-artifact-bim-model-mut-any-156",
 "semio-s-artifact-bim-model-mut-any-157",
 "semio-s-artifact-bim-model-mut-any-158",
 "semio-s-artifact-bim-model-mut-any-174",
 "semio-s-artifact-bim-model-mut-any-176",
 "semio-s-artifact-bim-model-mut-any-186",
 "semio-s-artifact-bim-model-mut-any-187",
 "semio-s-artifact-bim-model-mut-any-188",
 "semio-s-artifact-bim-model-mut-any-190",
 "semio-s-artifact-bim-model-mut-any-25",
 "semio-s-artifact-bim-model-mut-any-26",
 "semio-s-artifact-bim-model-mut-any-27",
 "semio-s-artifact-bim-model-mut-any-28",
 "semio-s-artifact-bim-model-mut-any-30",
 "semio-s-artifact-bim-model-mut-any-34",
 "semio-s-artifact-bim-model-mut-any-35",
 "semio-s-artifact-bim-model-mut-any-36",
 "semio-s-artifact-bim-model-mut-any-37",
 "semio-s-artifact-bim-model-mut-any-38",
 "semio-s-artifact-bim-model-mut-any-4",
 "semio-s-artifact-bim-model-mut-any-40",
 "semio-s-artifact-bim-model-mut-any-41",
 "semio-s-artifact-bim-model-mut-any-42",
 "semio-s-artifact-bim-model-mut-any-43",
 "semio-s-artifact-bim-model-mut-any-50",
 "semio-s-artifact-bim-model-mut-any-51",
 "semio-s-artifact-bim-model-mut-any-52",
 "semio-s-artifact-bim-model-mut-any-53",
 "semio-s-artifact-bim-model-mut-any-54",
 "semio-s-artifact-bim-model-mut-any-55",
 "semio-s-artifact-bim-model-mut-any-63",
 "semio-s-artifact-bim-model-mut-any-86",
 "semio-s-artifact-bim-model-mut-any-89",
 "semio-s-artifact-bim-model-mut-any-91",
 "semio-s-artifact-bim-model-mut-any-94",
 "semio-s-artifact-bim-model-plan-linework",
 "semio-s-artifact-bim-model-quantities",
 "semio-s-artifact-bim-model-ramp-runs",
 "semio-s-artifact-bim-model-schema",
 "semio-s-artifact-bim-model-sheets",
 "semio-s-artifact-bim-model-snapshot",
 "semio-s-artifact-bim-model-spaces",
 "semio-s-artifact-bim-model-storey-levels",
 "semio-s-artifact-bim-model-tests",
 "semio-s-artifact-bim-model-tests-2",
 "semio-s-artifact-bim-model-viewer",
 "semio-s-artifact-bim-model-wall-layout",
 "semio-s-artifact-stdio-contract",
 "semio-s-artifact-stdio-gltf-model",
 "semio-s-artifact-stdio-json",
 "semio-s-artifact-stdio-svg",
 "semio-s-artifact-stdio-xml",
 "semio-ui-contract",
 "semio-ui-locale",
]

[[package]]
name = "semio-s-artifact-bim-model-export-commands"
version = "0.1.0"
dependencies = [
 "semio-framework",
 "semio-framework-async",
 "semio-framework-dsl-record",
 "semio-framework-dsl-record-derive",
 "semio-framework-io-base64",
 "semio-framework-job",
 "semio-framework-pack",
 "semio-framework-pack-json",
 "semio-framework-schema",
 "semio-framework-value",
 "semio-framework-value-derive",
 "semio-os-kernel",
 "semio-plugin",
 "semio-s-artifact-bim-model-authored",
 "semio-s-artifact-bim-model-coordination",
 "semio-s-artifact-bim-model-dispatch-context",
 "semio-s-artifact-bim-model-examples",
 "semio-s-artifact-bim-model-family-tests",
 "semio-s-artifact-bim-model-gestures",
 "semio-s-artifact-bim-model-ifc",
 "semio-s-artifact-bim-model-incremental-tests",
 "semio-s-artifact-bim-model-inferences",
 "semio-s-artifact-bim-model-io",
 "semio-s-artifact-bim-model-kit",
 "semio-s-artifact-bim-model-mut-any-190",
 "semio-s-artifact-bim-model-schema",
 "semio-s-artifact-bim-model-sheets",
 "semio-s-artifact-bim-model-snapshot",
 "semio-s-artifact-bim-model-svg",
 "semio-s-artifact-bim-model-tests",
 "semio-s-artifact-bim-model-tests-5",
 "semio-s-artifact-bim-model-underlay-commands",
 "semio-s-artifact-stdio-contract",
]

[[package]]
name = "semio-s-artifact-bim-model-gbxml-xml"
version = "0.1.0"
dependencies = [
 "semio-framework-job",
 "semio-framework-value",
 "semio-os-kernel",
 "semio-plugin",
 "semio-s-artifact-bim-model-curtain-walls",
 "semio-s-artifact-bim-model-examples",
 "semio-s-artifact-stdio-xml",
]

[[package]]
name = "semio-s-artifact-bim-model-graph-plan"
version = "0.1.0"
dependencies = [
 "semio-framework-value",
 "semio-framework-value-derive",
 "semio-os-kernel",
 "semio-s-artifact-bim-model-authored",
 "semio-s-artifact-bim-model-diff",
 "semio-s-artifact-bim-model-plan-linework",
 "semio-s-artifact-bim-model-quantities",
 "semio-s-artifact-bim-model-ramp-runs",
 "semio-s-artifact-bim-model-schema",
 "semio-s-artifact-bim-model-snapshot",
 "semio-s-artifact-bim-model-spaces",
 "semio-s-artifact-bim-model-storey-levels",
 "semio-s-artifact-bim-model-wall-layout",
]

[[package]]
name = "semio-s-artifact-bim-model-mut-any-193"
version = "0.1.0"
dependencies = [
 "semio-framework",
 "semio-framework-2d",
 "semio-framework-2d-compute",
 "semio-framework-action-bus",
 "semio-framework-artifact-reference",
 "semio-framework-async",
 "semio-framework-composition-admission",
 "semio-framework-deflate",
 "semio-framework-diagnostic",
 "semio-framework-dsl",
 "semio-framework-dsl-record",
 "semio-framework-dsl-record-derive",
 "semio-framework-expression",
 "semio-framework-geometry",
 "semio-framework-io-base64",
 "semio-framework-job",
 "semio-framework-pack",
 "semio-framework-pack-json",
 "semio-framework-schema",
 "semio-framework-schema-composition",
 "semio-framework-schema-registry",
 "semio-framework-schema-state",
 "semio-framework-value",
 "semio-framework-value-derive",
 "semio-os-kernel",
 "semio-plugin",
 "semio-s-artifact-bim-model-authored",
 "semio-s-artifact-bim-model-diff",
 "semio-s-artifact-bim-model-ramp-runs",
 "semio-s-artifact-bim-model-schema",
 "semio-s-artifact-bim-model-snapshot",
 "semio-s-artifact-bim-model-storey-levels",
 "semio-s-artifact-stdio-contract",
 "semio-s-artifact-stdio-gltf-model",
 "semio-s-artifact-stdio-json",
 "semio-s-artifact-stdio-svg",
 "semio-s-artifact-stdio-xml",
 "semio-ui-contract",
 "semio-ui-locale",
]

[[package]]
name = "semio-s-artifact-bim-model-plan-drawing"
version = "0.1.0"
dependencies = [
 "semio-framework-geometry",
 "semio-framework-pack-json",
 "semio-framework-value",
 "semio-framework-value-derive",
 "semio-s-artifact-bim-model-components",
 "semio-s-artifact-bim-model-diff",
 "semio-s-artifact-bim-model-formula",
 "semio-s-artifact-bim-model-quantities",
 "semio-s-artifact-bim-model-ramp-runs",
 "semio-s-artifact-bim-model-schema",
 "semio-s-artifact-bim-model-snapshot",
 "semio-s-artifact-bim-model-spaces",
 "semio-s-artifact-bim-model-storey-levels",
 "semio-s-artifact-bim-model-wall-layout",
]

[[package]]
name = "semio-s-artifact-bim-model-underlay-commands"
version = "0.1.0"
dependencies = [
 "semio-framework",
 "semio-framework-dsl-record",
 "semio-framework-dsl-record-derive",
 "semio-framework-job",
 "semio-framework-pack-json",
 "semio-framework-value",
 "semio-framework-value-derive",
 "semio-os-kernel",
 "semio-plugin",
 "semio-s-artifact-bim-model-dispatch-context",
 "semio-s-artifact-bim-model-entities",
 "semio-s-artifact-bim-model-gestures",
 "semio-s-artifact-bim-model-inferences",
 "semio-s-artifact-bim-model-kit",
 "semio-s-artifact-bim-model-mut-any-190",
 "semio-s-artifact-bim-model-plan-linework",
 "semio-s-artifact-bim-model-schema",
 "semio-s-artifact-bim-model-sheets",
 "semio-s-artifact-bim-model-snapshot",
 "semio-s-artifact-bim-model-storey-levels",
 "semio-s-artifact-bim-model-tests",
 "semio-s-artifact-bim-model-viewer",
 "semio-ui-locale",
]

[[package]]
name = "semio-s-artifact-bim-model-underlay-kit"
version = "0.1.0"
dependencies = [
 "semio-framework-deflate",
 "semio-framework-geometry",
 "semio-framework-io-base64",
]
```

| Existing entry | Add | Remove |
| --- | --- | --- |
| `semio-s-artifact-bim-model` | `semio-s-artifact-bim-model-commands-core`, `semio-s-artifact-bim-model-entities-core`, `semio-s-artifact-bim-model-export-commands`, `semio-s-artifact-bim-model-gbxml-xml`, `semio-s-artifact-bim-model-mut-any-193` | - |
| `…-bim` | `semio-s-artifact-bim-model-authored`, `semio-s-artifact-bim-model-commands-core`, `semio-s-artifact-bim-model-export-commands`, `semio-s-artifact-bim-model-underlay-commands` | - |
| `…-commands` | `semio-s-artifact-bim-model-commands-core`, `semio-s-artifact-bim-model-mut-any-139`, `semio-s-artifact-bim-model-mut-any-94` | - |
| `…-entities` | `semio-s-artifact-bim-model-entities-core` | - |
| `…-families-tests` | `semio-s-artifact-bim-model-commands-core` | - |
| `…-gbxml` | `semio-s-artifact-bim-model-gbxml-xml` | - |
| `…-geometry-values` | `semio-framework-hash` | - |
| `…-gestures` | `semio-s-artifact-bim-model-commands-core`, `semio-s-artifact-bim-model-plan-linework` | - |
| `…-gestures-tests` | `semio-s-artifact-bim-model-commands-core` | - |
| `…-inferences` | `semio-s-artifact-bim-model-graph-plan` | - |
| `…-move-storey` | `semio-s-artifact-bim-model-mut-any-160`, `semio-s-artifact-bim-model-mut-any-170`, `semio-s-artifact-bim-model-mut-any-173` | - |
| `…-mut-any-190` | `semio-s-artifact-bim-model-mut-any-193` | - |
| `…-plan-linework` | `semio-s-artifact-bim-model-plan-drawing`, `semio-s-artifact-bim-model-underlay-kit` | - |
| `…-shell` | `semio-s-artifact-bim-model-underlay-commands` | - |
| `…-svg` | `semio-framework-pixels`, `semio-s-artifact-bim-model-schema`, `semio-s-artifact-bim-model-underlay-kit`, `semio-s-artifact-stdio-jpg-inferences` | - |
| `…-v1` | `semio-s-artifact-bim-model-commands-core`, `semio-s-artifact-bim-model-export-commands`, `semio-s-artifact-bim-model-underlay-commands` | - |
| `…-viewer` | `semio-framework-pixels`, `semio-s-artifact-bim-model-underlay-kit`, `semio-s-artifact-stdio-dxf-snapshot`, `semio-s-artifact-stdio-jpg-inferences`, `semio-s-artifact-stdio-pdf-mut-family-11` | - |

#### `✏️s/Cargo.lock`

BIM packages reachable over normal dependencies and not in the lock. Optional dependencies are left out; the other new crates are not reachable from this workspace.

```toml
[[package]]
name = "semio-s-artifact-bim-model-graph-plan"
version = "0.1.0"
dependencies = [
 "semio-framework-value",
 "semio-framework-value-derive",
 "semio-os-kernel",
 "semio-s-artifact-bim-model-authored",
 "semio-s-artifact-bim-model-diff",
 "semio-s-artifact-bim-model-plan-linework",
 "semio-s-artifact-bim-model-quantities",
 "semio-s-artifact-bim-model-ramp-runs",
 "semio-s-artifact-bim-model-schema",
 "semio-s-artifact-bim-model-snapshot",
 "semio-s-artifact-bim-model-spaces",
 "semio-s-artifact-bim-model-storey-levels",
 "semio-s-artifact-bim-model-wall-layout",
]

[[package]]
name = "semio-s-artifact-bim-model-plan-drawing"
version = "0.1.0"
dependencies = [
 "semio-framework-geometry",
 "semio-framework-pack-json",
 "semio-framework-value",
 "semio-framework-value-derive",
 "semio-s-artifact-bim-model-components",
 "semio-s-artifact-bim-model-diff",
 "semio-s-artifact-bim-model-formula",
 "semio-s-artifact-bim-model-quantities",
 "semio-s-artifact-bim-model-ramp-runs",
 "semio-s-artifact-bim-model-schema",
 "semio-s-artifact-bim-model-snapshot",
 "semio-s-artifact-bim-model-spaces",
 "semio-s-artifact-bim-model-storey-levels",
 "semio-s-artifact-bim-model-wall-layout",
]

[[package]]
name = "semio-s-artifact-bim-model-underlay-kit"
version = "0.1.0"
dependencies = [
 "semio-framework-deflate",
 "semio-framework-geometry",
 "semio-framework-io-base64",
]
```

| Existing entry | Add | Remove |
| --- | --- | --- |
| `…-geometry-values` | `semio-framework-hash` | - |
| `…-inferences` | `semio-s-artifact-bim-model-graph-plan` | - |
| `…-plan-linework` | `semio-s-artifact-bim-model-plan-drawing`, `semio-s-artifact-bim-model-underlay-kit` | - |

## Rows of `~/.frz/features1223-r1` on the 1223e chain (2026-12-23, uncompiled)

76 BIM crates the live tree does not have. `A` = `🏅️standards/🔖️1/🪆️subsets/✳️any`, paths below `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model`.

Already in the copy, do not paste: `[workspace] members` (sorted) and `📜️script.ts` packages of the model, `📋️build-owners.json` (84 rows added; the file is the live one plus these), both plugin `Cargo.lock` files.

Still to write at promotion (outside the copy, not edited):
- `🌎️hub/Cargo.lock`: packages and edges for 68 BIM crates that the copy's bridge reaches: `detailing`, `drawing-patches`, `drawing-records`, `drawing-rules`, `drawing-values`, `foundations`, `gbxml-xml`, `georeference`, `graph-plan`, `graphics`, `hatch`, `inferences-core`, `material-hatches`, `plan-drawing`, `roof-forms`, `site-patches`, `site-records`, `site-rules`, `site-values`, `spots`, `sun`, `terrain`, `underlay-kit`, `units`, `winders`, `mut-any-193…194`, `mut-any-196…203`, `mut-any-205…206`, `mut-any-208…214`, `mut-any-216…239`. Also the edges of existing BIM entries. Use the repo lock stage.
- `✏️s/Cargo.lock`: edges as listed in `converge-1223e.md`; then the repo lock stage.
- `converge-1223e-0-prerequisites.patch` (drawing parsers, `hole-bridge`, `hole-exact`) is not applied to live and the copy holds only the plugin: apply it with the copy.

| Crate (`semio-s-artifact-bim-model-…`) | Folder |
| --- | --- |
| `commands-core` | `A/✏️editor/🎮️commands/🧱️core/📦️packages/🦀️rust` |
| `detailing` | `A/🧬️schema/💡️inferences/🖊️detailing/📦️packages/🦀️rust` |
| `dispatch-context-tests` | `A/✏️editor/📮️dispatch-context/🧪️tests/🔬️unit/📦️packages/🦀️rust` |
| `drawing-patches` | `A/🧬️schema/🔺️diff/🩹️patches/🖊️drawing/📦️packages/🦀️rust` |
| `drawing-records` | `A/🧬️schema/📸️snapshot/🧱️entities/🖊️drawing/📦️packages/🦀️rust` |
| `drawing-rules` | `A/🧬️schema/🧬️mutations/🧰️drawing-rules/📦️packages/🦀️rust` |
| `drawing-values` | `A/🧬️schema/📸️snapshot/🖊️drawing-values/📦️packages/🦀️rust` |
| `editor-tests` | `A/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust` |
| `entities-core` | `A/✏️editor/🧩️entities/🧱️core/📦️packages/🦀️rust` |
| `examples-tests` | `A/📚️examples/🧪️tests/🔬️unit/📦️packages/🦀️rust` |
| `export-commands` | `A/✏️editor/🎮️commands/📤️export-model/📦️packages/🦀️rust` |
| `fixture` | `A/✏️editor/🧪️tests/🧰️fixture/📦️packages/🦀️rust` |
| `foundations` | `A/🧬️schema/💡️inferences/⚓️foundations/📦️packages/🦀️rust` |
| `georeference` | `A/🧬️schema/💡️inferences/🌐️georeference/📦️packages/🦀️rust` |
| `gestures-drafting` | `A/✏️editor/🧵️gestures/🖋️drafting/📦️packages/🦀️rust` |
| `gestures-editing-tests` | `A/✏️editor/🧵️gestures/🧪️tests/✂️editing/📦️packages/🦀️rust` |
| `graph-plan` | `A/🧬️schema/💡️inferences/🕸️model-graph/🧭️plan/📦️packages/🦀️rust` |
| `graphics` | `A/🧬️schema/💡️inferences/🖌️graphics/📦️packages/🦀️rust` |
| `inferences-core` | `A/🧬️schema/💡️inferences/🧱️core/📦️packages/🦀️rust` |
| `layout-tests` | `A/🧬️schema/💡️inferences/📐️layouts/🧪️tests/🔬️unit/📦️packages/🦀️rust` |
| `material-hatches` | `A/🧬️schema/💡️inferences/🪵️material-hatches/📦️packages/🦀️rust` |
| `mut-any-193` | `A/🧬️schema/🧬️mutations/🖇️create-underlay-file/📦️packages/🦀️rust` |
| `mut-any-194` | `A/🧬️schema/🧬️mutations/📌️pin-elements/📦️packages/🦀️rust` |
| `mut-any-196` | `A/🧬️schema/🧬️mutations/🎯️create-spot/📦️packages/🦀️rust` |
| `mut-any-197` | `A/🧬️schema/🧬️mutations/🏹️set-spot/📦️packages/🦀️rust` |
| `mut-any-198` | `A/🧬️schema/🧬️mutations/💨️delete-spot/📦️packages/🦀️rust` |
| `mut-any-199` | `A/🧬️schema/🧬️mutations/✏️create-detail/📦️packages/🦀️rust` |
| `mut-any-200` | `A/🧬️schema/🧬️mutations/🖍️set-detail/📦️packages/🦀️rust` |
| `mut-any-201` | `A/🧬️schema/🧬️mutations/🧽️delete-detail/📦️packages/🦀️rust` |
| `mut-any-202` | `A/🧬️schema/🧬️mutations/🧩️create-view-template/📦️packages/🦀️rust` |
| `mut-any-203` | `A/🧬️schema/🧬️mutations/🎨️set-view-template/📦️packages/🦀️rust` |
| `mut-any-205` | `A/🧬️schema/🧬️mutations/🔎️create-view-filter/📦️packages/🦀️rust` |
| `mut-any-206` | `A/🧬️schema/🧬️mutations/🔬️set-view-filter/📦️packages/🦀️rust` |
| `mut-any-208` | `A/🧬️schema/🧬️mutations/👁️set-element-override/📦️packages/🦀️rust` |
| `mut-any-209` | `A/🧬️schema/🧬️mutations/🙈️set-view-category-override/📦️packages/🦀️rust` |
| `mut-any-210` | `A/🧬️schema/🧬️mutations/🫥️set-view-filter-override/📦️packages/🦀️rust` |
| `mut-any-211` | `A/🧬️schema/🧬️mutations/🥽️set-template-category-override/📦️packages/🦀️rust` |
| `mut-any-212` | `A/🧬️schema/🧬️mutations/🩻️set-template-filter-override/📦️packages/🦀️rust` |
| `mut-any-213` | `A/🧬️schema/🧬️mutations/〰️create-line-style/📦️packages/🦀️rust` |
| `mut-any-214` | `A/🧬️schema/🧬️mutations/✒️set-line-style/📦️packages/🦀️rust` |
| `mut-any-216` | `A/🧬️schema/🧬️mutations/🖋️set-object-style/📦️packages/🦀️rust` |
| `mut-any-217` | `A/🧬️schema/🧬️mutations/📦️create-scope-box/📦️packages/🦀️rust` |
| `mut-any-218` | `A/🧬️schema/🧬️mutations/🗳️set-scope-box/📦️packages/🦀️rust` |
| `mut-any-219` | `A/🧬️schema/🧬️mutations/🧰️delete-scope-box/📦️packages/🦀️rust` |
| `mut-any-220` | `A/🧬️schema/🧬️mutations/☁️create-revision-cloud/📦️packages/🦀️rust` |
| `mut-any-221` | `A/🧬️schema/🧬️mutations/🌩️set-revision-cloud/📦️packages/🦀️rust` |
| `mut-any-222` | `A/🧬️schema/🧬️mutations/🌤️delete-revision-cloud/📦️packages/🦀️rust` |
| `mut-any-223` | `A/🧬️schema/🧬️mutations/🔑️create-keynote/📦️packages/🦀️rust` |
| `mut-any-224` | `A/🧬️schema/🧬️mutations/🗝️set-keynote/📦️packages/🦀️rust` |
| `mut-any-225` | `A/🧬️schema/🧬️mutations/⛔️delete-keynote/📦️packages/🦀️rust` |
| `mut-any-226` | `A/🧬️schema/🧬️mutations/🏷️set-element-keynote/📦️packages/🦀️rust` |
| `mut-any-227` | `A/🧬️schema/🧬️mutations/🧱️create-foundation-type/📦️packages/🦀️rust` |
| `mut-any-228` | `A/🧬️schema/🧬️mutations/⚒️set-foundation-type/📦️packages/🦀️rust` |
| `mut-any-229` | `A/🧬️schema/🧬️mutations/🪨️delete-foundation-type/📦️packages/🦀️rust` |
| `mut-any-230` | `A/🧬️schema/🧬️mutations/⚓️create-foundation/📦️packages/🦀️rust` |
| `mut-any-231` | `A/🧬️schema/🧬️mutations/🔩️set-foundation/📦️packages/🦀️rust` |
| `mut-any-232` | `A/🧬️schema/🧬️mutations/🪓️delete-foundation/📦️packages/🦀️rust` |
| `mut-any-233` | `A/🧬️schema/🧬️mutations/⛰️create-terrain/📦️packages/🦀️rust` |
| `mut-any-234` | `A/🧬️schema/🧬️mutations/🏔️set-terrain/📦️packages/🦀️rust` |
| `mut-any-235` | `A/🧬️schema/🧬️mutations/🌋️delete-terrain/📦️packages/🦀️rust` |
| `mut-any-236` | `A/🧬️schema/🧬️mutations/📍️edit-terrain-points/📦️packages/🦀️rust` |
| `mut-any-237` | `A/🧬️schema/🧬️mutations/🟫️create-building-pad/📦️packages/🦀️rust` |
| `mut-any-238` | `A/🧬️schema/🧬️mutations/🛠️set-building-pad/📦️packages/🦀️rust` |
| `mut-any-239` | `A/🧬️schema/🧬️mutations/🚜️delete-building-pad/📦️packages/🦀️rust` |
| `roof-forms` | `A/🧬️schema/💡️inferences/⛺️roof-forms/📦️packages/🦀️rust` |
| `site-patches` | `A/🧬️schema/🔺️diff/🩹️patches/🏔️site/📦️packages/🦀️rust` |
| `site-records` | `A/🧬️schema/📸️snapshot/🧱️entities/🏔️site/📦️packages/🦀️rust` |
| `site-rules` | `A/🧬️schema/🧬️mutations/🧰️site-rules/📦️packages/🦀️rust` |
| `site-values` | `A/🧬️schema/📸️snapshot/🏔️site-values/📦️packages/🦀️rust` |
| `spots` | `A/🧬️schema/💡️inferences/🎯️spots/📦️packages/🦀️rust` |
| `terrain` | `A/🧬️schema/💡️inferences/⛰️terrain/📦️packages/🦀️rust` |
| `underlay-commands` | `A/✏️editor/🎮️commands/🖇️underlays/📦️packages/🦀️rust` |
| `underlay-import` | `A/🚪️io/📥️import/🖇️underlay/📦️packages/🦀️rust` |
| `underlay-kit` | `A/🧬️schema/🖇️underlay-kit/📦️packages/🦀️rust` |
| `units` | `A/🧬️schema/💡️inferences/📏️units/📦️packages/🦀️rust` |
| `winders` | `A/🧬️schema/💡️inferences/🐚️winders/📦️packages/🦀️rust` |

## History identity guard: new crate `semio-os-store-engine-replay-census` (uncompiled)

`S` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine`. The crate comes with `history-id-guard-1223.patch`.

1. Root `Cargo.toml`, `[workspace] members` (beside the `🗄️stage` row):
   `    "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🧮️replay-census/📦️packages/🦀️rust",`
2. `Cargo.lock`: the new package and its row under `semio-os-store-engine` (`--locked` runs fail until then).
3. `🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/📦️crate-boundaries/🔣️.json`, beside `semio-os-store-engine-stage`:
   `{ "package": "semio-os-store-engine-replay-census", "manifest": "🔨️modules/🏪️store/⚙️engine/🧮️replay-census/📦️packages/🦀️rust/Cargo.toml", "entry": "🔨️modules/🏪️store/⚙️engine/🧮️replay-census/🦀️.rs", "maximumActiveLines": 1000, "forbiddenDependencies": ["semio-os-kernel", "semio-plugin", "semio-framework"] }`
4. Not checked: whether `🦑️repo/…/📚️library/🔣️taxonomy.json` needs the folder `🧮️replay-census`.
