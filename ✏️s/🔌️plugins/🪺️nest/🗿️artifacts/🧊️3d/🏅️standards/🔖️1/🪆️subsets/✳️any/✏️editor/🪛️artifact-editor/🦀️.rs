//! 🪛️ The `ArtifactEditor` of `s.nest.nest3d`: its stores, its command bridge and its render.

use super::*;
use crate::scene::paint::Marks;
use semio_framework_value::DslValue;
use semio_plugin::{ArtifactEditor, ArtifactOwnedToolJobRequest, ArtifactToolFactoryRegistry, ArtifactView, ConfigView, DraftView, NoDraft, NoDraftMutation, ToolRunJobRequest};
use std::collections::BTreeSet;

/// ✏️ The editor.
#[derive(Default)]
pub struct Nest3dEditor;

fn arg<'a>(args: Option<&'a DslValue>, key: &str) -> Option<&'a DslValue> {
    match args {
        Some(DslValue::Object(entries)) => entries.iter().find(|(name, _)| name == key).map(|(_, value)| value),
        _ => None,
    }
}

fn arg_f64(args: Option<&DslValue>, key: &str, fallback: f64) -> f64 {
    match arg(args, key) {
        Some(DslValue::Number(number)) => number.as_f64(),
        Some(DslValue::String(text)) => text.parse().unwrap_or(fallback),
        _ => fallback,
    }
}

fn arg_u64(args: Option<&DslValue>, key: &str, fallback: u64) -> Result<u64, Fault> {
    let Some(value) = arg(args, key) else { return Ok(fallback) };
    value.as_u64().or_else(|| value.as_f64().and_then(|value| DslValue::json_number(value).as_u64()))
        .or_else(|| value.as_str().and_then(|value| super::dispatch_commands::number(value).ok()))
        .ok_or_else(|| refusal("nest3d.value.invalid", "Enter a nonnegative whole number. / Geben Sie eine nichtnegative ganze Zahl ein."))
}

fn arg_string(args: Option<&DslValue>, key: &str) -> String {
    match arg(args, key) {
        Some(DslValue::String(text)) => text.clone(),
        Some(other) => semio_framework_pack_json::to_json_string(other),
        None => String::new(),
    }
}

fn arg_optional(args: Option<&DslValue>, key: &str) -> Option<String> {
    Some(arg_string(args, key)).filter(|value| !value.is_empty())
}

fn arg_list(args: Option<&DslValue>, key: &str) -> Vec<String> {
    let parts: Vec<String> = match arg(args, key) {
        Some(DslValue::Array(values)) => values.iter().filter_map(|value| match value { DslValue::String(text) => Some(text.clone()), _ => None }).collect(),
        Some(DslValue::String(text)) => text.split(',').map(str::to_string).collect(),
        _ => Vec::new(),
    };
    parts.into_iter().map(|part| part.trim().to_string()).filter(|part| !part.is_empty()).collect()
}

fn arg_numbers(args: Option<&DslValue>, key: &str) -> Vec<f64> {
    match arg(args, key) {
        Some(DslValue::Array(values)) => values.iter().filter_map(|value| match value { DslValue::Number(number) => Some(number.as_f64()), _ => None }).collect(),
        _ => Vec::new(),
    }
}

/// 🖍️ What one pane shows: the shared selection, the held copies, a running preview and its own view settings.
pub fn marks<'a>(config: &'a Nest3dConfig, transient: &Nest3dTransient, selection: &[String], peer_held: &[String], run: Option<&'a tools::nest::Nest3dRunView>) -> Marks<'a> {
    let set = |ids: &[String]| ids.iter().cloned().collect::<BTreeSet<_>>();
    let mut marks = Marks {
        selected: set(selection),
        held: set(&transient.held),
        peer_held: set(peer_held),
        measure: transient.measure.chunks_exact(3).map(|point| [point[0], point[1], point[2]]).collect(),
        measure_selection: config.active_tool == tools::measure::TOOL_ID,
        labels: config.show_labels,
        load_step: usize::try_from(config.load_step).unwrap_or(usize::MAX),
        waiting_page: transient.waiting_page,
        target_reveal: (!config.target_reveal.is_empty()).then_some(config.target_reveal.as_str()),
        section: ["x", "y", "z"].iter().position(|axis| *axis == config.section_axis).map(|axis| (axis, config.section_fraction)),
        ..Default::default()
    };
    if let Some((run, placements)) = run.and_then(|run| run.display_preview().map(|placements| (run, placements))) {
        let best = run.live.is_empty() || run.live == run.best;
        marks.preview = placements;
        for drag in &run.waiting_drag {
            marks.held.insert(crate::scene::key_id(&drag.key));
            marks.waiting_drag.insert(drag.key.clone(), drag.position);
        }
        marks.has_preview = true;
        marks.preview_faulty = crate::scene::violating(&run.conflicts);
        if best {
            marks.preview_order = &run.sequence;
        } else {
            marks.preview_faulty.extend(run.overlapping.iter().map(crate::scene::key_id));
        }
    }
    marks
}

/// 📏️ The tape the armed measure tool stretches between the first two selected copies; none for fewer.
pub fn measured_between(document: &Nest3dSnapshot, selection: &[String]) -> Vec<[f64; 3]> {
    let bodies = crate::scene::bodies_selected(document, &document.placements, selection);
    crate::scene::paint::selection_measurement(&bodies, |id| selection.iter().any(|selected| selected == id)).map_or_else(Vec::new, |centres| centres.to_vec())
}

/// 🖼️ Every body of the editor, free of the framework's view bundle so a test can drive it.
#[allow(clippy::too_many_arguments)]
pub fn render_body(body_key: &str, document: &Nest3dSnapshot, config: &Nest3dConfig, transient: &Nest3dTransient, selection: &[String], peer_held: &[String], run: Option<tools::nest::Nest3dRunView>, view: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    render_body_with_hover(body_key, document, config, transient, selection, peer_held, run, view, windows::layout::PointerHover::default(), None, None)
}

#[allow(clippy::too_many_arguments)]
fn render_body_with_hover(body_key: &str, document: &Nest3dSnapshot, config: &Nest3dConfig, transient: &Nest3dTransient, selection: &[String], peer_held: &[String], run: Option<tools::nest::Nest3dRunView>, view: &semio_plugin::ViewModel, hover: windows::layout::PointerHover<'_>, children: Option<&crate::scene::ViewerChildMeshes>, revision: Option<[u8; 32]>) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    let locale = view.locale;
    let config = &armed(config, view.active_tool_id.as_deref());
    let displayed = run.as_ref().and_then(tools::nest::Nest3dRunView::display_preview).unwrap_or(&document.placements);
    let built = match body_key {
        windows::layout::BODY => {
            let marks = marks(config, transient, selection, peer_held, run.as_ref());
            windows::layout::render_with_child_capture(document, config, &marks, selection, locale, hover, children, revision)
        }
        windows::parts::BODY => windows::parts::render(document, displayed, locale, children),
        windows::containers::BODY => windows::containers::render(document, displayed, locale, children),
        windows::report::BODY => windows::report::render(document, run.as_ref(), locale, children),
        panels::artifact::BODY => panels::artifact::render(document, displayed, view),
        panels::inspection::BODY => panels::inspection::render_with_page(document, displayed, selection, view, transient.waiting_page, config),
        _ => return semio_plugin::built_text_to_component_tree(semio_ui_locale::Label::data(semio_plugin::surface_name(locale, "Unknown view", "Unbekannte Ansicht"))),
    };
    built.map(semio_plugin::built_to_component_tree)
}

fn rendered(body_key: &str, doc: &ArtifactView<'_, Nest3dSnapshot>, cfg: &ConfigView<'_, Nest3dConfig>, transient: &Nest3dTransient, interaction: Option<&semio_plugin::app::InteractionView<'_>>, peer_held: &[String], view: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    let selection = interaction.map_or(&[][..], |lane| lane.selection(DOMAIN).ids.as_slice());
    let hover = interaction.map_or_else(windows::layout::PointerHover::default, |lane| windows::layout::PointerHover {
        ids: &lane.hover(DOMAIN, "pointer").ids,
        source: lane.hover_source_window(DOMAIN, "pointer"),
    });
    let document = doc.snapshot;
    let revision = doc.render_operation().map(|operation| operation.canonical_base_revision);
    let run = dispatch_commands::preview_for_document(document, doc.original_tool_run(), revision);
    let both = body_key == windows::layout::BODY || body_key == windows::report::BODY && run.is_none();
    let parts = both || body_key == windows::parts::BODY;
    let targets = both || body_key == windows::containers::BODY;
    let children = (parts || targets).then(|| crate::viewer::nest3d::children::capture_for(document, &doc.children, parts, targets));
    render_body_with_hover(body_key, document, cfg.snapshot, transient, selection, peer_held, run, view, hover, children.as_ref(), revision)
}

impl ArtifactEditor for Nest3dEditor {
    fn command_live_parent_requirement(verb: &str) -> semio_plugin::app::LiveParentRequirement {
        use semio_plugin::app::LiveParentRequirement;
        if verb == "fill-remaining" { LiveParentRequirement::WhenActive(tools::nest::TOOL_ID) } else { LiveParentRequirement::None }
    }

    type Members = semio_s_artifact_stdio_semio_mesh_member::SemioMeshMember;
    type Snapshot = Nest3dSnapshot;
    type Mutation = Nest3dMutation;
    type Config = Nest3dConfig;
    type ConfigMutation = Nest3dConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = Nest3dPresence;
    type PresenceMutation = Nest3dPresenceMutation;
    type Transient = Nest3dTransient;
    type TransientMutation = Nest3dTransientMutation;
    type Command = Nest3dEditorCommand;

    const DIALECT: semio_framework_artifact_reference::Dialect = NEST_3D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = NEST3D_DOCUMENT_SCHEMA;

    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>, semio_framework_value::ValueError> {
        crate::examples::linked_mesh::genesis_child_pack(snapshot, slot, child_id)
    }

    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).map_err(|error| Fault::from(format!("nest 3d child projection failed: {error}")))
    }

    fn child_restore_projection_paid_demand() -> Option<semio_framework_value::RetirementDemand> {
        Some(semio_plugin::child_projection_paid_demand())
    }

    fn child_restore_row_scoped<'a>(snapshot: &'a Self::Snapshot, index: usize, frame: &mut semio_framework_composition_admission::ChildRestoreProjection<'a>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<Option<(&'static str, semio_framework_schema_composition::ChildRefFields<'a>)>>, semio_framework_value::ValueError> {
        semio_plugin::child_row_from_snapshot_scoped_paid(snapshot, index, frame, effect, progress)
    }

    fn child_restore_projection_paid<'a>(snapshot: &'a Self::Snapshot, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<Option<semio_framework_composition_admission::ChildRestoreProjection<'a>>, semio_framework_value::ValueError> {
        semio_plugin::child_projection_from_snapshot_paid(snapshot, effect, progress)
    }


    fn mounted_job_close_demands(_instance_id: u32, _body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(Default::default())
    }

    fn mounted_job_close_step(_instance_id: u32, _cx: &mut semio_framework_job::StepContext<'_>, _grant: semio_framework_value::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {
        Ok(semio_plugin::PluginLifecycleStep::Complete(Default::default()))
    }

    fn mounted_jobs_terminal_is_empty(_instance_id: u32) -> bool {
        true
    }

    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        static NOTICES: std::sync::LazyLock<Vec<(&str, LocalizedLabel)>> = std::sync::LazyLock::new(|| {
            [
                ("nest3d.part.unknown", "This part does not exist.", "Dieses Teil existiert nicht."),
                ("nest3d.container.unknown", "This container does not exist.", "Dieser Behälter existiert nicht."),
                ("nest3d.id.taken", "This id is already in use.", "Diese Id ist bereits vergeben."),
                ("nest3d.value.invalid", "This value is not valid.", "Dieser Wert ist ungültig."),
                ("nest3d.document.invalid", "The document does not allow this change.", "Das Dokument lässt diese Änderung nicht zu."),
                ("nest3d.rule.stale", "The search setting changed while you were editing.", "Die Sucheinstellung wurde während der Bearbeitung geändert."),
                ("nest3d.quantity.stale", "The quantity changed while you were editing.", "Die Anzahl wurde während der Bearbeitung geändert."),
                ("nest3d.dimension.stale", "The target dimension changed while you were editing.", "Das Behältermaß wurde während der Bearbeitung geändert."),
                ("nest3d.pin.preview-stale", "The solver preview changed. Try pinning again.", "Die Solver-Vorschau hat sich geändert. Bitte erneut fixieren."),
                ("nest3d.fill.refused", "The remaining copies could not be placed.", "Die übrigen Stücke konnten nicht platziert werden."),
                ("nest3d.import.refused", "The file could not be imported.", "Die Datei konnte nicht importiert werden."),
                ("nest3d.export.refused", "This export format is not available.", "Dieses Exportformat ist nicht verfügbar."),
                ("nest3d.example.unknown", "This example does not exist.", "Dieses Beispiel existiert nicht."),
                ("nest3d.window.missing", "Start nesting from a window.", "Die Verschachtelung aus einem Fenster starten."),
                ("nest3d.retained.route", "This action cannot run at this point. Try it again.", "Diese Aktion kann an dieser Stelle nicht laufen. Erneut versuchen."),
                ("nest3d.action.unknown", "This action is not known to the nesting editor.", "Diese Aktion kennt der Verschachtelungs-Editor nicht."),
            ]
            .into_iter()
            .map(|(code, en, de)| (code, LocalizedLabel::native(en, de)))
            .collect()
        });
        &NOTICES
    }

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        semio_s_artifact_nest_3d_run::document_store::source_demands()
    }

    fn build_document_store_owners(
        grant: semio_plugin::__value::retained_clone::RetainedCloneGrant,
    ) -> Option<Result<
        (store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress),
        store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>,
    >> {
        semio_s_artifact_nest_3d_run::document_store::owners(grant)
    }

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(presence::presence_retirement_factory())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(presence::presence_retirement_factory())
    }

    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        semio_s_artifact_nest_3d_run::document_store::disposer()
    }

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::bounded_config_store_disposer::<Self::Config, Self::ConfigMutation>())
    }

    fn build_draft_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(semio_plugin::no_draft_store_disposer())
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(presence::presence_store_disposer())
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::bounded_transient_store_disposer::<Self::Transient, Self::TransientMutation>())
    }

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }

    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(store::snapshot_clone_preparation::config_apply_preparation_factory::<Self::Config, Self::ConfigMutation>())
    }

    fn build_presence_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Presence, Self::PresenceMutation>>> {
        Some(semio_plugin::cold_transient_preparation_factory::<Self::Presence, Self::PresenceMutation>())
    }

    fn build_transient_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Transient, Self::TransientMutation>>> {
        Some(semio_plugin::cold_transient_preparation_factory::<Self::Transient, Self::TransientMutation>())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Transient>())
    }

    fn command_reads_child_content(verb: &str) -> bool {
        verb.starts_with("nudge-") || matches!(verb, "translateSelection" | "rotateSelection" | "place-waiting" | "fill-remaining" | "pin" | "pin-all" | "change-container" | "rotate-left" | "rotate-right" | "rotate-tip")
    }

    fn tool_run_child_input_key(tool_id: &str, snapshot: &Self::Snapshot) -> Option<[u8; 32]> {
        use crate::schema::snapshot::{ContainerShape3d, Shape3d};
        if tool_id != tools::nest::TOOL_ID && tool_id != tools::nest::FILL_TOOL_ID {
            return None;
        }
        let parts = snapshot.parts.iter().filter_map(|part| match &part.shape {
            Shape3d::MeshChild { child } => Some(("parts", part.id.as_str(), child)),
            _ => None,
        });
        let targets = snapshot.containers.iter().filter_map(|target| match &target.shape {
            ContainerShape3d::MeshChild { child, .. } => Some(("containers", target.id.as_str(), child)),
            _ => None,
        });
        let mut inputs = parts.chain(targets).peekable();
        inputs.peek()?;
        let mut hash = semio_framework_hash::Sha256::new();
        hash.update(b"semio.nest3d.linked-inputs.v1");
        for (slot, kind_id, child) in inputs {
            let dialect = &child.target.dialect;
            for field in [slot, kind_id, child.child_id.as_str(), child.target.artifact_id.as_str(), dialect.artifact_kind.as_str(), dialect.standard.as_str(), dialect.subset.as_str()] {
                hash.update(&(field.len() as u64).to_le_bytes());
                hash.update(field.as_bytes());
            }
        }
        Some(hash.finalize())
    }

    fn build_retargetable_tool_run_job(request: ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<Box<dyn semio_plugin::ToolRunRetargetableJob<Self::Config, Self::Snapshot, Self::Mutation>>>, Fault> {
        tools::nest::build_retargetable_tool_run_job(request)
    }

    fn build_tool_run_job(request: ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<semio_plugin::ToolRunJob>, Fault> {
        tools::nest::build_tool_run_job(request)
    }

    fn reference_birth() -> Option<fn() -> Result<Nest3dSnapshot, Fault>> {
        Some(|| Ok(crate::examples::mixed_carton_pallet::snapshot()))
    }

    fn command_id(command: &Self::Command) -> &'static str {
        nest3d_command_id(command)
    }

    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>) -> Result<protocol::InteractionTopology, semio_framework_value::ValueError> {
        Ok(panels::artifact::interaction_topology_with_reveal(doc.snapshot, &cfg.snapshot.target_reveal))
    }

    fn command_from_action(action: &str, args: &mut Option<DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        use Nest3dEditorCommand as C;
        if let Some(fault) = original_fault.take() {
            return Err(fault);
        }
        let args = args.as_ref();
        Ok(match action {
            "add-part" => C::AddPart { id: arg_string(args, "id"), label: arg_optional(args, "label"), width: arg_f64(args, "width", 100.0), depth: arg_f64(args, "depth", 100.0), height: arg_f64(args, "height", 100.0), quantity: arg_u64(args, "quantity", 1)?, mass: arg_f64(args, "mass", 1.0) },
            "add-container" => C::AddContainer { id: arg_string(args, "id"), label: arg_optional(args, "label"), width: arg_f64(args, "width", 1200.0), depth: arg_f64(args, "depth", 800.0), height: arg_f64(args, "height", 1500.0), quantity: arg_u64(args, "quantity", 1)?, cost: arg_f64(args, "cost", 0.0) },
            "delete-part" => C::DeletePart { id: arg_string(args, "id") },
            "delete-container" => C::DeleteContainer { id: arg_string(args, "id") },
            "change-part" => C::ChangePart { id: arg_string(args, "id"), field: arg_string(args, "field"), value: arg_string(args, "value"), expected_value: arg(args, "expectedValue").map(|_| arg_string(args, "expectedValue")) },
            "change-container" => C::ChangeContainer { id: arg_string(args, "id"), field: arg_string(args, "field"), value: arg_string(args, "value"), expected_value: arg(args, "expectedValue").map(|_| arg_string(args, "expectedValue")), expected_shape: arg(args, "expectedShape").map(|_| arg_string(args, "expectedShape")) },
            "add-obstacle" => C::AddObstacle { id: arg_string(args, "id"), value: arg_string(args, "value") },
            "change-obstacle" => C::ChangeObstacle { id: arg_string(args, "id"), obstacle: arg_string(args, "obstacle"), field: arg_string(args, "field"), value: arg_string(args, "value") },
            "delete-obstacle" => C::DeleteObstacle { id: arg_string(args, "id"), value: arg_string(args, "value") },
            "change-rules" => C::ChangeRules { field: arg_string(args, "field"), value: arg_string(args, "value"), expected_value: arg(args, "expectedValue").map(|_| arg_string(args, "expectedValue")) },
            "place-waiting" => C::PlaceWaiting { key: arg_string(args, "key"), value: arg_string(args, "value") },
            "move-placements" => C::MovePlacements { keys: arg_list(args, "keys"), dx: arg_f64(args, "dx", 0.0), dy: arg_f64(args, "dy", 0.0), dz: arg_f64(args, "dz", 0.0) },
            "translateSelection" => C::TranslateSelection { ids: arg_list(args, "ids"), dx: arg_f64(args, "dx", 0.0), dy: arg_f64(args, "dy", 0.0), dz: arg_f64(args, "dz", 0.0), phase: arg_optional(args, "phase"), reason: arg_optional(args, "reason") },
            "rotateSelection" => C::RotateSelection { ids: arg_list(args, "ids"), ax: arg_f64(args, "ax", 0.0), ay: arg_f64(args, "ay", 0.0), az: arg_f64(args, "az", 1.0), angle: arg_f64(args, "angle", 0.0), phase: arg_optional(args, "phase"), reason: arg_optional(args, "reason") },
            "nudge-left" => C::Nudge { direction: "left".into(), far: false },
            "nudge-left-far" => C::Nudge { direction: "left".into(), far: true },
            "nudge-right" => C::Nudge { direction: "right".into(), far: false },
            "nudge-right-far" => C::Nudge { direction: "right".into(), far: true },
            "nudge-back" => C::Nudge { direction: "back".into(), far: false },
            "nudge-back-far" => C::Nudge { direction: "back".into(), far: true },
            "nudge-front" => C::Nudge { direction: "front".into(), far: false },
            "nudge-front-far" => C::Nudge { direction: "front".into(), far: true },
            "nudge-up" => C::Nudge { direction: "up".into(), far: false },
            "nudge-up-far" => C::Nudge { direction: "up".into(), far: true },
            "nudge-down" => C::Nudge { direction: "down".into(), far: false },
            "nudge-down-far" => C::Nudge { direction: "down".into(), far: true },
            "rotate-placements" => C::RotatePlacements { keys: arg_list(args, "keys"), degrees: arg_f64(args, "degrees", 90.0), axis: arg_optional(args, "axis").unwrap_or_else(|| "z".into()) },
            "rotate-left" => C::RotateQuarter { turn: "left".into() },
            "rotate-right" => C::RotateQuarter { turn: "right".into() },
            "rotate-tip" => C::RotateQuarter { turn: "tip".into() },
            "mirror" => C::Mirror { keys: arg_list(args, "keys"), axis: arg_optional(args, "axis").unwrap_or_else(|| "x".into()) },
            "align-left" => C::Align { edge: "left".into() },
            "align-right" => C::Align { edge: "right".into() },
            "align-front" => C::Align { edge: "front".into() },
            "align-back" => C::Align { edge: "back".into() },
            "align-bottom" => C::Align { edge: "bottom".into() },
            "align-top" => C::Align { edge: "top".into() },
            "align-centre-x" => C::Align { edge: "centre-x".into() },
            "align-centre-y" => C::Align { edge: "centre-y".into() },
            "distribute-x" => C::Distribute { axis: "x".into() },
            "distribute-y" => C::Distribute { axis: "y".into() },
            "distribute-z" => C::Distribute { axis: "z".into() },
            "compact" => C::Compact { keys: arg_list(args, "keys") },
            "duplicate" => C::Duplicate { keys: arg_list(args, "keys") },
            "unplace" => C::Unplace { keys: arg_list(args, "keys") },
            "pin" => C::Pin { keys: arg_list(args, "keys") },
            "unpin" => C::Unpin { keys: arg_list(args, "keys") },
            "fill-remaining" => C::FillRemaining,
            "pin-all" => C::PinAll,
            "unpin-all" => C::UnpinAll,
            "clear-unpinned" => C::ClearUnpinned,
            "toggle-hold" => C::ToggleHold,
            "measure-selection" => C::MeasureSelection,
            "cancel-gesture" => C::CancelGesture,
            "nest-start" => C::NestStart,
            "select-next" => C::SelectStep { forward: true },
            "select-previous" => C::SelectStep { forward: false },
            "toggle-pin-on-drop" => C::ToggleSetting { setting: "pin-on-drop".into() },
            "toggle-snapping" => C::ToggleSetting { setting: "snapping".into() },
            "toggle-labels" => C::ToggleSetting { setting: "labels".into() },
            "tool-transform" => C::SetTool { tool: "transform".into() },
            "tool-measure" => C::SetTool { tool: "measure".into() },
            "measure" => C::Measure { ax: arg_f64(args, "ax", 0.0), ay: arg_f64(args, "ay", 0.0), az: arg_f64(args, "az", 0.0), bx: arg_f64(args, "bx", 0.0), by: arg_f64(args, "by", 0.0), bz: arg_f64(args, "bz", 0.0) },
            "setCamera" => C::SetCamera { position: arg_numbers(arg(args, "camera"), "position"), target: arg_numbers(arg(args, "camera"), "target") },
            "orbit-left" => C::Orbit { step: "left".into() },
            "orbit-right" => C::Orbit { step: "right".into() },
            "orbit-up" => C::Orbit { step: "up".into() },
            "orbit-down" => C::Orbit { step: "down".into() },
            "zoom-in" => C::Orbit { step: "in".into() },
            "zoom-out" => C::Orbit { step: "out".into() },
            "frame-all" => C::Orbit { step: "frame".into() },
            "section-x" => C::Section { step: "x".into() },
            "section-y" => C::Section { step: "y".into() },
            "section-z" => C::Section { step: "z".into() },
            "section-forward" => C::Section { step: "forward".into() },
            "section-back" => C::Section { step: "back".into() },
            "section-off" => C::Section { step: "off".into() },
            "load-step-next" => C::LoadStep { step: "next".into(), value: arg_u64(args, "value", 0)? },
            "load-step-previous" => C::LoadStep { step: "previous".into(), value: arg_u64(args, "value", 0)? },
            "load-step-all" => C::LoadStep { step: "all".into(), value: arg_u64(args, "value", 0)? },
            "set-waiting-page" => C::SetWaitingPage { value: arg_u64(args, "value", 1)? },
            "set-target-copy" => C::SetTargetCopy { id: arg_string(args, "id"), value: arg_u64(args, "value", 1)? },
            "set-load-step" => C::LoadStep { step: "set".into(), value: arg_u64(args, "value", 0)? },
            "import-document" => C::ImportDocument { format: arg_string(args, "format"), content: arg_string(args, "content"), id: arg_string(args, "id"), quantity: arg_u64(args, "quantity", 1)?, scale: arg_f64(args, "scale", 1.0) },
            "import-target" => C::ImportTarget { format: arg_string(args, "format"), content: arg_string(args, "content"), id: arg_string(args, "id"), quantity: arg_u64(args, "quantity", 1)?, scale: arg_f64(args, "scale", 1.0) },
            "export-document" => C::ExportDocument { format: arg_string(args, "format"), language: arg_string(args, "language") },
            "setActiveExample" => C::SetActiveExample { example_id: arg_string(args, "exampleId") },
            other => return Err(refusal("nest3d.action.unknown", format!("the nest3d editor has no action {other}"))),
        })
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(Nest3dRetainedCommandJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction: &mut semio_plugin::__job::OriginalConstructionAdmission, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !NEST_3D_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        let tool_id = nest3d_command_id(&original.command);
        if tool_id != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "nest3d command does not match its exact registered tool").into());
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, nest3d_command_id, NEST_3D_RETAINED_RAW_BYTES, 4_096, false, |_| Nest3dCommandWork::new(tool_id))
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Nest3dEditor>,
        owner_file: "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.nest.nest3d@1/*#editor",
        artifact_schema: "s.nest.nest3d",
        factory: "Nest3dRetainedCommandJobFactory",
        factory_type: Nest3dRetainedCommandJobFactory,
        contract: ToolExecutionContract::bounded_first_step(NEST_3D_RETAINED_RAW_BYTES, 4_096, 1, NEST_3D_RETAINED_OUTPUT_BYTES, 7_500),
        tools: ["add-part", "delete-part", "change-part", "add-container", "delete-container", "change-container", "add-obstacle", "change-obstacle", "delete-obstacle", "change-rules", "place-waiting", "move-placements", "translateSelection", "rotateSelection", "nudge-left", "nudge-left-far", "nudge-right", "nudge-right-far", "nudge-back", "nudge-back-far", "nudge-front", "nudge-front-far", "nudge-up", "nudge-up-far", "nudge-down", "nudge-down-far", "rotate-placements", "rotate-left", "rotate-right", "rotate-tip", "mirror", "align-left", "align-right", "align-front", "align-back", "align-bottom", "align-top", "align-centre-x", "align-centre-y", "distribute-x", "distribute-y", "distribute-z", "compact", "fill-remaining", "duplicate", "unplace", "pin", "unpin", "pin-all", "unpin-all", "clear-unpinned", "select-next", "select-previous", "toggle-pin-on-drop", "toggle-snapping", "toggle-labels", "tool-transform", "tool-measure", "toggle-hold", "measure", "measure-selection", "cancel-gesture", "setCamera", "orbit-left", "orbit-right", "orbit-up", "orbit-down", "zoom-in", "zoom-out", "frame-all", "section-x", "section-y", "section-z", "section-forward", "section-back", "section-off", "load-step-next", "load-step-previous", "load-step-all", "set-load-step", "set-waiting-page", "set-target-copy", "import-document", "import-target", "export-document", "setActiveExample", "nest-start"]
    }

    fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &semio_framework_2d_compute::EngineHandles,
    ) -> Result<Emit<Self::Mutation, Self::ConfigMutation>, Fault> {
        let transient = Nest3dTransient::default();
        let selection = interaction.selection(DOMAIN).ids.clone();
        let config = armed(cfg.snapshot, view_state.and_then(|view| view.active_tool_id.as_deref()));
        let original_run = doc.original_tool_run();
        let nest_run = tools::nest::active_kind(original_run.as_ref());
        let revision = doc.operation_optional().map(|operation| operation.canonical_base_revision);
        let preview = dispatch_commands::preview_for_action(doc.snapshot, command, &config, original_run, revision, view_state.map(|view| view.locale))?;
        let session = Session {
            document: doc.snapshot,
            children: Some(&doc.children),
            config: &config,
            transient: &transient,
            selection: &selection,
            window_id: view_state.and_then(|view| view.window_id.as_deref()),
            locale: view_state.map(|view| view.locale),
            preview_placed: tools::nest::preview_placed(original_run),
            preview_rows: preview.as_ref().and_then(tools::nest::Nest3dRunView::placement_preview),
            preview_run: preview.as_ref(),
            nest_run,
        };
        dispatch(command, &session).map(|outcome| outcome.emit)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        rendered(body_key, doc, cfg, &Nest3dTransient::default(), None, &[], view_state)
    }

    fn peer_overlay_fingerprint(peers: &semio_plugin::PresencePeersView<'_, Self::Presence>) -> u64 {
        peers.iter().flat_map(|(_, presence)| presence.held.iter()).fold(0, |hash, id| id.bytes().fold(hash, |hash: u64, byte| (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)))
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        rendered(body_key, doc, cfg, transient.snapshot, Some(interaction), &[], view_state).map(Some).map_err(Into::into)
    }

    fn render_with_peers(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        peers: &semio_plugin::PresencePeersView<'_, Self::Presence>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let peer_held: Vec<String> = peers.iter().flat_map(|(_, presence)| presence.held.clone()).collect();
        rendered(body_key, doc, cfg, transient.snapshot, Some(interaction), &peer_held, view_state).map(Some).map_err(Into::into)
    }
}


#[cfg(test)]
mod live_notice_tests {
    use super::*;

    #[test]
    fn search_budget_action_keeps_an_empty_edit_start_witness() {
        let mut args = Some(DslValue::Object(vec![("field".into(), DslValue::String("workLimit".into())), ("value".into(), DslValue::String("100".into())), ("expectedValue".into(), DslValue::String(String::new()))]));
        let command = Nest3dEditor::command_from_action("change-rules", &mut args, &mut None).unwrap();
        let Nest3dEditorCommand::ChangeRules { field, value, expected_value } = command else { panic!("rule command") };
        assert_eq!((field.as_str(), value.as_str(), expected_value.as_deref()), ("workLimit", "100", Some("")));
    }

    #[test]
    fn live_stock_and_preview_refusals_have_localized_notices() {
        let rows = [
            ("nest3d.rule.stale", "The search setting changed while you were editing.", "Die Sucheinstellung wurde während der Bearbeitung geändert."),
            ("nest3d.quantity.stale", "The quantity changed while you were editing.", "Die Anzahl wurde während der Bearbeitung geändert."),
            ("nest3d.dimension.stale", "The target dimension changed while you were editing.", "Das Behältermaß wurde während der Bearbeitung geändert."),
            ("nest3d.pin.preview-stale", "The solver preview changed. Try pinning again.", "Die Solver-Vorschau hat sich geändert. Bitte erneut fixieren."),
        ];
        for (code, en, de) in rows {
            let notice = Nest3dEditor::fault_notices().iter().find(|(key, _)| *key == code).expect("declared notice");
            assert_eq!(notice.1.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En), en);
            assert_eq!(notice.1.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::De), de);
        }
    }
}
