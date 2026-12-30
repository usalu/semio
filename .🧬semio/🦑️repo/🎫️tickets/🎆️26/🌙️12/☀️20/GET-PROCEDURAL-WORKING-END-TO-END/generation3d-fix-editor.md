# 🛠️ Generation3d editor/viewer fixes, 2026-12-22

`G` = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d`, `S` = `G/🏅️standards/🔖️1/🪆️subsets/✳️any`. No cargo, Rust or wasm build ran: every Rust change is checked by reading definitions only.

## Findings

| # | Verdict | Evidence and action |
|---|---|---|
| 1 | confirmed, fixed | `slider_2@number->brep_prim3d_sphere_3@radius` labelled "Torus Major Radius". Relabelled "Sphere Radius"; wiring, geometry fixtures and volumes unchanged. |
| 2 | partly wrong | The 3D leaf walk draws geometry only, but all three preview windows already list every channel in a Values tree, so scalars were reachable. Real defects fixed: typed values read out as raw `{"$schema":…,"value":…}` dictionaries (a preview sink split into `$schema`/`value` rows), and a selected `outputPreview` widget showed only its id. |
| 3 | confirmed, fixed | Inspector and graph outline showed only "Evaluation failed"/"Error". The inspector now has an `….error` row with the returned text (widget entry, else status `message`, else document `error`; long text paged) behind the localized lead; the outline row reads "Error: …"/"Fehler: …". The text itself is shown verbatim as the evaluation returns it (`EvalError` Display, untranslated). |
| 4 | confirmed, fixed | `setShowMode`/`cycleShowMode` named "graph"/"result"; they now name shaded, shaded + edges, wireframe, points. |
| 5 | confirmed, not fixable in `G` | See "Diff needed outside G". |
| 6 | confirmed, fixed | Editor manifest and viewer manifest each repeated nine options; both now map `examples()`. Viewer package gains `semio-s-artifact-procedural-3d-examples` (Cargo.toml and `G/Cargo.lock`). |
| 7 | confirmed, fixed | Added and registered the Mesh Workbench Rust test. |
| 8 | wrong as stated | `preview=false` on the `brep.mesh.toBrep` node is deliberate (its TS test asserts it; `extrude` is the previewed node; enabling it would draw a duplicate solid). Only the misleading node id was fixed: `preview` → `toBrep`. |
| 9 | confirmed, **not done** | See "Open: STEP export". |
| 10 | rejected | `editable_field` renders `kind == None` (boolean) as a checkbox toggle; `change-widget-input` reads `Atom::Boolean`. |
| 11 | half confirmed, fixed | `variable` has name/type/value rows. `inputImage` had no editor, no inspector row and no 3D operator reading images: removed from the palette and the `addWidget` roster/schema. Imported documents still carry it. |
| 12 | rejected | The flow host's connect authoring refuses with `IncompatiblePortTypes`. |
| io 3 | confirmed, fixed | `importStep` did `.take(1)`; several solids now become one compound, catalogue description (en/de) updated. |
| io 4 | confirmed, report only | `G` declares no model unit (catalogue `length` is unitless; the workbench fixtures say "world"). `brep.interchange.exportStep` calls the stdio codec, which writes `.MILLI.`; the unit must be decided in the codec/model, not in `G`. |
| io 14 | rejected | `stl/ascii` serializer calls `encode_stl_ascii` (ASCII). The binary writer is the `brep.interchange.exportStl` widget, whose description and import twin say binary base64. |

## Open: STEP export (#9)

The document export pipeline consumes tessellated meshes; exact B-rep handles live only in the brep extension actor. A sound implementation needs either (a) a retained export route that invokes `brep.io.exportStep` for the previewed solids and downloads the reply (editor and viewer command, dispatch, publication contracts), or (b) reading the `step` output of an authored `brep.io.exportStep` node, which makes the user add a node first. Both also need a `step` row in `EXPORT_FORMATS`, `export_stdio_kinds`, the artifact claim, the add-widget format enum and the artifact-surface fixtures/laws (one of which asserts `step` is refused). Not attempted: too wide to write without a compiler while others build on `G`.

## Diff needed outside G (#5)

`🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧬️schema/📸️snapshot/🧱️document-model/🦀️.rs`, `Widget::InputSlider`:

```diff
     InputSlider {
         id: String,
-        label: String,
+        label: OrderedMap<String>,   // BCP-47 tag → text, no default language
```

with the same change in the flow schema JSON, DSL (`label={en="Height" de="Höhe"}`), SQLite projection/reconstruction, flow bridge, and in `G` the DSL mirror, mounted snapshot assignment and the eleven example sliders. Translations: Height/Höhe, Width/Breite, Size/Größe, Column Height/Säulenhöhe, Fillet Radius/Verrundungsradius, Profile Radius/Profilradius, Sphere Radius/Kugelradius, Side Count/Seitenzahl, Shell Thickness/Wandstärke, Inset/Einrückung, Extrusion/Extrusion, Extrusion Distance/Extrusionslänge.

Optional, outside `G`: none of the preview windows' `status_json.widgetErrors` has a consumer in the World3d host (grep found none).

## Journeys (not edited; for the journey owner)

- Sphere-cut slider label: "Torus Major Radius" → "Sphere Radius".
- Mesh Workbench node id `preview` → `toBrep` (graph rows, wires, handle ids). Row counts unchanged.
- Palette no longer has the Image input row (one row fewer in its group).
- New inspector rows: `procedural-play-inspector.error`, `procedural-play-inspector.value` (output preview).
- Values tree: typed number/text/boolean summaries are bare (`→ 37.5`); a preview sink has one `widget@value` row per direction.
- Graph outline error description: "Error: <text>" / "Fehler: <text>".

## Files changed

- `G/🦀️.rs`, `G/Cargo.lock`
- `S/✏️editor/📌️panels/🔍️inspection/🦀️.rs` (+ unit test, `🧫️fixtures/🧯️evaluation-failure.{json,test.ts}`)
- `S/✏️editor/📌️panels/🛍️catalogue/🦀️.rs`
- `S/✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️flow/🦀️.rs` (+ unit test)
- `S/✏️editor/🎮️commands/🧩️add-widget/{🦀️.rs,🧬️schema/🔣️.json,🧪️tests/🧫️fixtures/🔣️.json}`
- `S/👁️viewer/📜️viewer-manifest/🦀️.rs`, `S/👁️viewer/📦️packages/🦀️rust/Cargo.toml`
- `S/🧵️preview-eval/📈️status-json/🦀️.rs` (+ channel-geometry test, `🧫️fixtures/🔢️typed-readout.{json,test.ts}`)
- `S/🚪️io/📐️geometry/💾️brep-interchange/🦀️.rs` (+ unit test, `🧫️fixtures/🧊️multi-solid.{json,test.ts}`), `S/🧬️schema/🗂️catalogue/🔣️brep-interchange.json`
- `S/📚️examples/🦀️.rs`, sphere-cut DSL, TS test and `🎚️sliders.json`; workbench DSL, TS test, new Rust test; `🧪️tests/🧫️fixtures/📚️roster.{json,test.ts}`
- `S/🧪️tests/🧫️fixtures/👁️show-modes.{json,test.ts}`

## TypeScript runs

**No TypeScript test of this work has a verdict.** Local runs stayed queued behind other agents and were stopped on the coordinator's instruction. The only run id of mine is `20261222T135953757Z-84257-1lfn9o` (`repo fleet run` of the show-modes law: refused, no idle machine, nothing executed). While stopping my queued runs I matched processes by my scratchpad log names, which sibling agents appear to share; if another agent lost a run writing `ts.log`/`laws.log` around then, that was me.

### TypeScript files still needing a verdict (paths under `S`)

- `🧪️tests/🧫️fixtures/👁️show-modes.test.ts`
- `📚️examples/🍩️sphere-cut-with-torus/🧪️tests/🧩️example/🟦️.ts`
- `📚️examples/🥽️mesh-workbench/🧪️tests/🧩️example/🟦️.ts`
- `📚️examples/🧪️tests/🧫️fixtures/📚️roster.test.ts`
- `🧵️preview-eval/🧪️tests/🧫️fixtures/🔢️typed-readout.test.ts`
- `✏️editor/📌️panels/🔍️inspection/🧪️tests/🧫️fixtures/🧯️evaluation-failure.test.ts`
- `🚪️io/📐️geometry/💾️brep-interchange/🧪️tests/🧫️fixtures/🧊️multi-solid.test.ts`
- `generation3d-owned-laws.ts` (ticket folder; covers add-widget, whose fixture and schema changed)

The new tests were written before the fixes, but no red run is on record.

## Still needing a Cargo verdict

| Package | Tests / reason |
|---|---|
| `semio-s-artifact-procedural-3d-editor-panels` | inspection unit (`inspector_shows_the_returned_refusal_and_the_output_preview_value_in_both_languages`, existing output laws), catalogue unit |
| `semio-s-artifact-procedural-3d-mode-edit` | flow window `flow_graph_node_status_is_localized` |
| `semio-s-artifact-procedural-3d-preview-eval` | channel-geometry (`typed_scalars_read_out_as_one_bare_value_per_channel`) |
| `semio-s-artifact-procedural-3d-io-geometry` | brep-interchange (`a_step_text_with_several_solids_imports_every_one`) |
| `semio-s-artifact-procedural-3d-examples` | `mesh_workbench_tests` |
| `semio-s-artifact-procedural-3d-add-widget` | creation command fixture |
| `semio-s-artifact-procedural-3d-viewer` | builds with the new dependency; viewer unit tests |
| `semio-s-artifact-procedural-generation3d` | builds (roster, descriptions); manifest laws |
| composition / bridge workspaces | their `Cargo.lock` needs the viewer → examples edge; value-readout and example-geometry laws |

