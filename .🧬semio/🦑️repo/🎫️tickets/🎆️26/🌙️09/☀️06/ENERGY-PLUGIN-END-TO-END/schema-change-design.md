# Combined snapshot schema change: doors and HVAC inputs, plus row 1

2026-12-23. Design only, from source reading. Nothing edited, built or run.

`A` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine`.
Basis: `ux-gap-audit.md`, `engine-status.md`, `hvac-wiring.md`, `hvac-inputs-{shw,plant,air,other}.md`, `hvac-zone-unit-rules.md`. `hvac-schema-steps.md` did not exist at writing time: check it against section b when it appears.

## Decisions

1. **New collection `doors`**, not a `kind` on `Fenestration`. A door is opaque: construction, no U/SHGC/VLT/frame/overhang/fin. The engine solves it with the opaque surface balance. Glass doors stay fenestrations.
2. **One row per opening, also between zones.** An opening (door or window) on an `Interzone` surface applies to both sides of the pair; the engine and exporters derive the mirror (reversed ring, partner zone, reversed layers). No partner id, no pair invariant, no paired mutations. Refuse openings on both surfaces of one pair. `Fenestration` needs no new field.
3. **One schema pass** for doors and every input change, so snapshot, diff, SQLite and fixtures change once.

## a. Doors

```rust
pub struct Door { id: EntityId, name: String, surface_id: EntityId, construction_id: EntityId,
    area_m2: f64, height_m: f64, sill_height_m: f64, vertices_m: Vec<[f64; 3]> }
// Model.doors: Vec<Door>
```

Validation: area and height > 0; host exists; polygon rule of `Fenestration::polygon_fits`; construction exists, has only opaque layers; door plus window area <= host area; id unique across surfaces, fenestrations and doors (all three key surface results).

### Engine

| Where | Change |
| --- | --- |
| `🔋️model` | struct, `Model.doors`, validation and refusals in `🚫️refusal` |
| `🧠️precompute/🏗️precompute-builder` | each door becomes a `SurfacePrecompute` (construction chain; zone, normal, boundary, exposure from host), so solar, convection, radiant exchange and storage come from the existing opaque path; subtract its area from the host; count doors and windows together as siblings in `place_aperture`; add door polygons to the host's openings for sky shading |
| same, interzone | derive the partner door surface; derive the partner window for interzone windows |
| `🌰️kernel/🧮️zone-balance` | interzone window: outer face sees the partner face temperature instead of weather and sky, no exterior solar. Solar and daylight passing between zones: not modelled at first, finding `interzone-window-solar` |
| `🌰️kernel/🧾️coverage` | row `doors` (Honoured), fixture, en and de texts |
| `🧾️results`, sizing | rows keyed by door id; no sizing change (loads come from the surface balance) |

Test first: a wall with a door of the wall's own construction gives the same loads as the plain wall. Third-party check: EnergyPlus 25.2 `FenestrationSurface:Detailed` of type `Door`, exterior and interzone.

### gbXML import (`A/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml/🦀️.rs`)

- `decode_opening`: `NonSlidingDoor`, and `SlidingDoor` without `windowTypeIdRef`, become a `Door`. Construction from `constructionIdRef`; else from `U-value` as a synthesized construction; else the host's construction with a notice. `Air` stays skipped with a notice.
- Interzone branch: replace the `gbxml.opening.interior-skipped` notice by decoding each opening once on the first surface. Windows become fenestrations, doors become doors.
- Id base for doors beside `FENESTRATION_BASE`; corpus case with an exterior door, an interior door and an interior window.

### Mutations (new group `A/🧬️schema/🧬️mutations/🚪️door`, on the fenestration leaf pattern)

`create-door` (full row, `index`), `delete-door`, `rename-door`, `change-door-surface`, `change-door-construction`, `change-door-area`, `change-door-height`, `change-door-sill-height`, `replace-door-vertices`. Each has inverse, fixtures `applies`, `refuses`, `no-op`, en and de.

Changed behaviour: surface and zone delete treat doors like fenestrations (cascade or refusal, inverse restores); `delete-construction` refuses while a door uses it; `create-fenestration` and `change-fenestration-surface` refuse the second surface of a pair that already has openings; so do the door equivalents.

## b. HVAC inputs

| Change | Shape | Mutations |
| --- | --- | --- |
| `ZoneEquipmentAssignment.design` | enum already in the model crate, plus `continuous_fan`. Flat wire: tag, source, flags heating, cooling, continuous_fan, and 7 numbers (`parts()`) | `replace-zone-equipment-design`; `create-zone-equipment` gains the flat fields |
| `ShwSystemConfig` | +`ua_w_per_k`, `source`, `efficiency`, `mains_temperature_c`, `ambient_temperature_c`, `peak_draw_l_s` | create payload grows; `change-shw-system-{loss-coefficient,mains-temperature,ambient-temperature,peak-draw}`, `replace-shw-system-heater` |
| `plant_equipment: Vec<PlantEquipment>` | `id, name, design: Boiler \| Chiller \| HeatPump` with rating and curves | `create-`, `delete-`, `rename-plant-equipment`, `replace-plant-equipment-design` |
| `loop_pumps: Vec<LoopPump>` | keyed by `loop_id` | `set-loop-pump`, `clear-loop-pump` |
| `plant_connections: Vec<PlantConnection>` | keyed by `equipment_id`; optional heating and cooling loop | `set-plant-connection`, `clear-plant-connection` |
| `air_system_designs: Vec<AirSystemDesign>` | coils, economizer, recovery optional; nested `terminals` list | `create-`, `delete-`, `replace-air-system-design` |
| `airflow_network: Option<AirflowNetworkDefinition>` | **replaces** `zone_node_ids`, `outdoor_node_id`, `link_ids`: `zone_ids`, `wind_speed_ratio`, `paths[]` (neighbour `Zone` or `Outdoors` with coefficients; component `Crack` or `Opening`; optional schedule) | `create-`, `delete-airflow-network`, `change-airflow-wind-speed-ratio`, `add-`, `remove-airflow-zone`, `create-`, `delete-airflow-path`, `replace-airflow-path-component`, `change-airflow-path-{elevation,neighbour,schedule}`; retire `replace-airflow-network` |
| `RefrigerationSystemConfig` | -`case_count`; +`load_schedule_id`, evaporating temperature, compressor count, two `[f64; 10]` curves, condenser rating, limits, fan, defrost power | create payload grows; `change-refrigeration-{design-load,load-schedule,defrost-schedule,evaporating-temperature,compressor-count,defrost-power}`, `replace-refrigeration-{compressor,condenser}` |
| `WaterSystemConfig` | -`fixture_count`; +`pumping_head_pa`, `pump_efficiency` | `change-water-system-{pumping-head,pump-efficiency}`; retire the fixture count leaf |
| `FaultDefinition` | `fault_type` becomes `parameters` (`ThermostatOffset`, `BoilerDegradation`, `ChillerFouling`, `DamperStuck`, `CoilFouling`); `start_schedule_id` becomes `availability_schedule_id` | `replace-fault-parameters`, `change-fault-{severity,availability-schedule,target}`; retire the old type and schedule leaves |

Fault targets now depend on the new collections (boiler and chiller in `plant_equipment`, damper on an air loop's outdoor air system), so deleting a target must refuse or cascade, with restoring inverses.

Validation and refusal codes are those of the input files. Cascades with restoring inverses: plant loop delete (pump, connection sides), zone equipment and zone delete (connection). Refusals: deleting a loop, manager, zone or schedule that an air design references; changing loop flow, zones or outdoor air so a design becomes invalid; `remove-airflow-zone` while a path uses it; two faults of one kind on one target; `plant-loop/add-equipment` with unknown or wrong-kind equipment; a `design` kind that does not fit `equipment_type`.

**Tags:** `hvac-wiring.md` names 313 as the next free tag, but `📓️mutation-tag-ledger.md` has 313 landed (`add-construction-layer`). Allocate every new leaf from the ledger and record it there first.

## Artifact files to change (both sections)

| Area | Files under `A` | Note |
| --- | --- | --- |
| Snapshot schema | `🧬️schema/📸️snapshot/⚡️model/{🔣️.json,🟦️.ts}`; `📸️snapshot/{🔣️.json,🟦️.ts,🛰️.proto,🔗️.graphql,🦀️.rs}` and `🧬️schema/{🔣️.json,🟦️.ts,🛰️.proto,🔗️.graphql,🦀️.rs}` where they list collections | schema first; the four top-level proto/graphql files name no fenestration today, check before editing |
| Snapshot state | `📸️snapshot/🧳️state/{🦀️.rs,👁️read/🦀️.rs,🔺️diff/🦀️.rs,🪡️fields/🔎️key/🦀️.rs}`, `📸️snapshot/🌳️structure/🦀️.rs`, `📸️snapshot/🧬️original/🌱️genesis/🦀️.rs` | rows, reads, field keys for every new field and collection |
| Codecs | `📸️snapshot/🧬️original/{📜️carrier,📦️pack,🌉️bridge}`, `🧬️schema/🧾️descriptor/🦀️.rs`, `🚪️io/{💾️binary,📝️text}/{📸️snapshot,🔺️diff,🧬️mutations}` | snapshot and diff grammars look generic (verify); mutation protocol and grammar list every leaf |
| Diffs | `🧬️schema/🔺️diff/{🔣️.json,🟦️.ts,🦀️.rs}`, `🔺️diff/🧊️reference/{🔣️.json,🟦️.ts,🛰️.proto,🔗️.graphql}`, `🔺️diff/{🧱️entities,🩹️patch,🧬️original,🌉️native-cold}` | |
| Mutations | new leaves (groups door, plant-equipment, loop-pump, plant-connection, air-system-design, existing zone-equipment, shw-system, airflow-network, refrigeration, water-system, fault); delete retired leaves with their fixtures; aggregate `🧬️mutations/{🦀️.rs,🟦️.ts,🔣️.json,🛰️.proto,🔗️.graphql}`; `✨️derive`, `🧳️native`, `🧳️native-lifecycle`, `🌉️native-cold`, `📦️packages`; `T/🐍️generate-mutation-leaves.py` | |
| SQLite | `🚪️io/🪶️sqlite/📸️snapshot/{🗄️.sql,🗄️.d.ts,📏️cells,🏘️envelope,⚙️systems,🧾️row-codec,🛬️native,🟦️.ts,🦀️.rs}` | tables `energy_door(+_vertex)`, `energy_plant_equipment(+_curve)`, `energy_loop_pump`, `energy_plant_connection`, `energy_air_system_design(+_terminal)`; `energy_airflow_path(+_coefficient)` in place of the node and link tables; columns on zone equipment, SHW, refrigeration (curve child table), water and fault; floats keep the `_ieee754_bits` and `_class` pairs |
| Retained input | `🧵️simulation-session/🧮️retained-input/🦀️.rs` | every new collection, else a run silently lacks it |
| io import and export | epJSON importer (and `🔎️audit`) and encoder (`📐️geometry`, `🏷️names`), `🚪️io/📤️export/⚡️idf`, `📥️import/⚡️idf`, gbXML, semio `🏛️model` both directions, `🔺️mesh`, IFC import | interzone openings: export two objects, import collapses them |
| Editor catalogue | `✏️editor/🕹️interaction/🗂️catalogue/{🦀️.rs,🔣️.json,🔎️problems}`, `📌️panels/{🔍️inspection,🗿️artifact}`, `🔍️inspector`, `🎮️commands`, `🧮️reduce-and-helpers` (+`🧮️multi-edit`), `🎭️modes/✏️edit/🪟️windows/🧊️model` (visibility, draw gesture, view), `👁️viewer` model window, `🧵️simulation-session/🔣️.json` | door in the 3D view and tree; en and de labels |
| Fixtures and assets | mutation, snapshot, diff, SQLite corpus and io fixtures; `🖼️assets/*/🗣️.dsl.semio` | edit by hand: SHW, zone equipment, airflow, refrigeration, water and fault rows change shape; empty new collections if the DSL requires them |

Order: model crate, then artifact schemas, state, diff, SQLite, retained input (all inputs at once, zone rows default `Baseboard{Electricity, 1.0}`), then mutations, then kernel mounting, then io, then editor.

## Row 1: station summary right after import

**Reading before a run is possible; binding after import is not.**

### Host calls that exist

| Caller | Call | Note |
| --- | --- | --- |
| Command | `AsyncTask` in `Emit.tasks`; inside, `TaskCtx.host.resolve_link(link_json).await` (`🔌️plugin/🌐host/🦀️.rs`, `Effect::LinkResolve`), then `TaskResolution::Command` | spawned by the typed-operation publication path; no energy code uses it yet |
| Tool run factory | `ToolRunJobRequest.host` → `resolve_link_retained` | what the run does today |
| Window render | none: `ArtifactView` has no host | the window shows what a command stored |

`artifact_read` takes a document handle and lane, not a link, so it does not serve here.

### Plan (energy editor, no framework change for the read)

`select-weather-file` emits `bind_weather_file` plus a task: resolve the link, decode the EPW snapshot pack (as `LinkedWeather` does), `epw::summarize`, return a command that stores `{link, summary}` in window transient state (ephemeral, local). This also gives the location name. Show reading, failed and loaded states. After a reload nothing triggers it, so the window offers "Read station" while the stored link differs.

### Limits

- Browser (`🏪️store/👷️worker/🧷️actor-reservation/🔗️linked-read/🟦️.ts`): snapshot pins read the blob from the hub. Head and checkpoint pins need the EPW artifact **open** with a live execution lease, else `link-read.target-unavailable`. Missing there: admission of a read actor for a closed target.
- Native: the async import `link-resolve` answers `not_wired` (`🖥️host/📥️imports/🦀️.rs`). For the poll effect I found only the WIT conversion, no executor, in `🖥️host`, kernel and actor modules. Treat native as unsupported until tested.
- None of this was run.

### Missing piece: the import does not return the new address

The shell verb `openArtifactFile` creates the artifact and tells the requesting window nothing. Needed: an optional argument on that action, for example `bindAction`, so that after `openNaturalFileOwnerV1` succeeds the shell dispatches it to the originating window with `{ value: <artifact address> }`. Implement in `📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/{📨️program-invocation,🖱️shell-actions}` and `🛠️ShellHelpers/🧾️transfer-checkin-tutorial` (under `🧰️framework/🛍️products/💻️os/🔨️modules`), declare the argument with the action in the manifest, and give the native shell the same. The energy window then passes `bindAction: select-weather-file`, and the summary appears with no pasting.
