# Doors: interface (stable names, use these)

`A` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any`. Files are written unmounted; mount order is in `mount-plan.md` section "Doors".

## Entity (`crate::model::Door`, `Model.doors: Vec<Door>`, placed after `fenestrations`)

```rust
pub struct Door { pub id: EntityId, pub name: String, pub surface_id: EntityId, pub construction_id: EntityId,
    pub area_m2: f64, pub height_m: f64, pub sill_height_m: f64, pub vertices_m: Vec<[f64; 3]> }
```

JSON snapshot keys are the field names (snake_case). `vertices_m` empty: rectangle derived from area, height and sill on the host, like a window.

**Thermal effect is given by the construction**: opaque layers only = opaque door; a glazing stack (pane, gas, pane, …) = glazed door. No extra flag. `Model::door_is_glazed(&Door) -> bool`. A door without layered glazing data (U-value/SHGC only) stays a `Fenestration`.

Rules (`Model::validate`): area, height > 0, sill >= 0; host and construction exist; construction is all opaque or a valid glazing stack; polygon (if any) >= 3 points in the host plane; openings (doors + windows) area <= host area; door id unique among surfaces, windows and doors; an interzone surface pair carries openings on one side only.

## Mutations (crate `semio-s-artifact-energy-model-mut-door`, alias `door_mutations`)

| Kind | Variant | Payload (JSON keys) | binaryTag | proto |
| --- | --- | --- | --- | --- |
| `create-door` | `CreateDoor` | `id, name, surfaceId, constructionId, areaM2, heightM, sillHeightM, verticesM, index` | 320 | 950 |
| `delete-door` | `DeleteDoor` | `id` | 321 | 951 |
| `rename-door` | `RenameDoor` | `id, newName` | 322 | 952 |
| `change-door-surface` | `ChangeDoorSurface` | `id, newSurfaceId` | 323 | 953 |
| `change-door-construction` | `ChangeDoorConstruction` | `id, newConstructionId` | 324 | 954 |
| `change-door-area` | `ChangeDoorArea` | `id, newAreaM2` | 325 | 955 |
| `change-door-height` | `ChangeDoorHeight` | `id, newHeightM` | 326 | 956 |
| `change-door-sill-height` | `ChangeDoorSillHeight` | `id, newSillHeightM` | 327 | 957 |
| `replace-door-vertices` | `ReplaceDoorVertices` | `id, newVerticesM` | 328 | 958 |

Builders: `crate::door_mutations::create_door(id, name, surface_id, construction_id, area_m2, height_m, sill_height_m, vertices_m, index)`, `delete_door(id)`, `rename_door(id, name)`, `change_door_surface(id, surface)`, `change_door_construction(id, construction)`, `change_door_area|height|sill_height(id, value)`, `replace_door_vertices(id, ring)`. `index: Option<u32>`.

Ledger numbers 950-958, not the 237-245 of `hvac-schema-steps.md` section 1 (reserved for this task).

## Behaviour other code gets

- `delete-surface` removes the wall's doors with its windows; its inverse restores them. `delete-zone` still restricts while surfaces exist.
- `delete-construction` refuses while a door uses it.
- Moving walls: `move-selection` carries doors (mount-plan "Doors", part M). Parametric doors (empty `vertices_m`) follow any wall change by themselves; `replace-surface-vertices` moves authored polygons of neither windows nor doors, so planners emit `replace-door-vertices` beside it, as they do for windows.
- Deleting a door: `delete-door`. Copying a zone: `create-door` with `surfaceId` of the copied wall.

## Engine input (for energy-engine; no engine solver file touched)

Input: `Model.doors`, `Model::door_is_glazed`, `Model::door_refusals` (also call it from the job's incremental validation; `validate()` already will).

| Where (`E`) | Change |
| --- | --- |
| `🧠️precompute/🏗️precompute-builder` | Opaque door: one `SurfacePrecompute` per door with the door's construction and area; zone, normal, boundary, sun and wind exposure and multiplier from the host, so the opaque balance does solar, convection, radiant exchange and storage. Glazed door: handled as a window with `glazing_construction_id = door.construction_id` (stack optics; the scalar U/SHGC/VLT of `Fenestration` are superseded), no frame or shading fields. Host opaque area = host − windows − doors. Polygon: `vertices_m`, else `place_aperture` with doors and windows counted together as siblings; door polygons are openings for sky shading. |
| same, interzone | An opening of an interzone surface is on both sides (validation allows rows on one side only): derive the partner's door or window with reversed ring, partner zone and reversed layers. |
| `🌰️kernel/🧮️zone-balance` | Interzone window or glazed door: outer face sees the partner face temperature, no exterior solar; solar through it: finding `interzone-window-solar`. |
| `🌰️kernel/🧾️coverage` | Row `doors` (Honoured), fixture, en/de texts. |
| `🧾️results` | Surface result rows keyed by door id (unique among surfaces, windows, doors). No sizing change. |

Test first: a wall with an opaque door of the wall's own construction gives the loads of the plain wall. Third party: EnergyPlus 25.2 `FenestrationSurface:Detailed` of type `Door` and `GlassDoor`, exterior and interzone.

## Differences from `schema-change-design.md` section a

Glazed doors are doors (construction decides), not only windows. Both sides of a pair are refused by `Model::validate` (`openingPair`), not by the create mutations (the retained paths have no such rule). Importers that write a window on both faces of a pair (IDF, epJSON) must collapse them to one.
