//! 🀄️ board and a 3d world, so its placement and suggestion solvers ARE the puzzle 3d fill and brush run jobs: a 5d
//! 🧠️ Puzzle 5d play app — the bridge onto the puzzle 3d planners. The 5d document is the unification of a 2d
//! document is handed to them as the equivalent 3d document (parts as objects, grips as vortices, fasteners as
//! attractions, and the kind catalogs they place from), and every tick they report is translated back —
//! `create_object`/`connect_vortices` become `create-part`/`connect-grips` with a board position synthesized next
//! to the host grip, and every `instance3d` trace record gains a `placement2d` twin for the board window.
//! Contract: `📋️tool-run-contract.md` §2.7, §3.2, §3.7.
use crate::editor::puzzle5d::view::engine_grip_kind;

use crate::editor::puzzle5d::config::Puzzle5dConfig;
use crate::editor::puzzle5d::precompute::geometry::Puzzle5dPointGrid;
use crate::editor::puzzle5d::entities::{collect_mesh_urls, grips_from_templates, puzzle5d_grip_full_id, part_catalog_row, part_catalog_rows, puzzle5d_value_as_f64_4, resolve_part_mesh_url, world_grip_position, Puzzle5dDocument, Puzzle5dFastener, Puzzle5dGrip, Puzzle5dGrip2d, Puzzle5dGrip3d, Puzzle5dPart, Puzzle5dPart2d, Puzzle5dPart3d, PUZZLE5D_BOARD_PLACEMENT_GAP, PUZZLE5D_DEFAULT_PART_RADIUS, PUZZLE5D_FALLBACK_MESH_KIND};
use crate::standards::v1::subsets::any::schema::play_snapshot::Puzzle5dPlaySnapshot;
use crate::standards::v1::subsets::any::schema::mutations::{connect_grips,create_part,Puzzle5dMutation};

use crate::puzzle_job::JobTurn;
use semio_framework_job::InteractiveJob;
use semio_framework_job::InteractiveJobCloseStep;
use semio_framework_job::JobOutcomeBorrow;
use semio_framework_job_payload::RetainedJobPayload;
use semio_framework_job::StepBudget;
use semio_framework_job::StepContext;
use semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES;
use semio_plugin::Fault;
use semio_plugin::ToolRunJob;
use semio_framework_tool_run::ToolRunIdentity;
use semio_framework_tool_run::ToolRunTick;
use semio_framework_tool_run::ToolRunTraceOp;
use semio_framework_tool_run::ToolRunTracePage;
use semio_framework_tool_run::ToolRunTraceSubject;
use semio_framework_tool_run::ToolRunVerdict;
use semio_framework_tool_run::TOOL_RUN_TRACE_PAGE_OPS_MAX;
use semio_s_artifact_puzzle_3d_editor_config::Puzzle3dConfig;
use semio_s_artifact_puzzle_3d_editor_modes::windows::main as world3d;
use semio_s_artifact_puzzle_3d_editor::puzzle3d_scene_snapshot_from_document;
use {semio_s_artifact_puzzle_3d_mutations_vortex::connect_vortices::mutation::ConnectVortices, semio_s_artifact_puzzle_3d_mutations::Puzzle3dMutation};

use semio_s_artifact_puzzle_3d_model::BrushPreviewState;
use {semio_s_artifact_puzzle_3d_model::Puzzle3dAttraction, semio_s_artifact_puzzle_3d_model::Puzzle3dCatalogObjectKind, semio_s_artifact_puzzle_3d_model::Puzzle3dCatalogVortexKind, semio_s_artifact_puzzle_3d_model::Puzzle3dCatalogVortexTemplate, semio_s_artifact_puzzle_3d_model::Puzzle3dKindCatalogs, semio_s_artifact_puzzle_3d_model::Puzzle3dMeta, semio_s_artifact_puzzle_3d_model::Puzzle3dObject, semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dPlaySnapshot, semio_s_artifact_puzzle_3d_model::Puzzle3dRepresentation, semio_s_artifact_puzzle_3d_model::Puzzle3dScale, semio_s_artifact_puzzle_3d_model::snapshot::Puzzle3dSnapshot, semio_s_artifact_puzzle_3d_model::Puzzle3dVortex, semio_s_artifact_puzzle_3d_model::PUZZLE_3D_SCHEMA};
use std::collections::HashMap;
use std::collections::VecDeque;

//#region 🔖️Constants
/// 🪞️ The bit that turns a planner trace key into the key of its board twin. Planner keys never carry it: fill
/// candidates count up from zero, revalidation keys set bit 63 and brush candidates are candidate indices.
pub const PUZZLE5D_PLANNER_TRACE_TWIN_BIT: u64 = semio_plugin::ToolRunTraceKeys::DERIVED_KEY_BIT;
/// ⭕️ The fallback footprint index for planner candidates without an authored board shape.
pub const PUZZLE5D_PLANNER_TRACE_SHAPE_CIRCLE: u32 = 0;
/// 🧲️ Cell edge and reach (world units) of the grip grid a trace twin finds its host grip in.
pub const PUZZLE5D_PLANNER_HOST_GRIP_CELL: f64 = 2.0;
pub const PUZZLE5D_PLANNER_HOST_GRIP_REACH: f64 = 16.0;
/// 🧬️ Provisional ops one placement appends: `create-part` then `connect-grips`.
pub const PUZZLE5D_PLACEMENT_OPS: usize = 2;
/// 🧵️ Kind meshes (box, vortex marker) the world mesh lane publishes ahead of every mesh url.
pub const PUZZLE5D_WORLD_MESH_KINDS: usize = 2;
//#endregion 🔖️Constants

//#region 🔖️Document
/// 🆔️ The provisional entity of a placed part: the first eight little-endian bytes of its id digest, exactly
/// the entity the planner reports, so the world window can stamp provisional instances.
pub fn puzzle5d_placement_entity(part_id: &str) -> u64 {
    u64::from_le_bytes(semio_framework_hash::hash(part_id.as_bytes()).as_bytes()[..8].try_into().expect("eight digest bytes"))
}

/// 🧵️ The world mesh lane a planner run's `instance3d` subjects index: the planner's own lane over the 3d document
/// of `document`, or the kind meshes and sorted urls when that document cannot be built (no run can start then).
pub fn puzzle5d_mesh_lane(snapshot: &Puzzle5dPlaySnapshot, document: &Puzzle5dDocument) -> Vec<String> {
    match puzzle5d_authored_kind_catalogs(snapshot).and_then(|catalogs| puzzle3d_snapshot(document, catalogs)) {
        Ok(snapshot) => semio_s_artifact_puzzle_3d_editor_session::mesh_lane(&puzzle3d_scene_snapshot_from_document(snapshot.typed())),
        Err(_) => {
            let mut urls = collect_mesh_urls(document);
            urls.sort();
            [PUZZLE5D_FALLBACK_MESH_KIND.to_string(), semio_s_artifact_puzzle_3d_editor_snapshot::VORTEX_MARKER_MESH_KIND.to_string()].into_iter().chain(urls).collect()
        }
    }
}

/// 🎚️ The planner configuration a 5d configuration asks for.
pub fn puzzle3d_config(config: &Puzzle5dConfig) -> Puzzle3dConfig {
    Puzzle3dConfig { fill_count: config.fill_count, contact_tolerance: config.contact_tolerance, object_kind_weights: config.object_kind_weights.iter().map(|(key, value)| (key.clone(), *value)).collect(), vortex_kind_weights: config.vortex_kind_weights.iter().map(|(key, value)| (key.clone(), *value)).collect(), ..Puzzle3dConfig::default() }
}

/// 🌉️ The puzzle 3d document the planner sees for a 5d document: parts as objects with their grips as vortices,
/// fasteners as attractions, and the kind catalogs the planner places from.
pub fn puzzle3d_snapshot(document: &Puzzle5dDocument, catalogs: Option<crate::standards::v1::subsets::any::schema::document_records::Puzzle5dKindCatalogs>) -> Result<Puzzle3dPlaySnapshot, Fault> {
    let kind_compatibility = document.kind_compatibility.as_ref().map(|entries| semio_framework_value::FromValue::from_value(semio_framework_value::ToValue::to_value(entries))).transpose().map_err(|error: semio_framework_value::ValueError| Fault::from(format!("puzzle5d-planner-kind-compatibility: {error}")))?.unwrap_or_default();
    let typed = Puzzle3dSnapshot {
        schema: PUZZLE_3D_SCHEMA.into(),
        domain: document.domain.clone(),
        meta: Puzzle3dMeta { kind_catalogs: Some(puzzle3d_kind_catalogs(document, catalogs)?), kind_compatibility },
        objects: document.parts.iter().map(|part| puzzle3d_object(part, document.kind_catalogs.as_ref())).collect(),
        attractions: document.fasteners.iter().map(puzzle3d_attraction).collect(),
        target_volumes: document.target_volumes.iter().map(puzzle3d_target_volume).collect(),
        references: Vec::new(),
    };
    semio_framework_value::FromValue::from_value(semio_framework_value::ToValue::to_value(&typed)).map_err(|error: semio_framework_value::ValueError| Fault::from(format!("puzzle5d-planner-snapshot: {error}")))
}

/// 🗂️ The authored kind catalogs of a 5d play snapshot (`kindCatalogs` child plus its `kindCatalogsExtra` rows),
/// or `None` when it authors none.
pub fn puzzle5d_authored_kind_catalogs(snapshot: &Puzzle5dPlaySnapshot) -> Result<Option<crate::standards::v1::subsets::any::schema::document_records::Puzzle5dKindCatalogs>, Fault> {
    let typed = snapshot.typed();
    Ok(crate::standards::v1::subsets::any::schema::kind_catalogs::kind_catalogs_of(&typed.kind_catalogs, &typed.kind_catalogs_extra).filter(|catalogs| !catalogs.parts.is_empty()))
}

/// 🧰️ The planner's kind catalogs for a 5d document: its authored catalogs under the engine's naming, or — for a
/// document that authors none — the kinds it already contains, each part kind with the grips of its first part
/// as vortex templates and every grip kind as a vortex kind, so such a document fills with its own kinds.
pub fn puzzle3d_kind_catalogs(document: &Puzzle5dDocument, authored: Option<crate::standards::v1::subsets::any::schema::document_records::Puzzle5dKindCatalogs>) -> Result<Puzzle3dKindCatalogs, Fault> {
    if let Some(authored) = authored {
        let renamed = puzzle3d_catalog_names(semio_framework_value::ToValue::to_value(&authored), 0);
        let mut catalogs: Puzzle3dKindCatalogs = semio_framework_value::FromValue::from_value(renamed)
            .map_err(|error: semio_framework_value::ValueError| Fault::from(format!("puzzle5d-planner-kind-catalogs: {error}")))?;
        for kind in &mut catalogs.objects {
            kind.representations.retain(|row| !row.url.trim().is_empty());
        }
        return Ok(catalogs);
    }
    let mut catalogs = Puzzle3dKindCatalogs::default();
    let mut kinds = std::collections::HashSet::new();
    let mut grip_kinds = std::collections::BTreeSet::new();
    for part in &document.parts {
        grip_kinds.extend(part.grips.iter().map(engine_grip_kind).filter(|kind| !kind.is_empty()));
        let kind = part.part_kind.as_deref().unwrap_or_default();
        if !kinds.insert(kind.to_string()) {
            continue;
        }
        catalogs.objects.push(Puzzle3dCatalogObjectKind {
            id: kind.to_string(),
            name: kind.to_string(),
            label: kind.to_string(),
            description: String::new(),
            icon: String::new(),
            image: String::new(),
            unit: String::new(),
            variant: None,
            is_abstract: false,
            base_kinds: Vec::new(),
            representations: resolve_part_mesh_url(part, document.kind_catalogs.as_ref()).map(|url| Puzzle3dRepresentation { id: format!("{kind}:rep0"), name: "default".into(), url, mime: String::new(), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() }).into_iter().collect(),
            vortices: part
                .grips
                .iter()
                .map(|grip| Puzzle3dCatalogVortexTemplate { id: grip.id.clone(), name: grip.id.clone(), label: grip.id.clone(), description: String::new(), icon: String::new(), vortex_kind: Some(engine_grip_kind(grip)).filter(|kind| !kind.is_empty()), point: grip.grip_3d.position, direction: grip.grip_3d.direction.unwrap_or([0.0, 0.0, -1.0]), t: None, mandatory: None, radius: grip.grip_3d.radius.filter(|radius| *radius > 0.0) })
                .collect(),
            attributes: Vec::new(),
            authors: Vec::new(),
        });
    }
    catalogs.vortices = grip_kinds.into_iter().map(|kind| Puzzle3dCatalogVortexKind { id: kind.clone(), name: None, code: Some(kind.clone()), label: Some(kind), order: None, compatible_with: Vec::new(), description: String::new(), icon: String::new(), color: String::new(), default_cable_kind: String::new() }).collect();
    Ok(catalogs)
}

/// 🔤️ Renames a 5d catalog value into the engine's naming: `parts`/`grips`/`ropes`/`fasteners` at the top,
/// `grips` inside a part kind, and the grip, rope and fastener kind references inside their rows.
fn puzzle3d_catalog_names(value: semio_framework_value::DslValue, depth: usize) -> semio_framework_value::DslValue {
    match value {
        semio_framework_value::DslValue::Object(fields) => semio_framework_value::DslValue::Object(
            fields
                .into_iter()
                .filter_map(|(key, value)| {
                    let key = match (depth, key.as_str()) {
                        (2, "presentation2d" | "presentation3d") | (4, "angle2d" | "radius2d") => return None,
                        (0, "parts") => "objects".to_string(),
                        (0, "grips") | (2, "grips") => "vortices".to_string(),
                        (0, "ropes") => "cables".to_string(),
                        (0, "fasteners") => "attractions".to_string(),
                        (_, "gripKind") => "vortexKind".to_string(),
                        (_, "defaultRopeKind") => "defaultCableKind".to_string(),
                        (_, "defaultFastenerKind") => "defaultAttractionKind".to_string(),
                        _ => key,
                    };
                    Some((key, puzzle3d_catalog_names(value, depth + 1)))
                })
                .collect(),
        ),
        semio_framework_value::DslValue::Array(items) => semio_framework_value::DslValue::Array(items.into_iter().map(|item| puzzle3d_catalog_names(item, depth)).collect()),
        other => other,
    }
}

fn projected_representation_id(part: &Puzzle5dPart, kind_catalogs: Option<&semio_framework_pack_json::Value>) -> Option<String> {
    if part.part_3d.mesh_url.as_deref().is_some_and(|url| !url.trim().is_empty()) { return None; }
    let id = part.part_3d.representation_id.as_deref()?;
    let kind = part.part_kind.as_deref()?;
    let mut kinds = part_catalog_rows(kind_catalogs).iter().filter(|row| row.get("id").and_then(|value| value.as_str()) == Some(kind));
    let entry = kinds.next()?;
    if kinds.next().is_some() { return None; }
    let rows = entry.get("representations")?.as_array()?;
    let mut matches = rows.iter().filter(|row| row.get("id").and_then(|value| value.as_str()) == Some(id));
    let row = matches.next()?;
    if matches.next().is_some() || !row.get("url").and_then(|value| value.as_str()).is_some_and(|url| !url.trim().is_empty()) { return None; }
    Some(id.to_owned())
}

pub fn puzzle3d_object(part: &Puzzle5dPart, kind_catalogs: Option<&semio_framework_pack_json::Value>) -> Puzzle3dObject {
    Puzzle3dObject {
        id: part.id.clone(),
        label: None,
        object_kind: part.part_kind.clone(),
        anchor: Default::default(),
        origin: part.part_3d.origin,
        orientation: part.part_3d.orientation,
        scale: part.part_3d.scale.as_ref().and_then(puzzle3d_scale),
        mesh_url: resolve_part_mesh_url(part, kind_catalogs),
        representation_id: projected_representation_id(part, kind_catalogs),
        vortices: part
            .grips
            .iter()
            .map(|grip| Puzzle3dVortex { id: grip.id.clone(), vortex_kind: Some(engine_grip_kind(grip)), label: None, position: grip.grip_3d.position, direction: grip.grip_3d.direction, radius: grip.grip_3d.radius.filter(|radius| *radius > 0.0), hidden: false, locked: false })
            .collect(),
        hidden: false,
        locked: false,
    }
}

fn puzzle3d_scale(scale: &semio_framework_pack_json::Value) -> Option<Puzzle3dScale> {
    match scale {
        semio_framework_pack_json::Value::Number(factor) => Some(Puzzle3dScale::Uniform(factor.as_f64())),
        semio_framework_pack_json::Value::Array(axes) if axes.len() >= 3 => Some(Puzzle3dScale::Vec3([axes[0].as_f64()?, axes[1].as_f64()?, axes[2].as_f64()?])),
        _ => None,
    }
}

/// 🧊️ One 5d target volume as the planner's own: the box is already stated in the 3d pose space both
/// artifacts share, so the bridge renames the type and nothing else. A HIDDEN volume still constrains
/// — `hidden` is a paint flag, and dropping it here would silently widen the fill region.
pub fn puzzle3d_target_volume(volume: &crate::editor::puzzle5d::entities::Puzzle5dTargetVolume) -> semio_s_artifact_puzzle_3d_model::Puzzle3dTargetVolume {
    semio_s_artifact_puzzle_3d_model::Puzzle3dTargetVolume {
        id: volume.id.clone(),
        origin: volume.origin,
        orientation: volume.orientation,
        scale: volume.scale.as_ref().and_then(puzzle3d_scale),
        hidden: volume.hidden,
        locked: volume.locked,
    }
}

fn puzzle3d_attraction(fastener: &Puzzle5dFastener) -> Puzzle3dAttraction {
    Puzzle3dAttraction { id: fastener.id.clone(), attracting: fastener.source.clone(), attracted: fastener.target.clone(), gap: fastener.gap, shift: fastener.shift, rise: fastener.rise, rotation: fastener.rotation, turn: fastener.turn, tilt: fastener.tilt, x: fastener.x, y: fastener.y }
}

pub fn editor_part(part: &crate::standards::v1::subsets::any::schema::document_records::Puzzle5dPart) -> Result<Puzzle5dPart, Fault> {
    <Puzzle5dPart as semio_framework_value::FromValue>::from_value(semio_framework_value::ToValue::to_value(part)).map_err(|error| Fault::from(format!("puzzle5d-planner-part: {error}")))
}

fn schema_part(part: &Puzzle5dPart) -> Result<crate::standards::v1::subsets::any::schema::document_records::Puzzle5dPart, Fault> {
    semio_framework_value::FromValue::from_value(semio_framework_value::ToValue::to_value(part)).map_err(|error: semio_framework_value::ValueError| Fault::from(format!("puzzle5d-planner-part: {error}")))
}
//#endregion 🔖️Document

//#region 🔖️Board
/// 🧩️ One part as the board synthesis sees it: flat center and radius, its kind and grips.
#[derive(Clone, Debug, semio_framework_value::RetireOwned)]
struct Puzzle5dPlannerBoardPart {
    part_kind: String,
    center: [f64; 2],
    radius: f64,
    rectangle: Option<[f64; 2]>,
    grips: Vec<(String, f64, [f64; 3])>,
    templates: Vec<(String, Puzzle5dGrip2d)>,
}

/// 🗺️ A run's board: the committed parts plus every provisional placement in op order, with a grip grid for host
/// lookups. Retracting truncates the provisional tail.
#[derive(Clone, Debug, semio_framework_value::RetireOwned)]
pub struct Puzzle5dPlannerBoard {
    catalogs: Puzzle5dDocument,
    parts: Vec<Puzzle5dPlannerBoardPart>,
    committed: usize,
    grips: HashMap<String, (usize, f64)>,
    grid: Puzzle5dPointGrid<(u32, u32)>,
    kinds: HashMap<String, usize>,
    preview_footprints: Vec<(u32, f64, Option<[f64; 2]>)>,
}

fn board_rectangle(pose: &Puzzle5dPart2d) -> Option<[f64; 2]> {
    let half = |extent: Option<f64>| extent.filter(|value| value.is_finite() && *value > 0.0).unwrap_or(48.0) * 0.5;
    (pose.shape.as_deref() == Some("rectangle")).then(|| [half(pose.width), half(pose.height)])
}

fn planner_footprint_index(catalogs: Option<&semio_framework_pack_json::Value>, part_kind: Option<&str>) -> u32 {
    let Some(part_kind) = part_kind else { return PUZZLE5D_PLANNER_TRACE_SHAPE_CIRCLE; };
    part_catalog_rows(catalogs).iter()
        .position(|row| row.get("id").and_then(semio_framework_pack_json::Value::as_str) == Some(part_kind)
            && row.get("presentation2d").is_some_and(|pose| pose.as_object().is_some()))
        .and_then(|index| u32::try_from(index).ok()?.checked_add(1))
        .unwrap_or(PUZZLE5D_PLANNER_TRACE_SHAPE_CIRCLE)
}

/// 🧱️ A mesh slot identifies a footprint only when it belongs to a single catalog row.
fn planner_mesh_footprints(
    catalogs: Option<&semio_framework_pack_json::Value>,
    lane: &[String],
) -> Vec<(u32, f64, Option<[f64; 2]>)> {
    use semio_framework_pack_json::Value;

    let fallback = (PUZZLE5D_PLANNER_TRACE_SHAPE_CIRCLE, PUZZLE5D_DEFAULT_PART_RADIUS, None);
    let mut owners = HashMap::new();
    for (index, row) in part_catalog_rows(catalogs).iter().enumerate() {
        let representations = row.get("representations").and_then(Value::as_array).into_iter().flatten();
        let urls = representations.filter_map(|representation| representation.get("url").and_then(Value::as_str))
            .chain(row.get("meshUrl").and_then(Value::as_str));
        for url in urls {
            let owner = owners.entry(url).or_insert(Some(index));
            if *owner != Some(index) {
                *owner = None;
            }
        }
    }
    lane.iter().enumerate().map(|(slot, url)| {
        let Some(index) = owners.get(url.as_str()).copied().flatten().filter(|_| slot >= PUZZLE5D_WORLD_MESH_KINDS) else { return fallback; };
        let row = &part_catalog_rows(catalogs)[index];
        let Some(planar) = row.get("presentation2d").filter(|pose| pose.as_object().is_some()) else { return fallback; };
        let extent = |key: &str| planar.get(key).and_then(Value::as_f64);
        let pose = Puzzle5dPart2d {
            shape: planar.get("shape").and_then(Value::as_str).map(str::to_owned),
            width: extent("width"), height: extent("height"), radius: extent("radius"),
            ..Default::default()
        };
        let radius = pose.radius.filter(|value| value.is_finite() && *value > 0.0).unwrap_or(PUZZLE5D_DEFAULT_PART_RADIUS);
        u32::try_from(index).ok().and_then(|index| index.checked_add(1))
            .map_or(fallback, |shape| (shape, radius, board_rectangle(&pose)))
    }).collect()
}

impl Puzzle5dPlannerBoard {
    /// 🏗️ The board of `document` with the run's `provisional` placements already on it.
    pub fn new(document: &Puzzle5dDocument, provisional: &[Puzzle5dMutation]) -> Result<Self, Fault> {
        let catalogs = Puzzle5dDocument { parts: Vec::new(), fasteners: Vec::new(), ..document.clone() };
        let mut board = Self { catalogs, parts: Vec::with_capacity(document.parts.len()), committed: document.parts.len(), grips: HashMap::new(), grid: Puzzle5dPointGrid::new(PUZZLE5D_PLANNER_HOST_GRIP_CELL), kinds: HashMap::new(), preview_footprints: Vec::new() };
        for part in &document.parts {
            board.push(part);
        }
        for mutation in provisional {
            if let Puzzle5dMutation::CreatePart(create) = mutation {
                board.push(&editor_part(&create.part)?);
            }
        }
        Ok(board)
    }

    /// 🪟️ Captures unambiguous footprint slots from the same world mesh lane the planner uses.
    fn with_preview_footprints(mut self, snapshot: &Puzzle3dPlaySnapshot) -> Self {
        let lane = semio_s_artifact_puzzle_3d_editor_session::mesh_lane(&puzzle3d_scene_snapshot_from_document(snapshot.typed()));
        self.preview_footprints = planner_mesh_footprints(self.catalogs.kind_catalogs.as_ref(), &lane);
        self
    }

    fn push(&mut self, part: &Puzzle5dPart) {
        let rectangle = board_rectangle(&part.part_2d);
        let index = self.parts.len();
        let radius = part.part_2d.radius.filter(|radius| *radius > 0.0).unwrap_or(PUZZLE5D_DEFAULT_PART_RADIUS);
        let grips: Vec<(String, f64, [f64; 3])> = part.grips.iter().map(|grip| (puzzle5d_grip_full_id(&part.id, &grip.id), grip.grip_2d.angle, world_grip_position(part, grip))).collect();
        for (grip_index, (full_id, angle, world)) in grips.iter().enumerate() {
            self.grips.insert(full_id.clone(), (index, *angle));
            self.grid.insert(*world, (index as u32, grip_index as u32));
        }
        let kind = part.part_kind.clone().unwrap_or_default();
        self.kinds.entry(kind.clone()).or_insert(index);
        self.parts.push(Puzzle5dPlannerBoardPart { part_kind: kind, center: [part.part_2d.x, part.part_2d.y], radius, rectangle, grips, templates: part.grips.iter().map(|grip| (grip.id.clone(), grip.grip_2d.clone())).collect() });
    }

    /// 🪚️ Keeps the committed parts and the first `placements` provisional ones.
    fn truncate(&mut self, placements: usize) {
        while self.parts.len() > self.committed + placements {
            let Some(part) = self.parts.pop() else { break };
            let index = self.parts.len();
            for (grip_index, (full_id, _, world)) in part.grips.iter().enumerate() {
                self.grips.remove(full_id);
                self.grid.remove(*world, (index as u32, grip_index as u32));
            }
            if self.kinds.get(&part.part_kind) == Some(&index) {
                self.kinds.remove(&part.part_kind);
            }
        }
    }

    pub fn placements(&self) -> usize {
        self.parts.len() - self.committed
    }

    /// 🧷️ The flat center a new part of `radius` takes next to its host grip: out along the host grip's flat
    /// angle, one gap past both rims — the board synthesis every adopted planner placement uses.
    fn beside(&self, host: (usize, f64), radius: f64, rectangle: Option<[f64; 2]>) -> [f64; 2] {
        let part = &self.parts[host.0];
        let (y, x) = host.1.sin_cos();
        let outward = |r: f64, rect: Option<[f64; 2]>| rect.map_or(r, |half| x.abs() * half[0] + y.abs() * half[1]);
        let distance = outward(radius, rectangle) + outward(part.radius, part.rectangle) + PUZZLE5D_BOARD_PLACEMENT_GAP;
        [part.center[0] + x * distance, part.center[1] + y * distance]
    }

    /// 🏷️ The display label the next placement of `part_kind` takes: this board already carries every
    /// committed part and every provisional placement of the run, so a filled part is numbered in the same
    /// series a hand-placed one would join (`puzzle5d_next_part_label`'s contract, over the board).
    fn next_label(&self, part_kind: &str) -> String {
        let base = crate::editor::puzzle5d::catalog::puzzle5d_kind_catalog_label(&self.catalogs, part_kind);
        let peers = self.parts.iter().filter(|part| part.part_kind == part_kind).count();
        if peers == 0 { base } else { format!("{base} {}", peers.saturating_add(1)) }
    }

    /// 🧲️ The flat center of a candidate posed at `origin`: beside the grip nearest to it.
    fn candidate_center(&self, origin: [f64; 3], radius: f64, rectangle: Option<[f64; 2]>) -> [f64; 2] {
        match self.grid.nearest(origin, PUZZLE5D_PLANNER_HOST_GRIP_REACH) {
            Some((_, (part, grip))) => self.beside((part as usize, self.parts[part as usize].grips[grip as usize].1), radius, rectangle),
            None => self.parts.first().map_or([0.0, 0.0], |part| part.center),
        }
    }

    /// 🌱️ The 5d part and fastener one planner placement becomes, placed on the board.
    fn adopt(&mut self, object: &Puzzle3dObject, connect: &ConnectVortices) -> Result<(Puzzle5dPart, Puzzle5dFastener), Fault> {
        let part_kind = object.object_kind.clone().unwrap_or_else(|| "Part".into());
        let catalog = part_catalog_row(&part_kind, self.catalogs.kind_catalogs.as_ref());
        let authored = grips_from_templates(&self.catalogs, &part_kind);
        let peers = self.kinds.get(&part_kind).map(|index| &self.parts[*index].templates);
        let planar = catalog.and_then(|row| row.get("presentation2d"));
        let spatial = catalog.and_then(|row| row.get("presentation3d"));
        let grips: Vec<Puzzle5dGrip> = object
            .vortices
            .iter()
            .enumerate()
            .map(|(index, vortex)| Puzzle5dGrip {
                id: vortex.id.clone(),
                grip_kind: Some(vortex.vortex_kind.clone().unwrap_or_else(|| "grip".into())),
                grip_2d: authored.iter().find(|grip| grip.id == vortex.id).map(|grip| grip.grip_2d.clone())
                    .or_else(|| peers.and_then(|grips| grips.iter().find(|(id, _)| id == &vortex.id).or_else(|| grips.get(index))).map(|(_, grip)| grip.clone()))
                    .unwrap_or_default(),
                grip_3d: Puzzle5dGrip3d { position: vortex.position, direction: vortex.direction, radius: Some(vortex.radius.unwrap_or(0.36)), label: vortex.label.clone() },
            })
            .collect();
        let own = |grip: &str| grip.split_once(':').is_some_and(|(part, _)| part == object.id);
        let host = [&connect.attracting, &connect.attracted].into_iter().find(|grip| !own(grip)).and_then(|grip| self.grips.get(grip.as_str()).copied()).ok_or_else(|| Fault::from("puzzle5d-planner-host-grip"))?;
        let mut board_pose = Puzzle5dPart2d {
            shape: Some(planar.and_then(|value| value.get("shape")).and_then(semio_framework_pack_json::Value::as_str).unwrap_or("circle").into()),
            radius: planar.and_then(|value| value.get("radius")).and_then(semio_framework_pack_json::Value::as_f64).or(Some(PUZZLE5D_DEFAULT_PART_RADIUS)),
            width: planar.and_then(|value| value.get("width")).and_then(semio_framework_pack_json::Value::as_f64),
            height: planar.and_then(|value| value.get("height")).and_then(semio_framework_pack_json::Value::as_f64),
            icon_kind: planar.and_then(|value| value.get("iconKind")).and_then(semio_framework_pack_json::Value::as_str).map(str::to_owned),
            text: Some(part_kind.clone()),
            ..Default::default()
        };
        let radius = board_pose.radius.filter(|value| value.is_finite() && *value > 0.0).unwrap_or(PUZZLE5D_DEFAULT_PART_RADIUS);
        let [x, y] = self.beside(host, radius, board_rectangle(&board_pose));
        board_pose.x = x;
        board_pose.y = y;
        let label = object.label.clone().filter(|label| !label.is_empty()).unwrap_or_else(|| self.next_label(&part_kind));
        let part = Puzzle5dPart {
            id: object.id.clone(),
            part_kind: Some(part_kind.clone()),
            anchor: Default::default(),
            part_2d: board_pose,
            part_3d: Puzzle5dPart3d {
                origin: object.origin,
                mesh_url: if catalog.is_some() { None } else { object.mesh_url.clone().filter(|url| !url.trim().is_empty()) },
                representation_id: None,
                orientation: object.orientation.or_else(|| spatial.and_then(|pose| pose.get("orientation")).and_then(puzzle5d_value_as_f64_4)).or(Some([0.0, 0.0, 0.0, 1.0])),
                scale: object.scale.as_ref().map(|scale| match scale {
                    Puzzle3dScale::Uniform(factor) => semio_framework_pack_json::json!(factor),
                    Puzzle3dScale::Vec3(axes) => semio_framework_pack_json::json!(axes),
                }).or_else(|| spatial.and_then(|pose| pose.get("scale")).filter(|scale| scale.is_array()).cloned()),
                label: Some(label),
            },
            grips,
        };
        let fastener = Puzzle5dFastener { id: connect.id.clone(), source: connect.attracting.clone(), target: connect.attracted.clone(), fastener_kind: None, gap: connect.gap, shift: connect.shift, rise: connect.rise, rotation: connect.rotation, turn: connect.turn, tilt: connect.tilt, x: connect.x, y: connect.y };
        self.push(&part);
        Ok((part, fastener))
    }

    /// 🖌️ The 5d part and fastener a brush suggestion becomes, placed on the board: the candidate kind posed as the
    /// search posed it, its grips from the planner's kind catalog, docked from its source grip onto the target.
    pub fn adopt_suggestion(&mut self, catalogs: &Puzzle3dKindCatalogs, preview: &BrushPreviewState, part_id: String, fastener_id: String) -> Result<(Puzzle5dPart, Puzzle5dFastener), Fault> {
        let kind = catalogs.objects.iter().find(|kind| kind.id == preview.object_kind_id).ok_or_else(|| Fault::from("puzzle5d-planner-suggestion-kind"))?;
        let source = kind.vortices.get(preview.source_vortex_index).ok_or_else(|| Fault::from("puzzle5d-planner-suggestion-grip"))?;
        let object = Puzzle3dObject {
            id: part_id.clone(),
            label: None,
            object_kind: Some(preview.object_kind_id.clone()),
            anchor: Default::default(),
            origin: preview.origin,
            orientation: Some(preview.orientation),
            scale: preview.scale.clone().and_then(|scale| semio_framework_value::FromValue::from_value(scale).ok()),
            mesh_url: Some(preview.mesh_url.clone()),
            representation_id: None,
            vortices: kind.vortices.iter().map(|template| Puzzle3dVortex { id: template.id.clone(), vortex_kind: template.vortex_kind.clone(), label: None, position: template.point, direction: Some(template.direction), radius: template.radius, hidden: false, locked: false }).collect(),
            hidden: false,
            locked: false,
        };
        let connect = ConnectVortices { id: fastener_id, attracting: preview.target_vortex_full_id.clone(), attracted: puzzle5d_grip_full_id(&part_id, &source.id), gap: 0.0, shift: 0.0, rise: 0.0, rotation: 0.0, turn: 0.0, tilt: 0.0, x: 0.0, y: 0.0, index: None };
        self.adopt(&object, &connect)
    }

    /// 🔁️ One planner tick as the 5d tick: the provisional tail retracted, every placement pair translated and
    /// placed, and every `instance3d` record paired with its `placement2d` twin (a placed part's twin sits exactly
    /// on the part).
    pub fn translate(&mut self, tick: ToolRunTick) -> Result<ToolRunTick, Fault> {
        if let Some(length) = tick.retract_to {
            self.truncate(length as usize / PUZZLE5D_PLACEMENT_OPS);
        }
        if tick.append_ops.len() % PUZZLE5D_PLACEMENT_OPS != 0 {
            return Err(Fault::from("puzzle5d-planner-tick-ops"));
        }
        let mut append_ops = Vec::with_capacity(tick.append_ops.len());
        let mut placed: Vec<([f32; 3], [f64; 2], u32)> = Vec::new();
        for pair in tick.append_ops.chunks(PUZZLE5D_PLACEMENT_OPS) {
            let decode = |bytes: &[u8]| <Puzzle3dMutation as protocol::OpBinary>::decode_op(bytes).map_err(|error| Fault::from(format!("puzzle5d-planner-tick-op: {error}")));
            let (Puzzle3dMutation::CreateObject(create), Puzzle3dMutation::ConnectVortices(connect)) = (decode(&pair[0])?, decode(&pair[1])?) else {
                return Err(Fault::from("puzzle5d-planner-tick-placement"));
            };
            let (part, fastener) = self.adopt(&create.object, &connect)?;
            let footprint = planner_footprint_index(self.catalogs.kind_catalogs.as_ref(), part.part_kind.as_deref());
            placed.push((create.object.origin.map(|axis| axis as f32), [part.part_2d.x, part.part_2d.y], footprint));
            let encode = |mutation: Puzzle5dMutation| <Puzzle5dMutation as protocol::OpBinary>::encode_op(&mutation).map_err(|error| Fault::from(format!("puzzle5d-planner-tick-op: {error}")));
            append_ops.push(encode(create_part(schema_part(&part)?, None))?);
            append_ops.push(encode(connect_grips(fastener.id, fastener.source, fastener.target, fastener.fastener_kind, fastener.gap, fastener.shift, fastener.rise, fastener.rotation, fastener.turn, fastener.tilt, fastener.x, fastener.y, None))?);
        }
        let mut trace = Vec::with_capacity(tick.trace.len());
        for page in tick.trace {
            let mut ops = Vec::with_capacity(page.ops.len() * 2);
            for op in page.ops {
                ops.push(op);
                match op {
                    ToolRunTraceOp::Upsert { key, verdict, reason, subject: ToolRunTraceSubject::Instance3d { mesh, position, .. } } => {
                        let twin = Self::twin(key)?;
                        let accepted = (verdict == ToolRunVerdict::Success)
                            .then(|| placed.iter().position(|(origin, _, _)| *origin == position))
                            .flatten().map(|index| placed.remove(index));
                        let (_, center, shape) = accepted.unwrap_or_else(|| {
                            let (shape, radius, rectangle) = self.preview_footprints.get(mesh as usize).copied()
                                .unwrap_or((PUZZLE5D_PLANNER_TRACE_SHAPE_CIRCLE, PUZZLE5D_DEFAULT_PART_RADIUS, None));
                            (position, self.candidate_center(position.map(f64::from), radius, rectangle), shape)
                        });
                        ops.push(ToolRunTraceOp::Upsert { key: twin, verdict, reason, subject: ToolRunTraceSubject::Placement2d { shape, position: center.map(|axis| axis as f32), rotation: 0.0 } });
                    }
                    ToolRunTraceOp::Retire { key } => ops.push(ToolRunTraceOp::Retire { key: Self::twin(key)? }),
                    _ => {}
                }
            }
            for chunk in ops.chunks(TOOL_RUN_TRACE_PAGE_OPS_MAX) {
                trace.push(ToolRunTracePage { identity: page.identity, page: page.page, ops: chunk.to_vec() });
            }
        }
        Ok(ToolRunTick { append_ops, trace, ..tick })
    }

    fn twin(key: u64) -> Result<u64, Fault> {
        if key & PUZZLE5D_PLANNER_TRACE_TWIN_BIT != 0 {
            return Err(Fault::from("puzzle5d-planner-trace-key-space"));
        }
        Ok(key | PUZZLE5D_PLANNER_TRACE_TWIN_BIT)
    }
}
//#endregion 🔖️Board

//#region 🔖️Job
/// ♻️ The owners one `Puzzle5dPlannerToolRunJob` still holds once its inner planner closes, retired as one controlled bundle.
#[derive(semio_framework_value::RetireOwned)]
struct Puzzle5dPlannerOwners {
    board: Option<Puzzle5dPlannerBoard>,
    pending: VecDeque<Vec<u8>>,
}

/// ⏯️ A 5d planner run job as the framework ledger steps it (fill run, fill revalidation, brush suggestions): the
/// planner job steps inside its own
/// step context under this step's fuel, deadline and cancellation, and every tick it reports is translated
/// onto the 5d document before it leaves the job — one job payload page per step, so a translated tick larger
/// than a page leaves as consecutive ticks over the following steps, before the planner steps again.
pub struct Puzzle5dPlannerToolRunJob {
    inner: Puzzle5dPlanner,
    board: Option<Puzzle5dPlannerBoard>,
    pending: VecDeque<Vec<u8>>,
    close_owners: crate::puzzle_job::WorkClosing<Puzzle5dPlannerOwners>,
    outbox: crate::puzzle_job::JobOutbox,
    closing: bool,
}

/// 🎯️ The planner job a [`Puzzle5dPlannerToolRunJob`] steps: plain, or the fill planner, retargetable in place across base and count changes.
enum Puzzle5dPlanner {
    Plain(ToolRunJob),
    Fill(Box<semio_s_artifact_puzzle_3d_editor_modes::tools::fill::Puzzle3dFillToolRunJob>),
}

impl std::ops::Deref for Puzzle5dPlanner {
    type Target = dyn InteractiveJob + Send;
    fn deref(&self) -> &Self::Target {
        match self {
            Self::Plain(job) => job.as_ref(),
            Self::Fill(job) => &**job,
        }
    }
}

impl std::ops::DerefMut for Puzzle5dPlanner {
    fn deref_mut(&mut self) -> &mut Self::Target {
        match self {
            Self::Plain(job) => job.as_mut(),
            Self::Fill(job) => &mut **job,
        }
    }
}

impl Puzzle5dPlannerToolRunJob {
    pub fn new(inner: ToolRunJob, board: Puzzle5dPlannerBoard) -> Self {
        Self { inner: Puzzle5dPlanner::Plain(inner), board: Some(board), close_owners: Default::default(), pending: VecDeque::new(), outbox: Default::default(), closing: false }
    }

    pub fn fill(inner: semio_s_artifact_puzzle_3d_editor_modes::tools::fill::Puzzle3dFillToolRunJob, board: Puzzle5dPlannerBoard) -> Self {
        Self { inner: Puzzle5dPlanner::Fill(Box::new(inner)), board: Some(board), close_owners: Default::default(), pending: VecDeque::new(), outbox: Default::default(), closing: false }
    }

    fn payload_bytes(payload: &RetainedJobPayload) -> Result<Vec<u8>, Fault> {
        let mut bytes = Vec::with_capacity(payload.len());
        for index in 0..payload.page_count() {
            bytes.extend_from_slice(payload.page(index).ok_or_else(|| Fault::from("puzzle5d-planner-tick-page"))?);
        }
        Ok(bytes)
    }

    fn translate(&mut self, bytes: &[u8]) -> Result<(), Fault> {
        let tick = ToolRunTick::decode(bytes).map_err(|error| Fault::from(format!("puzzle5d-planner-tick: {error}")))?;
        let board = self.board.as_mut().ok_or_else(|| Fault::from("puzzle5d-planner-board-retired"))?;
        self.pending.extend(puzzle5d_planner_tick_pages(board.translate(tick)?)?);
        Ok(())
    }

    fn turn(&mut self, context: &mut StepContext<'_>, claim: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> Result<JobTurn, semio_framework_job::OriginalTurnFailure> {
        if self.closing || context.is_cancelled() {
            return Ok(JobTurn::Cancelled);
        }
        if let Some(bytes) = self.pending.pop_front() {
            return Ok(JobTurn::Preview(bytes));
        }
        enum Planned {
            Idle,
            Yield,
            Cancelled,
            Complete,
            Preview(Vec<u8>),
            Checkpoint(u64, Vec<u8>),
            Fault(Vec<u8>),
        }
        let outcome = match self.inner.step(context, claim) {
            semio_framework_job::InteractiveJobStep::Outcome(outcome) => outcome,
            semio_framework_job::InteractiveJobStep::Continuation(failure) => return Err(failure),
        };
        let planned = match outcome {
            None => Planned::Idle,
            Some(JobOutcomeBorrow::Yield { .. }) => Planned::Yield,
            Some(JobOutcomeBorrow::Cancelled { .. }) => Planned::Cancelled,
            Some(JobOutcomeBorrow::Complete { .. }) => Planned::Complete,
            Some(JobOutcomeBorrow::PreviewReady { payload, .. }) => match Self::payload_bytes(payload) {
                Ok(bytes) => Planned::Preview(bytes),
                Err(fault) => Planned::Fault(fault.message.into_bytes()),
            },
            Some(JobOutcomeBorrow::CheckpointReady { state, applied_progress, .. }) => match Self::payload_bytes(state) {
                Ok(bytes) => Planned::Checkpoint(applied_progress, bytes),
                Err(fault) => Planned::Fault(fault.message.into_bytes()),
            },
            Some(JobOutcomeBorrow::Fault { detail, .. }) => Planned::Fault(Self::payload_bytes(detail).unwrap_or_default()),
        };
        Ok(match planned {
            Planned::Idle | Planned::Yield => JobTurn::Yield,
            Planned::Cancelled => JobTurn::Cancelled,
            Planned::Complete => JobTurn::Complete,
            Planned::Checkpoint(applied_progress, state) => JobTurn::Checkpoint { applied_progress, state },
            Planned::Fault(bytes) => JobTurn::Fault(bytes),
            Planned::Preview(bytes) => match self.translate(&bytes) {
                Ok(()) => self.pending.pop_front().map_or(JobTurn::Yield, JobTurn::Preview),
                Err(fault) => JobTurn::Fault(fault.message.into_bytes()),
            },
        })
    }
}

/// 📃️ One translated tick as consecutive encoded ticks of at most one job payload page each: the first carries
/// the retraction, the placements and their entities, the last the steps and progress, and the trace records
/// are spread over all of them in order.
pub fn puzzle5d_planner_tick_pages(tick: ToolRunTick) -> Result<Vec<Vec<u8>>, Fault> {
    let encode = |tick: &ToolRunTick| tick.encode().map_err(|error| Fault::from(format!("puzzle5d-planner-tick: {error}")));
    let whole = encode(&tick)?;
    if whole.len() <= JOB_PAYLOAD_PAGE_BYTES {
        return Ok(vec![whole]);
    }
    let records: Vec<(ToolRunIdentity, u32, ToolRunTraceOp)> = tick.trace.iter().flat_map(|page| page.ops.iter().map(move |op| (page.identity, page.page, *op))).collect();
    for parts in (whole.len() / JOB_PAYLOAD_PAGE_BYTES + 1)..=records.len().max(1) {
        let chunk = records.len().div_ceil(parts).max(1);
        let ticks: Vec<ToolRunTick> = (0..parts)
            .map(|index| {
                let (first, last) = (index == 0, index + 1 == parts);
                let mut trace: Vec<ToolRunTracePage> = Vec::new();
                for (identity, page, op) in records.iter().skip(index * chunk).take(chunk) {
                    match trace.last_mut() {
                        Some(current) if current.identity == *identity && current.page == *page && current.ops.len() < TOOL_RUN_TRACE_PAGE_OPS_MAX => current.ops.push(*op),
                        _ => trace.push(ToolRunTracePage { identity: *identity, page: *page, ops: vec![*op] }),
                    }
                }
                ToolRunTick {
                    identity: tick.identity,
                    sequence: tick.sequence,
                    progress: if last { tick.progress.clone() } else { None },
                    steps: if last { tick.steps.clone() } else { Vec::new() },
                    trace,
                    append_ops: if first { tick.append_ops.clone() } else { Vec::new() },
                    append_entities: if first { tick.append_entities.clone() } else { Vec::new() },
                    retract_to: if first { tick.retract_to } else { None },
                    payload: if last { tick.payload.clone() } else { None },
                    payload_update:if last{tick.payload_update}else{None},
                }
            })
            .collect();
        let encoded = ticks.iter().map(encode).collect::<Result<Vec<_>, _>>()?;
        if encoded.iter().all(|bytes| bytes.len() <= JOB_PAYLOAD_PAGE_BYTES) {
            return Ok(encoded);
        }
    }
    Err(Fault::from("puzzle5d-planner-tick-page-bytes"))
}

impl Puzzle5dPlannerToolRunJob {
    /// 🪜️ The step body; its value refusals are lifted into the original failure at the trait boundary.
    fn step_value<'a>(&'a mut self, cx: &mut StepContext<'_>, claim: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        match self.outbox.phase(cx)? {
            crate::puzzle_job::OutboxPhase::Building => return self.outbox.advance(cx).map_err(semio_framework_job::OriginalTurnFailure::from),
            crate::puzzle_job::OutboxPhase::Delivered | crate::puzzle_job::OutboxPhase::Retiring => {
                self.outbox.retire_step(cx)?;
                return Ok(None);
            }
            crate::puzzle_job::OutboxPhase::Idle => {}
        }
        let turn = self.turn(cx, claim)?;
        self.outbox.settle(turn, cx).map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

impl semio_plugin::ToolRunRetargetableJob<Puzzle5dConfig, Puzzle5dPlaySnapshot, Puzzle5dMutation> for Puzzle5dPlannerToolRunJob {
    fn rebind(&mut self, identity: ToolRunIdentity, _base: std::sync::Arc<Puzzle5dPlaySnapshot>) {
        if let Puzzle5dPlanner::Fill(job) = &mut self.inner {
            job.rebind_identity(identity);
        }
    }

    fn hold(&mut self, _held: &[&Puzzle5dMutation]) {}

    fn restating(&self) -> bool {
        false
    }

    fn reconfigure(&mut self, identity: ToolRunIdentity, config: std::sync::Arc<Puzzle5dConfig>) -> bool {
        match &mut self.inner {
            Puzzle5dPlanner::Fill(job) => semio_plugin::ToolRunRetargetableJob::reconfigure(&mut **job, identity, std::sync::Arc::new(puzzle3d_config(&config))),
            Puzzle5dPlanner::Plain(_) => false,
        }
    }
}

impl InteractiveJob for Puzzle5dPlannerToolRunJob {
    fn checkpoint_follows_preview(&self) -> bool {
        self.pending.is_empty() && self.inner.checkpoint_follows_preview()
    }

    fn step<'a>(&'a mut self,cx:&mut semio_framework_job::StepContext<'_>,claim:&mut semio_framework_job::OriginalJobReturnClaim<'_>)->semio_framework_job::InteractiveJobStep<'a>{semio_framework_job::InteractiveJobStep::from_callback(self.step_value(cx,claim))}

    fn borrow_outcome<'a>(&'a self, descriptor: &'a semio_framework_job::JobOutcomeDescriptor) -> Result<semio_framework_job::JobOutcomeView<'a>, semio_framework_value::ValueError> {
        self.outbox.borrow_outcome(descriptor)
    }

    fn begin_close(&mut self) {
        self.closing = true;
        self.inner.begin_close();
    }

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        semio_framework_job::close_original_nested_step(cx,|cx,grant|{
            self.begin_close();
            if !self.outbox.terminal_is_empty() {
                let demand = self.outbox.retirement_demands()?;
                return semio_framework_job::close_original_effect_step(cx, demand, |effect| semio_framework_value::RetainedWorkPoll::Complete(self.outbox.close_step(effect)));
            }
            if !self.inner.terminal_is_empty() {
                let child = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_depth: grant.maximum_depth.saturating_sub(1), ..grant };
                return Ok(match cx.with_retained_loan(child, |same| self.inner.close_step(same))? {
                    InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress },
                    step => step,
                });
            }
            if self.board.is_some() || !self.pending.is_empty() {
                self.close_owners.stage(Puzzle5dPlannerOwners { board: self.board.take(), pending: std::mem::take(&mut self.pending) });
            }
            self.close_owners.close_step(cx)
        })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands()?.copy_bytes)
    }

    fn next_close_capacity_byte_demand(&self, _maximum_copy_bytes: usize) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands()?.capacity_bytes)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands()?.release_bytes)
    }

    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands()?.depth)
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.outbox.terminal_is_empty() && self.inner.terminal_is_empty() && self.board.is_none() && self.pending.is_empty() && self.close_owners.is_empty()
    }
}

impl Puzzle5dPlannerToolRunJob {
    fn close_demands(&self) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if !self.outbox.terminal_is_empty() {
            return self.outbox.retirement_demands();
        }
        if !self.inner.terminal_is_empty() {
            return Ok(semio_framework_value::RetirementDemand { copy_bytes: self.inner.next_close_copy_byte_demand()?, capacity_bytes: self.inner.next_close_capacity_byte_demand(0)?, release_bytes: self.inner.next_close_release_byte_demand()?, depth: self.inner.next_close_depth_demand()?.saturating_add(1) });
        }
        if self.board.is_some() || !self.pending.is_empty() {
            return Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() });
        }
        self.close_owners.demands(0)
    }
}
//#endregion 🔖️Job

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
