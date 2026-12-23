# 🏗️ Flow BIM extension

Code: `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim`

## 🧭️ Design

- Every operator is one row of a table (`Definition`: ids, channels with types and defaults, pure function). `🛠️operator` turns rows into channel specifications and engine operators.
- Domain code works on its own data tree (`🧰️model`), never on engine dictionaries. Arguments are decoded on entry and encoded once on success, so no dictionary is dropped on a refusal path.
- All operators are immediate. Work is linear or `n log n` in the model size and bounded by 20 000 elements and 32 levels; beyond that the operator refuses.
- Ids: `<kind>-<FNV-1a 64 of the canonical content>`, or the `id` input when given. The same input always gives the same id. Two identical elements at the same place therefore share an id, and `bim.check.model` reports it.
- Lengths are metres, angles **degrees**.

## 📇️ Operators

| Group | Ids (`bim.` prefix) |
|---|---|
| Elements | `element.` `material`, `space`, `wall`, `slab`, `column`, `window`, `beam`, `door`, `opening`, `roof` (flat, gable, hip), `stair`, `railing`, `curtainWall`, `foundation`, `furniture` |
| Assembly | `assemble.story`, `assemble.building` |
| Structure | `structure.` `site`, `grid`, `storeys`, `populate`, `zone`, `group`, `place` |
| Data | `data.` `setProperty`, `getProperty`, `properties`, `classify`, `layer`, `setLayers`, `layers` |
| Query | `query.` `byType`, `byStory`, `byProperty`, `count`, `tree`, `parents`, `children` |
| Measure | `measure.` `floorArea`, `grossVolume`, `area`, `volume`, `wallLength`, `windowToFloor`, `materials`, `storyAreas` |
| Check | `check.model` |
| Schema components (engine-made) | `material`, `space`, `wall`, `slab`, `column`, `window`, `story`, `building` |

Existing ids and channel names are unchanged. Existing element operators gained optional inputs (position, `name`, `id`, `material`).

Behaviour changes: sizes must be greater than zero (before, any number passed); story and building ordering of variadic slots is numeric (before, slot `10` sorted before `2`: the audit finding on `list_from_variadic` and `collect_elements_and_spaces`; both functions are gone, and two cases with 12 stories and 12 elements guard the order).

## 📐️ Quantity rules

- Area: wall and curtain wall `length × height`; slab and foundation `width × depth`; roof plan area with overhang, divided by `cos(pitch)` when gable or hip; space its `area`.
- Net: gross minus the windows, doors and openings placed in the element (scaled by the roof factor).
- Volume: face area × thickness; column `width × depth × height`; beam `length × width × depth`; space `area × height`.
- Floor area per story: slab area, or space areas when there is no slab. Gross volume: that × story height.
- Story areas: gross is slab area (else spaces + wall and column footprints); net is space area (else gross − footprints).
- Window to floor: window area ÷ gross floor area.
- Materials: net face area × layer thickness per layer, else net volume of the element's material; mass = volume × density.

## 🔁️ Mapping to the BIM model artifact

Read from `✏️s/🔌️plugins/🏙️bim/…/🧬️schema/📸️snapshot/🔣️.json`. BIM angles are radians: multiply `angle`, `pitch`, `trueNorth` by π/180. BIM keys entities by id and splits types from instances; the writer must create one type per distinct build-up or profile.

| Flow | BIM model |
|---|---|
| `material` name, category, density, conductivity, specificHeat | `materials` (`specific_heat`; `color` needs a default) |
| `wall` | `walls`: axis `Line` from (x, y) over `length` at `angle`, location `Center`, top `Unconnected{height}`; thickness or layers → `wall_types.layers` |
| `slab` | `slabs`: rectangle `boundary`, openings → `holes`; layers → `slab_types` |
| `roof` flat, gable, hip | `roofs`: rectangle `footprint`, `RoofShape`, `overhang`, `base_offset` ← z; `roof_types` |
| `column` | `columns` + `column_types` (`Profile.Rectangle`, `material`), top `Unconnected{height}` |
| `beam` | `beams` + `beam_types`, axis as for walls, `top_offset` from z and story height |
| `window`, `door` (hosted) | `window_types`/`door_types` (width, height, sill, leaves) + `openings{host, offset, …}` |
| `opening` | `openings` kind `Void{width, height}` |
| `stair` | `stairs`: start, `direction` ← angle, flight `Straight`, top `Unconnected{rise}`, `max_riser`, `min_tread` ← tread |
| `railing` | `railings`: two-point path, `height`, `post_spacing` |
| `curtainWall` | `curtain_walls` + `curtain_wall_types` (`u_grid`/`v_grid` `Spacing`) |
| `furniture` | `components{position, rotation}` + `families{name ← typeName, category Furniture}` |
| `space` | `spaces`: number, name, usage, boundary `Explicit` rectangle when `width` > 0 |
| `zone` members | `zones{name, category}`, `spaces[].zone` |
| `story` | `storeys{building, name, level, height}` |
| `building`, `site`, grid lines | `buildings`, `sites`, `grids{label, start, end}` |
| `properties` | `properties[element][set][name]` as `Text`, `Real`, `Integer`, `Boolean` |
| `classifications` | `classifications[element][system]` |
| layer `material`, `thickness`, `function` | `Layer` |

Without equivalent: `foundation` (closest: a slab with negative offset), `group` (closest: worksets), material `strength`, space `height` and entered `area` (BIM derives area), furniture `width`/`depth`/`height` (family geometry), railing `posts`, stair `risers`/`riser`/`going`, curtain wall `panels`, roof `rise` (all derived in BIM).

## 🧪️ Tests

- `🧪️tests/🧫️fixtures/🔣️.json`: 178 shared cases, at least normal, edge and refusal for each of the 55 operators.
- `🧪️tests/🔬️unit/🦀️.rs`: runs all cases through `Registry::dispatch_cold`; completeness (cases, translations, icon, value types, short names); manifest; extension bundle.
- `🧪️tests/🔬️oracle/🟦️.ts`: independent TypeScript computation of the same cases (`polygon-clipping`, `d3-polygon`, BigInt hashing).

## 🗂️ Files

New: `🧰️model`, `🛠️operator`, `🧱️elements`, `🏢️structure`, `🏷️data`, `🔎️query`, `📐️quantity`, `✅️check` (each `🦀️.rs`), `🌐️translations/🔣️.json`, fixtures, oracle. Changed: `🦀️.rs`, `🧪️tests/🔬️unit/🦀️.rs`.

## 📌️ Open

- **Rust is not yet compiled or run** (only the main session's combined build does that). The TypeScript oracle passes all 180 checks through `ts-tests.sh`. Its schema component reference now refuses an entirely empty input, as the engine does (`NoInputProvided`); declared defaults apply only once a field or instance is given.
- Applied from `core-extension-registry.md`: `extension_manifest_json` uses `extension_manifest` with the translations file, the bundle contributes one `flow_extension_topic`, unit and guest tests expect one topic, `Cargo.toml` description updated. The app names are gone.
- Code was read against the engine, `authoring` and manifest signatures; no error found by reading.
- Parity to watch in the first run: spaces are sorted by x then id in Rust and by x only in TypeScript; roof `rise` in TypeScript uses the input pitch.
- `🧩️component/🔣️.json` and `🛂️.descriptor.semio` are regenerated by the build.
- The auto-generated schema component operators `bim.<schema>` get engine-derived short names that collide (`bim.story`: `elements` and `elevation` are both `EL`); only the engine can fix this.
- All operators evaluate immediately, bounded at 20 000 elements; none reports progress or can be cancelled.
