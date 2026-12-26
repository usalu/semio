//! 🧭️ CAD edit-mode tool — Transform: the `🔄️machine` statechart (effects `ToolYield<CadToolLeaf>`, driven by the
//! `🛠️tool-machine` runner) every object gesture commits through. A gumball translate / rotate / scale and the commit of
//! every `spatial.interaction` that lands objects (a construction, `transform.move`/`copy`/`rotate`/`scale*`, a mirror)
//! enter as [`CadToolEntry`]s and leave as ONE `ToolTransaction` of child-lane leaves on the panes' composed
//! `s.stdio.semio@v1/model` children: one relative `drag-`/`rotate-`/`scale-elements` per touched pane plus the
//! `insert-element`s a construction or copy lands (design §12, §20.15). Tool state is never history; the yielded leaves are
//! (design `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️30/NON-DESTRUCTIVE-HISTORY-EDITING/📋️design.md` §5).

#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as protocol;

use semio_s_artifact_cad_cad_config::CadConfigMutation;
use semio_s_artifact_cad_cad_model::{snapshot::cad_pane_model, snapshot::cad_pane_model_slot, snapshot::CadPaneId, snapshot::CadSnapshot};
use semio_s_artifact_cad_cad_mutations::CadMutation;
use machine::Command;
use semio_framework_diagnostic::Fault;
use semio_s_artifact_cad_cad_inferences::next_cad_id;
use semio_plugin::app::ChildEmitPreparation;
use semio_plugin::{ArtifactView, ChildContentView, Emit};
use std::collections::VecDeque;
use semio_framework_tool_machine::{ToolMachineRunner, ToolStep, ToolYield};
use {semio_s_artifact_stdio_semio_model::schema::mutations::drag_elements::DragElements, semio_s_artifact_stdio_semio_model::schema::mutations::insert_element::InsertElement, semio_s_artifact_stdio_semio_model::schema::mutations::rotate_elements::RotateElements, semio_s_artifact_stdio_semio_model::schema::mutations::scale_elements::ScaleElements, semio_s_artifact_stdio_semio_model::schema::mutations::SemioModelMutation};
use semio_s_artifact_stdio_semio_model::schema::mutations::remove_element::RemoveElement;
use semio_s_artifact_stdio_semio_model::schema::mutations::set_element::SetElement;
use semio_s_artifact_stdio_semio_model::schema::snapshot::{SemioModelElement, SemioModelSnapshot};
use std::sync::Arc;

/// 🪪️ The editor app id every transform-tool transaction's `tool` is scoped by: `<appId>#<verb>`.
pub const CAD_EDITOR_APP_ID: &str = "s.cad.cad@1/*#editor";

//#region 🎬️Record
/// 🎬️ How one transform moves its objects — the parameters of the leaf it yields.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CadTransformMotion {
    Drag { offset: [f64; 3] },
    Rotate { axis: [f64; 3], angle: f64 },
    Scale { factors: [f64; 3] },
}

/// 🎬️ One object transform the tool yields: the literal target ids, deduplicated in first-seen order, and the motion.
#[derive(Clone, Debug, PartialEq)]
pub struct CadTransformRecord {
    pub targets: Vec<String>,
    pub motion: CadTransformMotion,
}

impl CadTransformRecord {
    /// ✋️ A drag of `targets` by `offset` — the gumball translate, a `transform.move` commit, an inspector origin delta.
    pub fn drag(targets: impl IntoIterator<Item = String>, offset: [f64; 3]) -> Self {
        Self { targets: cad_unique_targets(targets), motion: CadTransformMotion::Drag { offset } }
    }

    /// 🔄️ A turn of `targets`, each in place, about `axis` by `angle` radians.
    pub fn rotate(targets: impl IntoIterator<Item = String>, axis: [f64; 3], angle: f64) -> Self {
        Self { targets: cad_unique_targets(targets), motion: CadTransformMotion::Rotate { axis, angle } }
    }

    /// 🔍️ A scaling of `targets`, each in place, by `factors`.
    pub fn scale(targets: impl IntoIterator<Item = String>, factors: [f64; 3]) -> Self {
        Self { targets: cad_unique_targets(targets), motion: CadTransformMotion::Scale { factors } }
    }

    /// 🎚️ Whether the motion is one a leaf admits and that moves: finite numbers, a non-zero axis, positive factors,
    /// and never the identity.
    pub fn moves(&self) -> bool {
        match self.motion {
            CadTransformMotion::Drag { offset } => offset.iter().all(|component| component.is_finite()) && offset != [0.0; 3],
            CadTransformMotion::Rotate { axis, angle } => axis.iter().all(|component| component.is_finite()) && axis != [0.0; 3] && angle.is_finite() && angle != 0.0,
            CadTransformMotion::Scale { factors } => factors.iter().all(|factor| factor.is_finite() && *factor > 0.0) && factors != [1.0; 3],
        }
    }

    /// 🧮️ The child leaf this record yields over one pane's share of its targets.
    pub fn leaf(&self, targets: Vec<String>) -> SemioModelMutation {
        match self.motion {
            CadTransformMotion::Drag { offset } => SemioModelMutation::DragElements(DragElements { targets, offset }),
            CadTransformMotion::Rotate { axis, angle } => SemioModelMutation::RotateElements(RotateElements { targets, axis, angle }),
            CadTransformMotion::Scale { factors } => SemioModelMutation::ScaleElements(ScaleElements { targets, factors }),
        }
    }
}

/// 🧱️ One entry of a transform-tool request: an object transform, or one element a construction or a copy lands in a
/// pane's model child.
#[derive(Clone, Debug, PartialEq)]
pub enum CadToolEntry {
    Transform(CadTransformRecord),
    Create { pane: CadPaneId, element: SemioModelElement },
    /// 🧊️ An element whose geometry is exact owned topology computed by an edit: it lands with a topology child of its own.
    CreateDerived { pane: CadPaneId, element: SemioModelElement, geometry: semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot },
    /// ♻️ A standing element an edit reshapes in place: its placement, property sets and geometry are set on the same
    /// element, with a topology child of its own when the new geometry is exact owned topology.
    Reshape { pane: CadPaneId, element: SemioModelElement, geometry: Option<semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot> },
    /// ❌️ An element an edit consumed, removed from whichever pane holds it.
    Remove { id: String },
    /// 🧲️ A move of sub-object primitives (vertices, edges, faces, ...) named by id, each with its offset; resolved against the document's topology children into [`CadToolEntry::BrepLeaves`] before the emit, since it lands on no model child.
    MovePrimitives { pane: CadPaneId, moves: Vec<(String, [f64; 3])> },
    /// 🧱️ The leaves a primitive move lands on one topology child (`breps` slot), published in the same emit as the model leaves.
    BrepLeaves { child_id: String, leaves: Vec<semio_s_artifact_stdio_semio_brep::schema::mutations::SemioBrepMutation> },
    /// 🗒️ A dimension or note the document itself takes, published in the same emit.
    Annotate(Box<semio_s_artifact_cad_cad_model::snapshot::CadAnnotation>),
    /// 🧭️ A construction plane the document itself takes.
    Plane(Box<semio_s_artifact_cad_cad_model::snapshot::CadConstructionPlane>),
}

/// 🧱️ One leaf the transform tool yields: a child-lane leaf on `pane`'s composed model child.
#[derive(Clone, Debug, PartialEq)]
pub struct CadToolLeaf {
    pub pane: CadPaneId,
    pub leaf: SemioModelMutation,
}

/// 🧹️ `targets` without repeats, in first-seen order — the one target list every leaf the tool yields carries.
pub fn cad_unique_targets(targets: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    targets.into_iter().filter(|id| seen.insert(id.clone())).collect()
}
//#endregion 🎬️Record

//#region 🪆️PaneModels
/// 🪆️ The composed model child of every pane that has one, in pane order: the pane, its child id and its content now —
/// what every object edit is decided against and lands in (design §20.15).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CadPaneModels(pub Vec<(CadPaneId, String, SemioModelSnapshot)>);

impl CadPaneModels {
    /// 🔎️ The pane whose model holds `element_id` — element ids are the `"cad"` domain's own object ids, unique across panes.
    pub fn pane_of(&self, element_id: &str) -> Option<CadPaneId> {
        self.0.iter().find(|(_, _, model)| model.elements.iter().any(|element| element.id == element_id)).map(|(pane, _, _)| *pane)
    }

    /// 🗂️ The pane of every element, for a run of lookups over many ids.
    pub fn owners(&self) -> std::collections::HashMap<&str, CadPaneId> {
        self.0.iter().rev().flat_map(|(pane, _, model)| model.elements.iter().map(move |element| (element.id.as_str(), *pane))).collect()
    }

    /// 🔎️ `pane`'s model content.
    pub fn model(&self, pane: CadPaneId) -> Option<&SemioModelSnapshot> {
        self.0.iter().find(|(candidate, _, _)| *candidate == pane).map(|(_, _, model)| model)
    }
}

/// 📏️ The models as they are and as they were one edit ago, for a second document.
const PANE_MODELS_CACHE_CAPACITY: usize = 4;

type PaneModelsKey = (String, [Option<(String, Option<[u8; 32]>)>; 4]);

thread_local! {
    static PANE_MODELS: std::cell::RefCell<Vec<(PaneModelsKey, Arc<CadPaneModels>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 🪆️ Every pane's composed `s.stdio.semio@v1/model` child out of `children`, cloned once per child revision and shared; a
/// pane without a handle, or whose child is not composed as that dialect or cannot be read, contributes nothing (commits are
/// refused while a live child cannot be read).
pub fn cad_pane_models(snapshot: &CadSnapshot, children: &ChildContentView) -> Arc<CadPaneModels> {
    let key: PaneModelsKey = (snapshot.id.clone(), CadPaneId::all().map(|pane| cad_pane_model(snapshot, pane).map(|child| (child.child_id.clone(), children.revision(cad_pane_model_slot(pane), &child.child_id).ok()))));
    if let Some(models) = PANE_MODELS.with_borrow(|cache| cache.iter().find(|(held, _)| *held == key).map(|(_, models)| models.clone())) {
        return models;
    }
    let models = Arc::new(read_pane_models(snapshot, children));
    PANE_MODELS.with_borrow_mut(|cache| {
        if cache.len() >= PANE_MODELS_CACHE_CAPACITY {
            cache.remove(0);
        }
        cache.push((key, models.clone()));
    });
    models
}

fn read_pane_models(snapshot: &CadSnapshot, children: &ChildContentView) -> CadPaneModels {
    CadPaneModels(
        CadPaneId::all()
            .into_iter()
            .filter_map(|pane| {
                let child_id = cad_pane_model(snapshot, pane)?.child_id.clone();
                let slot = cad_pane_model_slot(pane);
                let dialect = children.dialect(slot, &child_id)?;
                if dialect.artifact_kind != "s.stdio.semio" || dialect.standard != "v1" || dialect.subset != "model" {
                    return None;
                }
                let model = children.typed_read::<SemioModelSnapshot>(slot, &child_id).ok()?.clone();
                Some((pane, child_id, model))
            })
            .collect(),
    )
}

/// 🧱️ The leaves one pane's composed model child receives: its pane, child id and native leaves in their own order.
#[derive(Clone, Debug, PartialEq)]
pub struct CadPaneLeaves {
    pub pane: CadPaneId,
    pub child_id: String,
    pub leaves: Vec<SemioModelMutation>,
}

/// 🧮️ `leaves` as one batch per touched pane child, in pane order, each pane's leaves in their own order; nothing touched is empty.
pub fn cad_pane_leaves(models: &CadPaneModels, leaves: Vec<CadToolLeaf>) -> Vec<CadPaneLeaves> {
    let mut remaining = leaves;
    models
        .0
        .iter()
        .filter_map(|(pane, child_id, _)| {
            let (owned, rest): (Vec<CadToolLeaf>, Vec<CadToolLeaf>) = std::mem::take(&mut remaining).into_iter().partition(|leaf| leaf.pane == *pane);
            remaining = rest;
            let leaves: Vec<SemioModelMutation> = owned.into_iter().map(|leaf| leaf.leaf).collect();
            (!leaves.is_empty()).then(|| CadPaneLeaves { pane: *pane, child_id: child_id.clone(), leaves })
        })
        .collect()
}

/// 📮️ `leaves` as one edit per touched pane child ([`cad_pane_leaves`]) — stamped with `transaction` (ONE composite
/// group, one history row, design §12) when a committed tool transaction yielded them, a plain child edit otherwise;
/// nothing touched is the empty emit. Every preparation is born unqualified: the retained child-edit work qualifies it.
pub fn cad_child_leaves_emit(models: &CadPaneModels, transaction: Option<protocol::TransactionRef>, leaves: Vec<CadToolLeaf>) -> Emit<CadMutation, CadConfigMutation> {
    let child_preparations: VecDeque<ChildEmitPreparation> = cad_pane_leaves(models, leaves)
        .into_iter()
        .map(|batch| ChildEmitPreparation::of_owned::<SemioModelSnapshot, SemioModelMutation>(cad_pane_model_slot(batch.pane), batch.child_id, batch.leaves))
        .collect();
    match child_preparations.is_empty() {
        true => Emit::default(),
        false => Emit { child_preparations, transaction, ui_scope: semio_framework::kernel::UiDirtyScope::Full, ..Default::default() },
    }
}
//#endregion 🪆️PaneModels

//#region 🛠️TransformTool
/// 📨️ What one transform-tool event carries: the composed pane models it yields against and the entries — dispatch
/// inputs, never tool state.
#[derive(Clone, Debug)]
pub struct CadToolRequest {
    pub models: Arc<CadPaneModels>,
    pub entries: Vec<CadToolEntry>,
}

/// 🧰️ The transform tool's context: empty, because every CAD object gesture reaches the guest as ONE record at its
/// release (the hosts preview the drag locally) — tool state, never history.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CadTransformToolContext;

fn cad_transform_tool_context(input: CadTransformToolContext) -> CadTransformToolContext {
    input
}

fn entries_apply(_context: &CadTransformToolContext, event: Option<&cad_transform_tool::Event>) -> bool {
    matches!(event, Some(cad_transform_tool::Event::Records(request)) if !cad_tool_yields(&request.models, &request.entries).is_empty())
}

fn yield_entries(_context: &mut CadTransformToolContext, event: Option<&cad_transform_tool::Event>, sink: &mut Vec<Command<cad_transform_tool::CadTransformTool>>) {
    let Some(cad_transform_tool::Event::Records(request)) = event else { return };
    sink.extend(cad_tool_yields(&request.models, &request.entries).into_iter().map(|(key, leaf)| Command::Effect(ToolYield::upsert(key, leaf))));
    sink.push(Command::Effect(ToolYield::Commit));
}

machine::statechart! {
    machine cad_transform_tool {
        context: CadTransformToolContext;
        event Event { Records(CadToolRequest) }
        input: CadTransformToolContext;
        output: ();
        effect: ToolYield<CadToolLeaf>;
        context_from_input: cad_transform_tool_context;
        initial: idle;
        state idle {
            on Records if entries_apply => idle do yield_entries;
        }
    }
}

/// 🧷️ The transform tool's host: its chart declares no timer, no invoke and no foreign effect, so every duty is empty.
pub struct CadTransformToolHost;

impl machine::Host<cad_transform_tool::CadTransformTool> for CadTransformToolHost {
    fn execute_effect(&mut self, _actor: machine::ActorId, _effect: ToolYield<CadToolLeaf>) {}
    fn schedule(&mut self, _actor: machine::ActorId, _timer: machine::TimerId, _delay_ms: u64) {}
    fn cancel_timer(&mut self, _actor: machine::ActorId, _timer: machine::TimerId) {}
    fn start_task(&mut self, _actor: machine::ActorId, _invoke: machine::InvokeId) {}
    fn cancel_task(&mut self, _actor: machine::ActorId, _invoke: machine::InvokeId) {}
    fn now_ms(&self) -> u64 {
        semio_framework_job::default_now_ms().unwrap_or(0)
    }
}

/// 🧮️ What the tool yields for `entries` on `models`, keyed and in order: each transform's leaf per touched pane, then
/// each created element — every one folded onto its pane's running model, so a later entry sees the earlier ones. A
/// leaf whose outcome is a no-op, an Error or a Fatal on that model is not yielded (the tool never commits an edit it
/// knows fails), and an entry for a pane without a model child lands nothing.
pub fn cad_tool_yields(models: &CadPaneModels, entries: &[CadToolEntry]) -> Vec<(String, CadToolLeaf)> {
    let mut states: Vec<(CadPaneId, SemioModelSnapshot)> = models.0.iter().map(|(pane, _, model)| (*pane, model.clone())).collect();
    let mut yields = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let leaves: Vec<(String, CadPaneId, SemioModelMutation)> = match entry {
            CadToolEntry::Transform(record) if record.moves() => states
                .iter()
                .filter_map(|(pane, state)| {
                    let held: std::collections::HashSet<&str> = state.elements.iter().map(|element| element.id.as_str()).collect();
                    let owned: Vec<String> = record.targets.iter().filter(|id| held.contains(id.as_str())).cloned().collect();
                    (!owned.is_empty()).then(|| (format!("transform:{index}:{}", pane.model_definition_id()), *pane, record.leaf(owned)))
                })
                .collect(),
            CadToolEntry::Transform(_) | CadToolEntry::MovePrimitives { .. } | CadToolEntry::BrepLeaves { .. } | CadToolEntry::Annotate(_) | CadToolEntry::Plane(_) => Vec::new(),
            CadToolEntry::Create { pane, element } | CadToolEntry::CreateDerived { pane, element, .. } => vec![(format!("create:{index}"), *pane, SemioModelMutation::InsertElement(InsertElement { element: element.clone(), at: None }))],
            CadToolEntry::Reshape { pane, element, .. } => vec![(format!("reshape:{index}"), *pane, SemioModelMutation::SetElement(SetElement { id: element.id.clone(), class: None, placement: Some(element.placement.clone()), geometry: Some(element.geometry.clone()), spatial_id: None, psets: Some(element.psets.clone()) }))],
            CadToolEntry::Remove { id } => states.iter().find(|(_, state)| state.elements.iter().any(|element| element.id == *id)).map(|(pane, _)| vec![(format!("remove:{index}"), *pane, SemioModelMutation::RemoveElement(RemoveElement { id: id.clone() }))]).unwrap_or_default(),
        };
        for (key, pane, leaf) in leaves {
            let Some((_, state)) = states.iter_mut().find(|(candidate, _)| *candidate == pane) else { continue };
            let outcome = <SemioModelMutation as protocol::ColdMutation<SemioModelSnapshot>>::diff(&leaf, state);
            if outcome.messages().iter().any(|message| message.level >= semio_framework_diagnostic::Severity::Error || message.code.0 == "mutation.no-op") {
                continue;
            }
            let Ok(next) = protocol::apply_diff_cold(outcome.diff(), state) else { continue };
            *state = next;
            yields.push((key, CadToolLeaf { pane, leaf }));
        }
    }
    yields
}

/// 🛠️ Runs `entries` through a transform tool at rest as ONE one-shot transaction — the ref minted from the admission's
/// `authoring_seed`, the host clock and `<appId>#<verb>`, and the yielded leaves in order. `None` when nothing moves or
/// lands: a stranger id, an identity motion or an empty request leaves zero trace.
pub fn cad_transform_tool_commit(verb: &str, authoring_seed: &str, models: &CadPaneModels, entries: Vec<CadToolEntry>) -> Option<(protocol::TransactionRef, Vec<CadToolLeaf>)> {
    let mut runner = ToolMachineRunner::<cad_transform_tool::CadTransformTool, CadTransformToolHost>::start(format!("{CAD_EDITOR_APP_ID}#{verb}"), protocol::ActorId(authoring_seed.into()), CadTransformToolContext, CadTransformToolHost).ok()?;
    match runner.send(cad_transform_tool::Event::Records(CadToolRequest { models: Arc::new(models.clone()), entries }), semio_framework_tool_machine::authoring_clock(0)).ok()? {
        ToolStep::Committed(transaction, leaves) => Some((transaction, leaves)),
        ToolStep::Idle | ToolStep::Open | ToolStep::Aborted(..) | ToolStep::Empty(_) => None,
    }
}

/// 🧾️ The emit one committed transform-tool transaction publishes on the panes' model children: ONE composite group
/// whose member edits carry its ref, labelled from their leaves. A view without command authority (no authoring seed)
/// publishes the yielded leaves plainly; nothing yielded is the empty emit.
pub fn cad_transform_tool_emit(doc: &ArtifactView<'_, CadSnapshot>, verb: &str, entries: Vec<CadToolEntry>) -> Emit<CadMutation, CadConfigMutation> {
    let authoring_seed = doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str());
    let models = cad_pane_models(doc.snapshot, &doc.children);
    match cad_transform_tool_commit(verb, authoring_seed, &models, entries) {
        Some((transaction, leaves)) if !authoring_seed.is_empty() => cad_child_leaves_emit(&models, Some(transaction), leaves),
        Some((_, leaves)) => cad_child_leaves_emit(&models, None, leaves),
        None => Emit::default(),
    }
}

/// 🧊️ [`cad_transform_tool_emit`] for entries that may carry derived topology: every [`CadToolEntry::CreateDerived`]
/// and every [`CadToolEntry::Reshape`] with geometry lands with a topology child of its own, published in the same exact tool transaction as the model leaves.
pub fn cad_tool_entries_emit(doc: &ArtifactView<'_, CadSnapshot>, verb: &str, entries: Vec<CadToolEntry>) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
    use {semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot, semio_s_artifact_stdio_semio_brep::schema::mutations::SemioBrepMutation};
    let held = cad_pane_models(doc.snapshot, &doc.children);
    if entries.iter().any(|entry| matches!(entry, CadToolEntry::Create { element, .. } | CadToolEntry::CreateDerived { element, .. } if held.pane_of(&element.id).is_some())) {
        return Err(Fault::new(semio_framework_diagnostic::FaultOrigin::App, semio_framework_diagnostic::FaultCode::new("app.command.rejected"), "mutation.duplicate-id: an element of this id already exists".to_string()));
    }
    let (brep_entries, entries): (Vec<CadToolEntry>, Vec<CadToolEntry>) = entries.into_iter().filter(|entry| !matches!(entry, CadToolEntry::MovePrimitives { .. })).partition(|entry| matches!(entry, CadToolEntry::BrepLeaves { .. }));
    let (document_entries, entries): (Vec<CadToolEntry>, Vec<CadToolEntry>) = entries.into_iter().partition(|entry| matches!(entry, CadToolEntry::Annotate(_) | CadToolEntry::Plane(_)));
    let mut emit = if entries.is_empty() { Emit::default() } else { cad_model_entries_emit(doc, verb, entries)? };
    for entry in document_entries {
        match entry {
            CadToolEntry::Annotate(annotation) => emit.artifact_mutations.push(CadMutation::CreateAnnotation(semio_s_artifact_cad_cad_mut_documents::create_annotation::CreateAnnotation { annotation: *annotation, index: None })),
            CadToolEntry::Plane(mut plane) => {
                plane.label = format!("P{}", doc.snapshot.construction_planes.len() + 1);
                emit.artifact_mutations.push(CadMutation::CreateConstructionPlane(semio_s_artifact_cad_cad_mut_documents::create_construction_plane::CreateConstructionPlane { plane: *plane, index: None }));
            }
            _ => {}
        }
    }
    for entry in brep_entries {
        if let CadToolEntry::BrepLeaves { child_id, leaves } = entry {
            emit.child_preparations.push_back(ChildEmitPreparation::of_owned::<SemioBrepSnapshot, SemioBrepMutation>("breps", child_id, leaves));
        }
    }
    Ok(emit)
}

/// 🔢️ The most solids with a topology of their own one commit creates; the import keeps parts separate up to here.
pub const CAD_OBJECTS_PER_COMMIT: usize = 512;
/// 🗄️ The most topology children one document holds, below the framework's ceiling of declared children.
pub const CAD_OBJECT_TOPOLOGIES_PER_DOCUMENT: usize = 1_000;

fn cad_model_entries_emit(doc: &ArtifactView<'_, CadSnapshot>, verb: &str, entries: Vec<CadToolEntry>) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
    use {semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot, semio_s_artifact_stdio_semio_brep::schema::mutations::SemioBrepMutation};
    use semio_s_artifact_stdio_semio_model::schema::snapshot::GeometryRef;
    if !entries.iter().any(|entry| matches!(entry, CadToolEntry::CreateDerived { .. } | CadToolEntry::Reshape { geometry: Some(_), .. })) {
        return Ok(cad_transform_tool_emit(doc, verb, entries));
    }
    let refused = |message: &str| Fault::new(semio_framework_diagnostic::FaultOrigin::App, semio_framework_diagnostic::FaultCode::new("cad.derived-object-refused"), message.to_string());
    let mut births: Vec<(String, SemioBrepSnapshot)> = Vec::new();
    let mut own_topology = |element: &mut SemioModelElement, geometry: SemioBrepSnapshot| {
        let child_id = next_cad_id("brep");
        element.geometry = GeometryRef::Brep { brep_id: child_id.clone() };
        births.push((child_id, geometry));
    };
    let entries: Vec<CadToolEntry> = entries
        .into_iter()
        .map(|entry| match entry {
            CadToolEntry::CreateDerived { pane, mut element, geometry } => {
                own_topology(&mut element, geometry);
                CadToolEntry::Create { pane, element }
            }
            CadToolEntry::Reshape { pane, mut element, geometry: Some(geometry) } => {
                own_topology(&mut element, geometry);
                CadToolEntry::Reshape { pane, element, geometry: None }
            }
            other => other,
        })
        .collect();
    if births.iter().any(|(child_id, _)| doc.snapshot.breps.iter().any(|child| child.child_id == *child_id)) {
        return Err(refused("a derived solid requires a fresh topology identity"));
    }
    if births.len() > CAD_OBJECTS_PER_COMMIT || doc.snapshot.breps.len() + births.len() > CAD_OBJECT_TOPOLOGIES_PER_DOCUMENT {
        return Err(Fault::new(semio_framework_diagnostic::FaultOrigin::App, semio_framework_diagnostic::FaultCode::new("cad.document.too-many-objects"), "cad.document.too-many-objects")
            .with_param("created", births.len().to_string())
            .with_param("total", (doc.snapshot.breps.len() + births.len()).to_string())
            .with_param("step", CAD_OBJECTS_PER_COMMIT.to_string())
            .with_param("document", CAD_OBJECT_TOPOLOGIES_PER_DOCUMENT.to_string()));
    }
    let mut emit = cad_transform_tool_emit(doc, verb, entries);
    if emit.child_preparations.is_empty() {
        return Err(refused("a derived solid requires an available composed model"));
    }
    let base = doc.snapshot.breps.len();
    for (offset, (child_id, geometry)) in births.into_iter().enumerate() {
        let index = u32::try_from(base + offset).map_err(|_| refused("topology sibling count exceeds the portable u32 domain"))?;
        let target = semio_framework_artifact_reference::ArtifactRef { artifact_id: child_id.clone(), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "brep".into() } };
        let genesis = semio_plugin::app::ChildEmitGenesis { reference: target.clone(), initial_pack: <SemioBrepSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&geometry) };
        emit.artifact_mutations.push(CadMutation::CreateBrep(semio_s_artifact_cad_cad_mut_documents::create_brep::CreateBrep { child_id: child_id.clone(), target, index }));
        emit.child_preparations.push_front(ChildEmitPreparation::with_genesis::<SemioBrepSnapshot, SemioBrepMutation>("breps", child_id, genesis, Vec::new()));
    }
    Ok(emit)
}

/// 🧊️ Publishes every imported object's topology and model reference in one exact tool transaction, creating the layers the file names that the document lacks.
pub fn cad_import_objects_emit(doc: &ArtifactView<'_, CadSnapshot>, pane: CadPaneId, verb: &str, imported: Vec<semio_s_artifact_cad_cad_io::CadImportedObject>) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
    use semio_s_artifact_stdio_semio_model::schema::snapshot::{Property, PropertySet, PsetValue};
    let refused = |message| Fault::new(semio_framework_diagnostic::FaultOrigin::App, semio_framework_diagnostic::FaultCode::new("cad.import.object-refused"), message);
    let mut layers: Vec<(String, String)> = doc.snapshot.layers.iter().map(|layer| (layer.name.clone(), layer.id.clone())).collect();
    let mut births = Vec::new();
    let entries: Vec<CadToolEntry> = imported
        .into_iter()
        .map(|mut object| {
            object.element.id = next_cad_id("object");
            if let Some(layer) = object.layer {
                let id = match layers.iter().find(|(name, _)| *name == layer.name) {
                    Some((_, id)) => id.clone(),
                    None => {
                        let id = next_cad_id("layer");
                        layers.push((layer.name.clone(), id.clone()));
                        births.push(semio_s_artifact_cad_cad_model::snapshot::CadLayer { id: id.clone(), name: layer.name, color: layer.color, ..Default::default() });
                        id
                    }
                };
                let property = Property { key: "layer".into(), value: PsetValue::Text { value: id } };
                match object.element.psets.iter_mut().find(|set| set.name == semio_s_artifact_cad_cad_model::geometry::CAD_OBJECT_PSET) {
                    Some(set) => set.properties.push(property),
                    None => object.element.psets.push(PropertySet { name: semio_s_artifact_cad_cad_model::geometry::CAD_OBJECT_PSET.into(), properties: vec![property] }),
                }
            }
            CadToolEntry::CreateDerived { pane, element: object.element, geometry: object.geometry }
        })
        .collect();
    let mut emit = cad_model_entries_emit(doc, verb, entries).map_err(|_| refused("geometry import requires an available composed model and fresh topology identities"))?;
    for layer in births {
        emit.artifact_mutations.push(CadMutation::CreateLayer(semio_s_artifact_cad_cad_mut_layers::create_layer::CreateLayer { layer, index: None }));
    }
    Ok(emit)
}
//#endregion 🛠️TransformTool

//#region 🧪️Tests
//#endregion 🧪️Tests
