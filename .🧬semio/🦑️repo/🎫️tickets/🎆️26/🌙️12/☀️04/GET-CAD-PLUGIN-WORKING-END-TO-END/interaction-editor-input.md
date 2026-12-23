# editor-input: starting tools, reading the action line, single keys

Nothing here was compiled or run except `python3 -I` checks (no cargo, no `repo` test runs: coordinator rule).

## Faults (verified by reading)
1. Panes listed only `pane.model_definition_id()`; concrete and FEM definitions belong to no pane.
2. Suggestion ranking had no exact-key tier.
3. A typed number filtered suggestions by substring ("2" picked a mode).
4. Every key needed Enter/Space; `set.*` keys applied an event without a value.

## Decisions
- A pane is a discipline. `presentedBy` in `modelDefinition.json` names the pane definition that offers it (concrete -> building, FEM line/surface/solid -> structure). `presented_model_definition_ids` drives tool list, tool start and typology union (picking, visibility, inspection). Commits already land in the session pane's model child.
- Submit order: empty = the `f` transition; number = value; exact key, then event id; else the command line (tool start: exact key, id, id suffix).
- A `set.*` key arms the line with `set.<field> `; the number is appended and submitted.
- A cancel that changes neither state nor context ends the tool, so repeated Escape always leaves.
- `WindowEngagementPossible.shortcut` carries the chords (`f,enter`, `x,escape`, `u,backspace`). Users rebind or unbind through keybinding overrides `engagement.<eventIdCamel>`.
- One decision table in TypeScript (`ui/modules/⌨️engagement-keys`) and Rust (`layout::engagement_keys`), one fixture.
- Keys act from the viewport, window chrome, buttons (not Enter/Backspace/Space) and the empty action line; never while text is typed, in dialogs or menus. Tab only in the viewport.
- `[` `]` match the produced character, allowing Option and AltGr.
- A `cad-keys` status row lists key and label of the current state.

## Open
- Key collisions inside one pane (test `🔑️unique-keys/🐍️.py` fails, 3): building `m` (placeBeam, placeMushroomColumn), building `w` (placeWall, placeConcreteWall), structure `s` (constructSolidElement, constructSurfaceElement). Owner: tool agents.
- The TypeScript spatial runtime does not read `presentedBy`.
- wgpu: assumes `focused_id == None` means the viewport and that the action line's focused id equals `input.id`; Tab routing to the async handler and Option/AltGr characters are unverified.

## Test files to run
- `🧰️framework/🔨️modules/🖱️ui/🔨️modules/⌨️engagement-keys/🧪️tests/🟦️.test.ts`
- `.../🤝️window-engagement/⌨️keys/🧪️tests/🦀️.rs` (crate semio-ui-layout)
- `.../🕹️interaction/⌨️line/🧪️tests/🦀️.rs`, interaction unit tests
- `.../🧬️typology/🧪️tests/🔬️unit/🦀️.rs`, CAD kit/edit-mode unit tests
- wgpu `🎬️wgpu-window-actions-search-panes`, `🔬️wgpu-chrome-overlays-tour`
- React WindowSearch and Window tests

## Sub-object picking (React World3dHost with the Rust plugin)

### Trace (read in the code, nothing run)

Paths: H = `🧰️framework/.../📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost`, E = CAD `✳️any/✏️editor`.

- Instance rows carry no `componentSource` and no pick kind (`🚪️io/🗺️geometry-import/🌍️world-scene/🦀️.rs:14-29`).
- The scene always declares granularity `object` (`E/🎭️modes/✏️edit/🦀️.rs`, `CAD_WORLD_PICK_GRANULARITY`), the selection lane publishes no `targets` (`world_selection_json`, ~l.229), and no CAD code reads the active granularity. So the host's targets stay `{mesh:true}`: **faces and edges cannot be picked in the CAD app at all**; switching the granularity in the shell changes nothing. This corrects the earlier reading "only after switching to edge".
- Hover and click: `H/🧱️instance-layers/🧊️instance-node/🟦️.tsx` (mesh face ~l.180-240, lines ~l.256-290). With `edge` targets off, a line only answers for a curve-only mesh, as the whole object (`world3dLinePick`, `H/🔗️instance-selection/🟦️.ts:778`).
- Id sent: a whole object sends `interactionSelect` with the object id (`handleInstancePointerDown`). A component would send `<id>.<element>.<tessellation index>` (`world3dComponentInteractionTarget`, l.794).
- `pickTargetsJson` has no consumer in the React host; the engagement preview only draws the candidates.
- Engine: the session reads `ctx.interaction.ids` on submit, possible-select and pointer down (`E/🎮️commands/🤝️engagement/🦀️.rs` `inject`). `selection_record` (`E/⚙️engine/🕹️interaction/🦀️.rs` ~l.750) finds objects by id; `object.edge.N` matches no object and has no `#`, so it becomes `{id, kind:"object"}` with no bounds, is in no curve index (`scene.wires` drops it), and every commit refuses it as not in the document.
- `accept` of a state is metadata only: neither engine nor host filters by it. Guards test geometry (bounds, straight ends).
- A click during a tool today sends `worldPointerDown` with the selection from **before** the click, then `interactionSelect`, which changes the normal selection; several operands need Shift-click and reach the tool only with the next Enter or pointer down.

Curves: clicking a drawn curve is enough to make it the selection (whole object, kind `wire`, or `edge` when straight), so trim, fillet and loft can get their operands, one Enter or pointer down later. They are not blocked by the missing sub-element picking.

Unusable in the browser today (from the accept lists, no run):

- `measure.distance` (vertex only): no vertex can be picked, the tool cannot be used at all.
- On a face of a solid (only a surface object counts as a face): `surface.construct`, `measure.area`, `feature.offsetSurface`, `constructSurfaceElement`, `constructSolidElement`, `constructBasePlate`, and the face branches of the reinforced column, internal wall and external wall.
- On an edge of a solid: the edge branches of fillet, chamfer, wall, slab, roof, hull and line-element construction; they work on curve objects.
- `entity.createAnchor`: no vertex or hit point; only hosting on a whole object.

### Design

- The guest publishes `selection.toolPick = {accept, picked}` while the current state takes a selection. The host derives what is pickable from `accept`; the user's selection and granularity are never touched, so there is nothing to restore.
- In tool-pick mode the host picks itself, in screen pixels (vertex 10, edge 8), lines over surfaces, then nearest. An object whose kind is accepted is taken whole (a drawn curve satisfies `wire` and `edge`, a surface `face` and `shell`, a solid `solid` and `shell`); otherwise its accepted vertex, edge or face. A refused click shows an EN/DE status line.
- Hover outlines exactly the element a click would take; picked operands stay outlined.
- A click sends `worldToolPick {pane, id, granularity, position}`; r3f picking and `interactionSelect` are off meanwhile. The guest toggles the id in a session list (one-operand states replace it) and feeds the whole list as one `selection.changed` (`command.addSelection` replaces its field, so the full list is required).
- Persistent labels: `componentSource` on objects with labelled owned topology (R-edits below).

TypeScript (applied, uncompiled): `H/🎯️tool-pick/🟦️.ts`, `H/🎯️tool-pick/🪝️use-tool-pick/🟦️.tsx`, `H/🟦️.tsx`, `H/🔭️scene-schema/🟦️.ts` (`pickKind`, `toolPick`), `H/🧱️instance-layers/🟦️.tsx`, `H/👆️pointer-and-drop/🔸️handle-pointer-up/🟦️.ts`. Fixture `H/🧪️tests/🧫️fixtures/🎯️tool-pick.json`, test `H/🧪️tests/🎯️tool-pick/🟦️.ts`. It is inert until the guest edits are applied.

### Open

- Tests to run: the new test, `🧩️component` (line-hit, raycast-toggle, instance-node-props), `👆️engagement-pointer`, and a typecheck of World3dHost.
- The wgpu host has no tool pick yet; the fixture is written for it.
- Commits that resolve operands by object id (trim, split, join, booleans, offset surface, the face area kernel query) still refuse a picked face or edge of a solid. Constructors that read only bounds and ends, and vertex distance, work with the component records.
- The candidate overlay (`pick_target_preview_items`) still draws all kernel targets in the hover colour; hover is therefore drawn in the warning tone. Once the wgpu host picks too, the overlay should be removed.
- A second finger that starts on a pickable element is consumed by the pick, so a pinch cannot start there.

## Sub-object picking: Rust edits (applied 2026-12-22)

Root: `/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/`. Each block replaces the single occurrence of *old* by *new*. Checked against the tree as unique when written; nothing compiled.

### R1 `🚪️io/🗺️geometry-import/📦️packages/🦀️rust/Cargo.toml`

old:

```
semio-framework-async = { workspace = true }
```

new:

```
semio-framework-async = { workspace = true }
semio-framework-hash = { workspace = true }
```

### R2 `🚪️io/🗺️geometry-import/🌍️world-scene/🦀️.rs`

old:

```
pub fn instances(objects: &[CadObject], label: impl Fn(&CadObject) -> String,
```

new:

```
pub fn instances(objects: &[CadObject], geometry: Option<&CadGeometry>, label: impl Fn(&CadObject) -> String,
```

### R3 `🚪️io/🗺️geometry-import/🌍️world-scene/🦀️.rs`

old:

```
    let rows: Vec<DslValue> = objects.iter().filter(|object| object.visible).map(|object| DslValue::object([
```

new:

```
    let rows: Vec<DslValue> = objects.iter().filter(|object| object.visible).map(|object| with_component_source(object, geometry, DslValue::object([
```

### R4 `🚪️io/🗺️geometry-import/🌍️world-scene/🦀️.rs`

old:

```
        ("opacity".into(), DslValue::float(if object.locked { locked_opacity } else { 1.0 })),
    ])).collect();
```

new:

```
        ("opacity".into(), DslValue::float(if object.locked { locked_opacity } else { 1.0 })),
        ("pickKind".into(), DslValue::String(pick_kind(object).into())),
    ]))).collect();
```

### R5 `🚪️io/🗺️geometry-import/🌍️world-scene/🦀️.rs`

old:

```
/// 🥽️ The shared mesh roster,
```

new:

```
/// 🎯️ The operand kind a whole object is to a tool.
fn pick_kind(object: &CadObject) -> &'static str {
    if object.typology.starts_with("spatial.shape.curve.") {
        "wire"
    } else if object.typology.starts_with("spatial.shape.surface.") {
        "face"
    } else {
        "solid"
    }
}

/// 🪪️ `row` with the source its persistent component labels belong to: a handle naming the owned topology and a revision
/// of its labelled tessellation. An object without labelled topology keeps tessellation indices.
fn with_component_source(object: &CadObject, geometry: Option<&CadGeometry>, row: DslValue) -> DslValue {
    let Some(handle) = object.solid_handle.as_ref() else { return row };
    let Some(mesh) = geometry.and_then(|geometry| geometry.owned_meshes.get(handle)).and_then(|lease| lease.0.as_deref()) else { return row };
    let mut content: Vec<u8> = mesh.positions.iter().flat_map(|value| value.to_le_bytes()).collect();
    let mut labelled = false;
    for kind in ["vertex", "edge", "face"] {
        for label in mesh.component_references.get(kind).into_iter().flatten() {
            labelled = true;
            content.extend_from_slice(label.as_bytes());
            content.push(0);
        }
    }
    let DslValue::Object(mut fields) = row else { return row };
    if labelled {
        let hex = |bytes: &[u8]| semio_framework_hash::Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect::<String>();
        fields.push(("componentSource".into(), DslValue::object([("handle".to_string(), DslValue::String(hex(handle.as_bytes()))), ("revision".to_string(), DslValue::String(hex(&content)))])));
    }
    DslValue::Object(fields)
}

/// 🥽️ The shared mesh roster,
```

### R6 `👁️viewer/🎭️modes/👁️view/🪟️windows/📐️shape/🦀️.rs`

old:

```
world_scene::instances(&pane.objects, |object| match &object.label {
```

new:

```
world_scene::instances(&pane.objects, pane.geometry(PANE), |object| match &object.label {
```

### R7 `✏️editor/🎭️modes/✏️edit/🦀️.rs`

old:

```
pub fn world_instances_json(objects: &[CadObject], view: &CadPlayView) -> String {
    semio_s_artifact_cad_cad_kit::world_scene::instances(objects, |object|
```

new:

```
pub fn world_instances_json(objects: &[CadObject], geometry: Option<&CadGeometry>, view: &CadPlayView) -> String {
    semio_s_artifact_cad_cad_kit::world_scene::instances(objects, geometry, |object|
```

### R8 `✏️editor/🎭️modes/✏️edit/🦀️.rs`

old:

```
        world_instances_json(objects, envelope),
```

new:

```
        world_instances_json(objects, geometry, envelope),
```

### R9 `✏️editor/🎭️modes/✏️edit/🦀️.rs`

old:

```
        dsl_object_upsert(entries, "showEdges", DslValue::Bool(true));
        if let (Some(model_definition_id)
```

new:

```
        dsl_object_upsert(entries, "showEdges", DslValue::Bool(true));
        if let Some((accept, picked)) = runtime.engagement_session.as_ref().filter(|session| session.pane == pane).and_then(tool_pick) {
            let strings = |values: Vec<String>| DslValue::Array(values.into_iter().map(DslValue::String).collect());
            dsl_object_upsert(entries, "toolPick", DslValue::object([("accept".to_string(), strings(accept)), ("picked".to_string(), strings(picked))]));
        }
        if let (Some(model_definition_id)
```

### R10 `✏️editor/🎭️modes/✏️edit/🦀️.rs`

old:

```
state_prompt, Mark, PreviewAnnotation, Tone};
```

new:

```
state_prompt, tool_pick, Mark, PreviewAnnotation, Tone};
```

### R11 `✏️editor/⚙️engine/🕹️interaction/🦀️.rs`

old:

```
/// 🏷️ One selection target as an interaction event carries it:
```

new:

```
/// 🗃️ The context field of the operands a tool was given by picking, for the state named in it.
const TOOL_PICKS: &str = "toolPicks";

/// 🎯️ The operands picked for the current state.
fn tool_picks(session: &CadEngagementScratch) -> Vec<String> {
    let Some(held) = session.context.0.get(TOOL_PICKS).filter(|held| held.get("state").and_then(|state| state.as_str()) == Some(session.state.as_str())) else { return Vec::new() };
    held.get("ids").and_then(|ids| ids.as_array()).into_iter().flatten().filter_map(|id| id.as_str().map(str::to_string)).collect()
}

/// 🖐️ Whether the session has been given operands by picking; the document selection then no longer feeds it.
pub fn picks_operands(session: &CadEngagementScratch) -> bool {
    session.context.0.contains_key(TOOL_PICKS)
}

/// 🎯️ What the current state asks the viewport for: the accepted kinds and the operands already picked.
pub fn tool_pick(session: &CadEngagementScratch) -> Option<(Vec<String>, Vec<String>)> {
    if !accepts_selection(session) {
        return None;
    }
    let selection = compiled_by_id(&session.interaction_id)?.state(&session.state)?.selection.as_ref()?;
    Some((selection.accept.clone(), tool_picks(session)))
}

/// 🖱️ Picks or unpicks one operand and feeds all operands of the state to it as one `selection.changed` event. A state that
/// takes one operand replaces it. `point` is where the viewport was clicked.
pub fn pick_for_tool(session: &mut CadEngagementScratch, scene: &CommitScene, id: &str, point: Option<[f64; 3]>) {
    let Some(multiple) = compiled_by_id(&session.interaction_id).and_then(|compiled| compiled.state(&session.state)).and_then(|state| state.selection.as_ref()).map(|selection| selection.multiple) else { return };
    if !accepts_selection(session) {
        return;
    }
    let mut picks = tool_picks(session);
    match picks.iter().position(|held| held == id) {
        Some(at) => {
            picks.remove(at);
        }
        None => {
            if !multiple {
                picks.clear();
            }
            picks.push(id.to_string());
        }
    }
    session.context.0.insert(
        TOOL_PICKS.into(),
        DslValue::object([("state".to_string(), DslValue::String(session.state.clone())), ("ids".to_string(), DslValue::Array(picks.iter().map(|held| DslValue::String(held.clone())).collect()))]),
    );
    let index = session.scene.0.clone();
    let targets = picks
        .iter()
        .map(|held| {
            let record = selection_record(scene, index.as_deref(), held);
            match (record, point.filter(|_| held == id)) {
                (DslValue::Object(mut fields), Some(point)) if !fields.iter().any(|(name, _)| name == "point") => {
                    fields.push(("point".into(), vec3_json(point)));
                    DslValue::Object(fields)
                }
                (record, _) => record,
            }
        })
        .collect();
    apply_event(session, "selection.changed", Some(&DslValue::object([("targets".to_string(), DslValue::Array(targets))])));
}

/// 🧩️ The record of one picked vertex, edge or face, `<object>.<element>.<index>` with `~<handle>~<label>~<revision>` when the
/// component carries a persistent label, which then decides the index.
fn component_record(scene: &CommitScene, id: &str) -> Option<DslValue> {
    let mut parts = id.split('~');
    let (stem, index) = parts.next()?.rsplit_once('.')?;
    let (object_id, element) = stem.rsplit_once('.')?;
    if !["vertex", "edge", "face"].contains(&element) {
        return None;
    }
    let object = scene.object(object_id)?;
    let mesh = semio_s_artifact_cad_cad_inferences::object_mesh_data(object, scene.geometry.as_ref());
    let index = match parts.nth(1) {
        Some(label) => u32::try_from(mesh.component_references.get(element)?.iter().position(|held| held.as_str() == label)?).ok()?,
        None => index.parse::<u32>().ok()?,
    };
    let scale = semio_s_artifact_cad_cad_inferences::object_scale_json(object);
    let orientation = object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let world = |values: &[f32], at: usize| scene::add(object.origin, scene::rotate(orientation, std::array::from_fn(|axis| f64::from(values[at * 3 + axis]) * scale[axis])));
    let points: Vec<[f64; 3]> = match element {
        "vertex" => mesh.vertex_ids.iter().enumerate().filter(|(_, held)| **held == index).map(|(at, _)| world(&mesh.positions, at)).collect(),
        "edge" => mesh.edge_ids.iter().enumerate().filter(|(_, held)| **held == index).flat_map(|(at, _)| [world(&mesh.edge_positions, at * 2), world(&mesh.edge_positions, at * 2 + 1)]).collect(),
        _ => mesh.indices.chunks_exact(3).zip(mesh.face_ids.iter()).filter(|(_, held)| **held == index).flat_map(|(triangle, _)| triangle.iter().map(|corner| world(&mesh.positions, *corner as usize)).collect::<Vec<_>>()).collect(),
    };
    let first = *points.first()?;
    let (low, high) = points.iter().fold((first, first), |(low, high), point| (std::array::from_fn(|axis| low[axis].min(point[axis])), std::array::from_fn(|axis| high[axis].max(point[axis]))));
    let mut fields = vec![("id".to_string(), DslValue::String(id.to_string())), ("kind".to_string(), DslValue::String(element.to_string())), ("min".to_string(), vec3_json(low)), ("max".to_string(), vec3_json(high))];
    match element {
        "vertex" => fields.push(("point".to_string(), vec3_json(first))),
        "edge" => {
            let last = *points.last()?;
            fields.push(("start".to_string(), vec3_json(first)));
            fields.push(("end".to_string(), vec3_json(last)));
            fields.extend(scene::unit(scene::sub(last, first)).map(|direction| ("direction".to_string(), vec3_json(direction))));
        }
        _ => fields.extend(points.chunks_exact(3).find_map(|triangle| scene::unit(scene::cross(scene::sub(triangle[1], triangle[0]), scene::sub(triangle[2], triangle[0])))).map(|normal| ("normal".to_string(), vec3_json(normal)))),
    }
    Some(DslValue::object(fields))
}

/// 🏷️ One selection target as an interaction event carries it:
```

### R12 `✏️editor/⚙️engine/🕹️interaction/🦀️.rs`

old:

```
fn selection_record(scene: &CommitScene, index: Option<&SceneIndex>, id: &str) -> DslValue {
    let mut kind
```

new:

```
fn selection_record(scene: &CommitScene, index: Option<&SceneIndex>, id: &str) -> DslValue {
    if let Some(record) = scene.object(id).is_none().then(|| component_record(scene, id)).flatten() {
        return record;
    }
    let mut kind
```

### R13 `✏️editor/🎮️commands/🤝️engagement/🦀️.rs`

old:

```
use semio_s_artifact_cad_cad_interaction::{accepts_selection, apply_event, click, inject_selection, CadEngagementScratch};
```

new:

```
use semio_s_artifact_cad_cad_interaction::{accepts_selection, apply_event, click, inject_selection, pick_for_tool, picks_operands, CadEngagementScratch};
```

### R14 `✏️editor/🎮️commands/🤝️engagement/🦀️.rs`

old:

```
    if !ids.is_empty() && accepts_selection(session) {
```

new:

```
    if !ids.is_empty() && accepts_selection(session) && !picks_operands(session) {
```

### R15 `✏️editor/🎮️commands/🤝️engagement/🦀️.rs`

old:

```
//#region 🔖️WorldPointerMove
```

new:

```
//#region 🔖️WorldToolPick
pub mod world_tool_pick {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "world-tool-pick")]
    pub struct WorldToolPick {
        pub pane: Option<String>,
        pub id: Option<String>,
        pub x: Option<f64>,
        pub y: Option<f64>,
        pub z: Option<f64>,
    }

    pub fn handle(payload: &WorldToolPick, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let pane_id = cad_pane_for_command(ctx, payload.pane.as_deref())?;
        let mut runtime = runtime_of(cfg, &ctx.window_transient);
        let point = payload.x.zip(payload.y).zip(payload.z).map(|((x, y), z)| [x, y, z]);
        let (Some(id), Some(session)) = (payload.id.as_deref(), runtime.engagement_session.as_mut()) else { return Ok(Emit::default()) };
        cad_attach_scene(session, doc.snapshot, &doc.children);
        pick_for_tool(session, &cad_commit_scene(doc.snapshot, &doc.children, pane_id), id, point);
        let snapshot = session.clone();
        runtime.engagement_step = snapshot.state.clone();
        let entries = try_commit_session_entries(&cad_pane_models(doc.snapshot, &doc.children), &|| cad_commit_scene(doc.snapshot, &doc.children, pane_id), &mut runtime, pane_id, &snapshot);
        engagement_emit(doc, &runtime, entries, ctx)
    }
}
//#endregion 🔖️WorldToolPick

//#region 🔖️WorldPointerMove
```

### R16 `✏️editor/⌨️command-from-action/🦀️.rs`

old:

```
        "worldPointerMove" => CadCommand::WorldPointerMove(
```

new:

```
        "worldToolPick" => CadCommand::WorldToolPick(world_tool_pick::WorldToolPick { pane: str_field("pane"), id: str_field("id"), x: position_axis(0), y: position_axis(1), z: position_axis(2) }),
        "worldPointerMove" => CadCommand::WorldPointerMove(
```

### R17 `✏️editor/🦀️.rs`

old:

```
engagement::world_pointer_move};
```

new:

```
engagement::world_pointer_move, engagement::world_tool_pick};
```

### R18 `✏️editor/🦀️.rs`

old:

```
        "worldPointerDown" as "world-pointer-down" => world_pointer_down::WorldPointerDown,
```

new:

```
        "worldPointerDown" as "world-pointer-down" => world_pointer_down::WorldPointerDown,
        "worldToolPick" as "world-tool-pick" => world_tool_pick::WorldToolPick,
```

### R19 `✏️editor/🧭️app-manifest/🦀️.rs`

old:

```
            .action_with(ActionDefinition::bounded_catalog("worldPointerMove",
```

new:

```
            .action_with(ActionDefinition::new("worldToolPick", LocalizedLabel::native("Pick Tool Operand", "Werkzeugobjekt wählen"), ActionKind::Mutation, "mouse-pointer").in_palette(false))
            .action_with(ActionDefinition::bounded_catalog("worldPointerMove",
```

### R20 `✏️editor/🧭️app-manifest/🦀️.rs`

old:

```
            .action_audience("worldPointerDown", semio_plugin::CapabilityAudience::Input)
```

new:

```
            .action_audience("worldPointerDown", semio_plugin::CapabilityAudience::Input)
            .action_audience("worldToolPick", semio_plugin::CapabilityAudience::Input)
```

### R21 `✏️editor/🧭️app-manifest/🦀️.rs`

old:

```
            .action_interactive_job("worldPointerDown", InteractiveJobClassification::Migrated)
```

new:

```
            .action_interactive_job("worldPointerDown", InteractiveJobClassification::Migrated)
            .action_interactive_job("worldToolPick", InteractiveJobClassification::Migrated)
```

### R22 `✏️editor/🪟️editor-and-interaction-scope/🦀️.rs`

old:

```
            "worldPointerDown",
```

new:

```
            "worldPointerDown",
            "worldToolPick",
```

### R23 `✏️editor/🧵️retained-command-tools/🦀️.rs`

old:

```
"engagementPossibleSelect", "worldPointerDown", "applyTransformation"];

const CAD_RETAINED_CONFIG_TOOL_IDS
```

new:

```
"engagementPossibleSelect", "worldPointerDown", "worldToolPick", "applyTransformation"];

const CAD_RETAINED_CONFIG_TOOL_IDS
```

### R24 `✏️editor/🧵️retained-command-tools/🦀️.rs`

old:

```
"engagementPossibleSelect", "worldPointerDown", "applyTransformation"];

/// 🫧️
```

new:

```
"engagementPossibleSelect", "worldPointerDown", "worldToolPick", "applyTransformation"];

/// 🫧️
```

### R25 `✏️editor/🧵️retained-command-tools/🦀️.rs`

old:

```
    "worldPointerDown",
    "setCamera",
```

new:

```
    "worldPointerDown",
    "worldToolPick",
    "setCamera",
```

### R26 `✏️editor/🧵️retained-command-tools/🦀️.rs`

old:

```
    ArtifactToolPublicationContract { tool_id: "worldPointerDown", lanes: &[ArtifactToolPublicationLane::Child, ArtifactToolPublicationLane::WindowTransient] },
```

new:

```
    ArtifactToolPublicationContract { tool_id: "worldPointerDown", lanes: &[ArtifactToolPublicationLane::Child, ArtifactToolPublicationLane::WindowTransient] },
    ArtifactToolPublicationContract { tool_id: "worldToolPick", lanes: &[ArtifactToolPublicationLane::Child, ArtifactToolPublicationLane::WindowTransient] },
```

### R27 `🧪️tests/🧫️fixtures/🗄️retained-jobs/🔣️.json`

old:

```
    "worldPointerDown",
    "setCamera",
```

new:

```
    "worldPointerDown",
    "worldToolPick",
    "setCamera",
```

### R28 `🧪️tests/🧫️fixtures/🗄️retained-jobs/🔣️.json`

old:

```
    "worldPointerDown",
    "applyTransformation"
```

new:

```
    "worldPointerDown",
    "worldToolPick",
    "applyTransformation"
```

### R29 `🧪️tests/🧫️fixtures/🗄️retained-jobs/🔣️.json`

old:

```
    {
      "id": "worldPointerDown",
```

new:

```
    {
      "id": "worldToolPick",
      "intendedLanes": [
        "artifact",
        "windowTransient"
      ],
      "disposition": "migrated",
      "blocker": "none"
    },
    {
      "id": "worldPointerDown",
```

## Rust part applied; faces and edges as operands (2026-12-22, uncompiled)

R1-R29 are applied. Extra: CAD `Cargo.toml` got the workspace dependency `semio-framework-hash`; the cad-play lock entries (CAD, lowpoly, hub) list it; `worldToolPick` is the last `app_commands!` row.

Operands below the object (`interaction/🎯️operands/🦀️.rs`, `CommitScene::component`):

| Tool | Picked face | Picked edge |
|---|---|---|
| union, intersection, difference | owning solid | owning solid |
| split/trim target, explode | owning object | owning object |
| split/trim cutter | plane of the flat face | vertical plane through its ends |
| join and other curve operands | not a curve | line along the edge (solid), whole curve (curve object); the solid is not consumed |
| offset surface | exact kernel face (unscaled owned brep), else the flat one-loop outline | plane object only |
| face area | exact kernel face, else triangle sum of a flat face | refused |

Limits: a curved edge of a solid used as a curve becomes its tessellated polyline. A curved face without an owned brep (or scaled) is refused. A flat face with a circular rim and no owned brep is measured and offset from its tessellation.

(b) A viewport pick reaches the tool in the `worldToolPick` command itself. A selection made outside the viewport (outline) while a tool runs is ignored after the first viewport pick and otherwise injected at the next Enter or click. (c) Several picks without Shift: the guest toggles `toolPicks`.

Tests to run: CAD interaction crate (`🧪️tests/🎯️tool-picks`, fixtures `🎯️tool-picks` and `🎯️component-operands`). The `adopt_face_sync` path has no test.

## Typing a value by label, and the marked value (2026-12-22)

Design (`interaction/⌨️typed`, twin `engine/🗿️artifact/🏃️interaction-runtime/🔢️typed-values`):
- Values of a state: offered scalar rows, then the state's own `set.*` handlers no withheld row names, then the distance entry. One is marked (context `markedValue`, carried into a repeated tool); a bare number sets it.
- `name number`: the key of a current `set.*` transition first (`n 30` is the angle), else exact name, else unique prefix, over the English and German names without case, accents, spaces or punctuation. Several matches show "Ambiguous: …" / "Mehrdeutig: …" and keep the line.
- Names changed so that no two values of a state share one: breadth is "Raumtiefe", spacing "Achsabstand" in German.
- The value rows are the engagement `options` (buttons with pressed state, name, value, unit, range) with ids `cad-value-set.*`; they are no longer status rows. A click marks and focuses the action line.
- Arrow up and down move the mark while the line is empty or holds a number (two possible engagements with chords `arrowup`/`arrowdown`; `⌨️engagement-keys` TS and Rust, React `WindowSearch`, wgpu keyboard). Escape in the line clears typed text before it aborts.
- A `set.*` key marks its value and no longer writes `set.name ` into the line.

Fixture `🧫️fixtures/🔢️typed-values` (94 states, 204 values, 39 keys) is written by `value-names-fixture.py` (this folder), which names the values independently and fails on an ambiguous or unreachable name.

Run: engagement-keys 63 passed, typed-values twin 3 passed (`cad-vitest-run.sh`, `SEMIO_CAD_ONLY_FILE`). Window component tests did not run here (no DOM setup in the CAD config, React config needs the repo vitest policy). Rust: not compiled by me.

Open: the TS runtime `send` does not call the typed-line reader itself; wgpu has no focus-the-line-on-click.
