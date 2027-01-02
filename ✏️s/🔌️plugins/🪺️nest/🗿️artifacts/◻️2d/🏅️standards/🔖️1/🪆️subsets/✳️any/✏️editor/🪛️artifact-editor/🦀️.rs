//! 🪛️ The `ArtifactEditor` of `s.nest.nest2d`: its stores, its command bridge and its render.

use super::*;
use crate::scene::paint::Marks;
use semio_framework_value::DslValue;
use semio_plugin::{ArtifactEditor, ArtifactOwnedToolJobRequest, ArtifactToolFactoryRegistry, ArtifactView, ConfigView, DraftView, NoDraft, NoDraftMutation, ToolRunJobRequest};
use std::collections::BTreeSet;

/// ✏️ The editor.
#[derive(Default)]
pub struct Nest2dEditor;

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
        .or_else(|| value.as_str().and_then(|value| operations::fields::number(value).ok()))
        .ok_or_else(|| refusal("nest2d.value.invalid", "Enter a nonnegative whole number. / Geben Sie eine nichtnegative ganze Zahl ein."))
}

fn arg_bool(args: Option<&DslValue>, key: &str, fallback: bool) -> bool {
    match arg(args, key) {
        Some(DslValue::Bool(value)) => *value,
        Some(DslValue::String(text)) => text == "true",
        _ => fallback,
    }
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

fn keys(ids: &[String]) -> BTreeSet<Nest2dInstanceKey> {
    ids.iter().filter_map(|id| operations::parse_instance(id)).collect()
}

/// 🖼️ Every body of the editor, free of the framework's view bundle so a test can drive it.
#[allow(clippy::too_many_arguments)]
pub fn render_body(body_key: &str, document: &Nest2dSnapshot, config: &Nest2dConfig, transient: &Nest2dTransient, selection: &[String], peer_held: &[String], run: Option<tools::nest::Nest2dRunView>, view: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    render_body_with_hover(body_key, document, config, transient, selection, &[], peer_held, run, view, false, None)
}

#[allow(clippy::too_many_arguments)]
fn render_body_with_hover(body_key: &str, document: &Nest2dSnapshot, config: &Nest2dConfig, transient: &Nest2dTransient, selection: &[String], hovered: &[String], peer_held: &[String], run: Option<tools::nest::Nest2dRunView>, view: &semio_plugin::ViewModel, gesture_overlay: bool, base_revision: Option<[u8; 32]>) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    let held_projection = dispatch_commands::held_projection(document, transient);
    let stock_preview = match (transient.drag_from.as_slice(), transient.drag_to.as_slice()) {
        ([ax, ay], [bx, by]) => dispatch_commands::stock_resize(document, &transient.drag_keys, &transient.drag_linear_base, [*ax, *ay], [*bx, *by]),
        _ => None,
    };
    let mut held_projection = held_projection;
    if let (Some(projection), Some(preview)) = (&mut held_projection, &stock_preview) {
        for sheet in &mut projection.sheets {
            sheet.local = scene::bounds(&scene::stock_ring(&preview.stock[sheet.stock]));
        }
    }
    let document = stock_preview.as_ref().unwrap_or(document);
    let linear_frame = || dispatch_commands::linear_frame(document, run.as_ref().and_then(tools::nest::Nest2dRunView::linear_for_display));
    let locale = view.locale;
    let config = &armed(config, view.active_tool_id.as_deref());
    let preview_rows = run.as_ref().map_or(&[][..], tools::nest::Nest2dRunView::displayed_rows);
    let held_reservations = base_revision.and_then(|_| run.as_ref()).map_or_else(BTreeSet::new, |run| run.held_reservations_in_targets.iter().cloned().collect());
    let built = match body_key {
        windows::layout::BODY => {
            let linear_plan = match (document.rules.linear.as_ref(), transient.drag_from.as_slice(), transient.drag_to.as_slice()) {
                (Some(_), [ax, ay], [bx, by]) if !transient.drag_keys.is_empty() =>
                    operations::linear::linear_drag_preview(document, &transient.drag_keys, &transient.drag_linear_base, &transient.drag_linear_distances, [*ax, *ay], [*bx, *by]),
                _ => None,
            };
            let staged = dispatch_commands::staged_tolerance(&transient.drag_linear_distances).is_some();
            let linear = linear_frame();
            let hover_geometry = base_revision.map(|base| {
                if held_reservations.is_empty() { return hover_geometry::revision(base, config, selection, preview_rows, linear.as_deref()); }
                let displayed = scene::preview_placements(document, preview_rows, &BTreeSet::new(), &held_reservations);
                hover_geometry::revision(base, config, selection, &displayed, linear.as_deref())
            });
            let marks = Marks {
                hover_geometry,
                linear_staged: staged.then(|| transient.drag_keys.first().cloned()).flatten(),
                linear_staged_origin: match transient.drag_from.as_slice() { [x, y] if staged => Some([*x, *y]), _ => None },
                selected: keys(selection),
                hovered: hovered.iter().cloned().collect(),
                selected_ids: selection.iter().cloned().collect(),
                outline_draft: match (transient.drag_from.as_slice(), transient.drag_to.as_slice()) {
                    ([ax, ay], [bx, by]) => operations::stock::outline_drag(&transient.drag_keys, &transient.drag_linear_base, [*ax, *ay])
                        .and_then(|drag| drag.preview(document, [*bx, *by])),
                    _ => None,
                },
                held: keys(&transient.drag_keys),
                peer_held: keys(peer_held),
                drag: if gesture_overlay && !staged { None } else { transient.drag_delta() },
                preview: run.as_ref().map_or_else(Vec::new, |run| run.displayed_rows().to_vec()),
                held_reservations: held_reservations.clone(),
                linear,
                linear_plan: linear_plan.as_ref(),
                preview_faulty: run.as_ref().filter(|run| !run.live.is_empty()).map(|run| run.overlapping.iter().chain(run.conflicts.iter().flat_map(|conflict| conflict.instances.iter())).cloned().collect()).unwrap_or_default(),
                projection: held_projection,
                measure: transient.measure.chunks_exact(2).map(|pair| [pair[0], pair[1]]).collect(),
                labels: config.show_labels,
                handle: ![tools::measure::TOOL_ID, tools::add_part::TOOL_ID, tools::add_stock::TOOL_ID, tools::pin::TOOL_ID].contains(&config.active_tool.as_str())
                    && (document.rules.linear.is_none() || config.active_tool == tools::transform::TOOL_ID),
                turned: if gesture_overlay { Vec::new() } else { transient.turning().map_or_else(Vec::new, |(pivot, from, to)| {
                    let rows = operations::targets(document, &transient.drag_keys);
                    operations::turn_grabbed(document, &rows, scene::turn_degrees(pivot, from, to), config.snapping).1
                }) },
                drop: match transient.drop.as_slice() {
                    [x, y] => Some([*x, *y]),
                    _ => None,
                },
            };
            windows::layout::render(document, config, &marks, locale)
        }
        windows::parts::BODY => windows::parts::render_live(document, preview_rows, selection, locale),
        windows::stock::BODY => windows::stock::render_live(document, preview_rows, locale),
        windows::report::BODY => windows::report::render_live(document, run.as_ref(), locale),
        panels::artifact::BODY => {
            panels::artifact::render_live(&scene::with_preview_reserved(document, preview_rows, &BTreeSet::new(), &held_reservations), view, linear_frame().as_deref())
        },
        panels::inspection::BODY => panels::inspection::render_live(&dispatch_commands::displayed_document(document, run.as_ref().map_or(&[][..], tools::nest::Nest2dRunView::displayed_rows)), selection, view, linear_frame().as_deref()),
        _ => return semio_plugin::built_text_to_component_tree(semio_ui_locale::Label::data(semio_plugin::surface_name(locale, "Unknown view", "Unbekannte Ansicht"))),
    };
    built.map(semio_plugin::built_to_component_tree)
}

fn rendered(body_key: &str, doc: &ArtifactView<'_, Nest2dSnapshot>, cfg: &ConfigView<'_, Nest2dConfig>, transient: &Nest2dTransient, selection: &[String], hovered: &[String], peer_held: &[String], view: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    let revision = doc.render_operation().map(|operation| operation.canonical_base_revision);
    let run = tools::nest::run_view_for_revision(doc.original_tool_run(), revision);
    render_body_with_hover(body_key, doc.snapshot, cfg.snapshot, transient, selection, hovered, peer_held, run, view, true, revision)
}

impl ArtifactEditor for Nest2dEditor {
    fn command_live_parent_requirement(verb: &str) -> semio_plugin::app::LiveParentRequirement {
        use semio_plugin::app::LiveParentRequirement;
        if verb == "fill-remaining" { LiveParentRequirement::WhenActive(tools::nest::TOOL_ID) } else { LiveParentRequirement::None }
    }

    type Snapshot = Nest2dSnapshot;
    type Mutation = Nest2dMutation;
    type Config = Nest2dConfig;
    type ConfigMutation = Nest2dConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = Nest2dPresence;
    type PresenceMutation = Nest2dPresenceMutation;
    type Transient = Nest2dTransient;
    type TransientMutation = Nest2dTransientMutation;
    type Command = Nest2dEditorCommand;

    const DIALECT: semio_framework_artifact_reference::Dialect = NEST_2D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = NEST_2D_DOCUMENT_SCHEMA;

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
                ("nest2d.part.unknown", "This part does not exist.", "Dieses Teil existiert nicht."),
                ("nest2d.stock.unknown", "This stock piece does not exist.", "Dieses Materialstück existiert nicht."),
                ("nest2d.id.taken", "This id is already in use.", "Diese Id ist bereits vergeben."),
                ("nest2d.value.invalid", "This value is not valid.", "Dieser Wert ist ungültig."),
                ("nest2d.document.invalid", "The document does not allow this change.", "Das Dokument lässt diese Änderung nicht zu."),
                ("nest2d.fill.refused", "The remaining copies could not be placed.", "Die übrigen Stücke konnten nicht platziert werden."),
                ("nest2d.fill.sheet-already-running", "Sheet fill is already running.", "Das Füllen des Materials läuft bereits."),
                ("nest2d.import.refused", "The file could not be imported.", "Die Datei konnte nicht importiert werden."),
                ("nest2d.export.refused", "This export format is not available.", "Dieses Exportformat ist nicht verfügbar."),
                ("nest2d.example.unknown", "This example does not exist.", "Dieses Beispiel existiert nicht."),
                ("nest2d.window.missing", "Start nesting from a window.", "Die Verschachtelung aus einem Fenster starten."),
                ("nest2d.retained.route", "This action cannot run at this point. Try it again.", "Diese Aktion kann an dieser Stelle nicht laufen. Erneut versuchen."),
                ("nest2d.action.unknown", "This action is not known to the nesting editor.", "Diese Aktion kennt der Verschachtelungs-Editor nicht."),
            ]
            .into_iter()
            .map(|(code, en, de)| (code, LocalizedLabel::native(en, de)))
            .collect()
        });
        &NOTICES
    }

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        crate::document_store::owners_source_demands()
    }

    fn build_document_store_owners(
        grant: semio_plugin::__value::retained_clone::RetainedCloneGrant,
    ) -> Option<Result<
        (store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress),
        store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>,
    >> {
        crate::document_store::build_owners(grant)
    }

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(presence::presence_retirement_factory())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(presence::presence_retirement_factory())
    }

    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        crate::document_store::build_disposer()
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

    fn build_retargetable_tool_run_job(request: ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<Box<tools::nest::RunJob>>, Fault> {
        tools::nest::build_retargetable_tool_run_job(request)
    }

    fn build_tool_run_job(request: ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<semio_plugin::ToolRunJob>, Fault> {
        tools::nest::build_tool_run_job(request)
    }

    fn reference_birth() -> Option<fn() -> Result<Nest2dSnapshot, Fault>> {
        Some(|| Ok(crate::examples::cabinet_panels::document()))
    }

    fn command_id(command: &Self::Command) -> &'static str {
        nest2d_command_id(command)
    }

    fn interaction_live_ids(doc: &ArtifactView<'_, Self::Snapshot>, domain_id: &str, ids: &[String]) -> Option<Vec<String>> {
        (domain_id == DOMAIN).then(|| panels::artifact::live_outline_targets(doc.snapshot, ids)).flatten()
    }

    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<protocol::InteractionTopology, semio_framework_value::ValueError> {
        let revision = doc.render_operation().map(|operation| operation.canonical_base_revision);
        let run = tools::nest::run_view_for_revision(doc.original_tool_run(), revision);
        let preview = run.as_ref().map_or(&[][..], tools::nest::Nest2dRunView::displayed_rows);
        let empty = BTreeSet::new();
        let held = revision.and_then(|_| run.as_ref()).map_or_else(BTreeSet::new, |run| run.held_reservations_in_targets.iter().cloned().collect());
        let displayed = scene::preview_placements(doc.snapshot, preview, &empty, &held);
        Ok(panels::artifact::interaction_topology_with_placements(doc.snapshot, &displayed))
    }

    fn command_from_action(action: &str, args: &mut Option<DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        use Nest2dEditorCommand as C;
        if let Some(fault) = original_fault.take() {
            return Err(fault);
        }
        let args = args.as_ref();
        let expected = |guarded| -> Result<Option<String>, Fault> {
            match (guarded, arg(args, "expectedValue")) {
                (_, None) => Ok(None),
                (true, Some(DslValue::String(value))) => Ok(Some(value.clone())),
                _ => Err(refusal("nest2d.document.invalid", "Invalid edit-start value. / Ungültiger Ausgangswert der Bearbeitung.")),
            }
        };
        let edit_target = |witnessed| {
            let id = arg_string(args, "id");
            if witnessed && id.trim().is_empty() {
                return Err(refusal("nest2d.document.invalid", "Missing edit target. / Bearbeitungsziel fehlt."));
            }
            Ok(id)
        };
        Ok(match action {
            "add-part" => C::AddPart { id: arg_string(args, "id"), label: arg_optional(args, "label"), width: arg_f64(args, "width", 100.0), height: arg_f64(args, "height", 100.0), quantity: arg_u64(args, "quantity", 1)? },
            "delete-part" => C::DeletePart { id: arg_string(args, "id") },
            "change-part" => {
                let field = arg_string(args, "field");
                let expected_value = expected(field == "quantity")?;
                C::ChangePart { id: edit_target(expected_value.is_some())?, field, value: arg_string(args, "value"), expected_value }
            }
            "add-stock" => C::AddStock { id: arg_string(args, "id"), label: arg_optional(args, "label"), width: arg_f64(args, "width", 1000.0), height: arg_f64(args, "height", 500.0), quantity: arg_u64(args, "quantity", 1)?, cost: arg_f64(args, "cost", 0.0) },
            "delete-stock" => C::DeleteStock { id: arg_string(args, "id") },
            "change-stock" => {
                let field = arg_string(args, "field");
                let expected_value = expected(matches!(field.as_str(), "quantity" | "width" | "height"))?;
                C::ChangeStock { id: edit_target(expected_value.is_some())?, field, value: arg_string(args, "value"), expected_value }
            }
            "change-rules" => {
                let field = arg_string(args, "field");
                let expected_value = expected(operations::fields::retains_rule_draft(&field))?;
                C::ChangeRules { field, value: arg_string(args, "value"), expected_value }
            }
            "place-part" => {
                let coordinate = |key| arg_optional(args, key).filter(|value| !value.trim().is_empty());
                C::PlacePart { id: arg_string(args, "id"), stock: arg_string(args, "stock"), sheet: arg_string(args, "sheet"), copy: coordinate("copy"), x: coordinate("x"), y: coordinate("y") }
            }
            "move-placements" => C::MovePlacements { keys: arg_list(args, "keys"), dx: arg_f64(args, "dx", 0.0), dy: arg_f64(args, "dy", 0.0) },
            "nudge-left" => C::Nudge { direction: "left".into(), far: false },
            "nudge-left-far" => C::Nudge { direction: "left".into(), far: true },
            "nudge-right" => C::Nudge { direction: "right".into(), far: false },
            "nudge-right-far" => C::Nudge { direction: "right".into(), far: true },
            "nudge-up" => C::Nudge { direction: "up".into(), far: false },
            "nudge-up-far" => C::Nudge { direction: "up".into(), far: true },
            "nudge-down" => C::Nudge { direction: "down".into(), far: false },
            "nudge-down-far" => C::Nudge { direction: "down".into(), far: true },
            "rotate-placements" => C::RotatePlacements { keys: arg_list(args, "keys"), degrees: arg_f64(args, "degrees", 90.0) },
            "rotate-left" => C::RotateQuarter { clockwise: false },
            "rotate-right" => C::RotateQuarter { clockwise: true },
            "mirror" => C::Mirror { keys: arg_list(args, "keys") },
            "align-left" => C::Align { edge: "left".into() },
            "align-right" => C::Align { edge: "right".into() },
            "align-top" => C::Align { edge: "top".into() },
            "align-bottom" => C::Align { edge: "bottom".into() },
            "align-centre-x" => C::Align { edge: "centre-x".into() },
            "align-centre-y" => C::Align { edge: "centre-y".into() },
            "distribute-horizontal" => C::Distribute { horizontal: true },
            "distribute-vertical" => C::Distribute { horizontal: false },
            "compact" => C::Compact { keys: arg_list(args, "keys") },
            "fill-remaining" => C::FillRemaining,
            "duplicate" => C::Duplicate { keys: arg_list(args, "keys") },
            "unplace" => C::Unplace { keys: arg_list(args, "keys") },
            "pin" => C::Pin { keys: arg_list(args, "keys") },
            "unpin" => C::Unpin { keys: arg_list(args, "keys") },
            "pin-all" => C::PinAll,
            "unpin-all" => C::UnpinAll,
            "clear-unpinned" => C::ClearUnpinned,
            "select-next" => C::SelectStep { forward: true },
            "select-previous" => C::SelectStep { forward: false },
            "toggle-pin-on-drop" => C::ToggleSetting { setting: "pin-on-drop".into() },
            "toggle-snapping" => C::ToggleSetting { setting: "snapping".into() },
            "toggle-labels" => C::ToggleSetting { setting: "labels".into() },
            "tool-transform" => C::SetTool { tool: "transform".into() },
            "tool-measure" => C::SetTool { tool: "measure".into() },
            "measure" => C::Measure { ax: arg_f64(args, "ax", 0.0), ay: arg_f64(args, "ay", 0.0), bx: arg_f64(args, "bx", 0.0), by: arg_f64(args, "by", 0.0) },
            "cancel-gesture" => C::CancelGesture,
            "canvasPointerDown" => C::CanvasPointerDown { x: arg_f64(args, "worldX", 0.0), y: arg_f64(args, "worldY", 0.0), shift: arg_bool(args, "shift", false), command: arg_bool(args, "ctrl", false) || arg_bool(args, "meta", false) },
            "canvasPointerLeave" => C::CanvasPointerLeave,
            "canvasPointerMove" => C::CanvasPointerMove { x: arg_f64(args, "worldX", 0.0), y: arg_f64(args, "worldY", 0.0) },
            "canvasPointerUp" => C::CanvasPointerUp { x: arg_f64(args, "worldX", 0.0), y: arg_f64(args, "worldY", 0.0), cancelled: arg_bool(args, "cancelled", false) },
            "setCamera" => {
                let camera = arg(args, "camera");
                C::ChangeCamera { x: arg_f64(camera, "x", 0.0), y: arg_f64(camera, "y", 0.0), zoom: arg_f64(camera, "zoom", 1.0) }
            }
            "import-document" => C::ImportDocument { format: exchange::format_of(&arg_string(args, "format"), &arg_string(args, "name")), content: arg_optional(args, "payload").unwrap_or_else(|| arg_string(args, "content")) },
            "request-import" => C::RequestImport { format: arg_string(args, "format") },
            "canvasDragOver" => C::CanvasDragOver { x: arg_f64(args, "x", 0.0), y: arg_f64(args, "y", 0.0), width: arg_f64(args, "width", 0.0), height: arg_f64(args, "height", 0.0) },
            "canvasDragLeave" => C::CanvasDragLeave,
            "canvasDrop" => C::CanvasDrop { x: arg_f64(args, "x", 0.0), y: arg_f64(args, "y", 0.0), width: arg_f64(args, "width", 0.0), height: arg_f64(args, "height", 0.0), data: arg_string(args, "dragData") },
            "export-document" => C::ExportDocument { format: arg_string(args, "format") },
            "export-report" => C::ExportReport { format: arg_string(args, "format"), language: arg_string(args, "language") },
            "setActiveExample" => C::SetActiveExample { example_id: arg_string(args, "exampleId") },
            "nest-start" => C::NestStart,
            other => return Err(refusal("nest2d.action.unknown", format!("the nest2d editor has no action {other}"))),
        })
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(Nest2dRetainedCommandJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction: &mut semio_plugin::__job::OriginalConstructionAdmission, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !NEST_2D_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        let tool_id = nest2d_command_id(&original.command);
        if tool_id != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "nest2d command does not match its exact registered tool").into());
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, nest2d_command_id, NEST_2D_RETAINED_RAW_BYTES, 4_096, false, |_| Nest2dCommandWork::new(tool_id))
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Nest2dEditor>,
        owner_file: "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.nest.nest2d@1/*#editor",
        artifact_schema: "s.nest.nest2d",
        factory: "Nest2dRetainedCommandJobFactory",
        factory_type: Nest2dRetainedCommandJobFactory,
        contract: ToolExecutionContract::bounded_first_step(NEST_2D_RETAINED_RAW_BYTES, 4_096, 1, NEST_2D_RETAINED_OUTPUT_BYTES, 7_500),
        tools: ["add-part", "delete-part", "change-part", "add-stock", "delete-stock", "change-stock", "change-rules", "place-part", "move-placements", "nudge-left", "nudge-left-far", "nudge-right", "nudge-right-far", "nudge-up", "nudge-up-far", "nudge-down", "nudge-down-far", "rotate-placements", "rotate-left", "rotate-right", "mirror", "align-left", "align-right", "align-top", "align-bottom", "align-centre-x", "align-centre-y", "distribute-horizontal", "distribute-vertical", "compact", "fill-remaining", "duplicate", "unplace", "pin", "unpin", "pin-all", "unpin-all", "clear-unpinned", "select-next", "select-previous", "toggle-pin-on-drop", "toggle-snapping", "toggle-labels", "tool-transform", "tool-measure", "measure", "cancel-gesture", "canvasPointerDown", "canvasPointerMove", "canvasPointerLeave", "canvasPointerUp", "setCamera", "canvasDragOver", "canvasDragLeave", "canvasDrop", "request-import", "import-document", "export-document", "export-report", "setActiveExample", "nest-start"]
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
        let transient = Nest2dTransient::default();
        let selection = interaction.selection(DOMAIN).ids.clone();
        let config = armed(cfg.snapshot, view_state.and_then(|view| view.active_tool_id.as_deref()));
        let revision = doc.operation_optional().map(|operation| operation.canonical_base_revision);
        let original_run = doc.original_tool_run();
        let nest_run = tools::nest::active_kind(original_run.as_ref());
        let run = if super::command_enum::reads_solver_preview(command, doc.snapshot.rules.linear.is_some(), nest_run) {
            tools::nest::run_view_for_revision(original_run, revision)
        } else {
            None
        };
        let preview = run.as_ref().map_or(&[][..], |run| {
            if matches!(command, Nest2dEditorCommand::FillRemaining) {
                revision.map_or(&[][..], |_| run.best.as_slice())
            } else {
                run.displayed_rows()
            }
        });
        let session = Session { document: doc.snapshot, config: &config, transient: &transient, selection: &selection, preview, held_reservations: revision.and_then(|_| run.as_ref()).map_or(&[][..], |run| run.held_reservations_in_targets.as_slice()), linear: run.as_ref().and_then(|run| dispatch_commands::linear_command_preview(run, command)), linear_provisional: run.as_ref().is_some_and(|run| run.linear_provisional), nest_run, window_id: view_state.and_then(|view| view.window_id.as_deref()), locale: view_state.map(|view| view.locale) };
        dispatch(command, &session).map(|outcome| outcome.emit)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        rendered(body_key, doc, cfg, &Nest2dTransient::default(), &[], &[], &[], view_state)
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
        rendered(body_key, doc, cfg, transient.snapshot, &interaction.selection(DOMAIN).ids, &interaction.hover(DOMAIN, "pointer").ids, &[], view_state).map(Some).map_err(Into::into)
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
        rendered(body_key, doc, cfg, transient.snapshot, &interaction.selection(DOMAIN).ids, &interaction.hover(DOMAIN, "pointer").ids, &peer_held, view_state).map(Some).map_err(Into::into)
    }
}


#[cfg(test)]
mod sheet_fill_notice_tests {
    use super::*;

    #[test]
    fn repeated_sheet_fill_has_declared_localized_notice() {
        let notice = Nest2dEditor::fault_notices().iter().find(|(code, _)| *code == "nest2d.fill.sheet-already-running").expect("sheet fill notice");
        assert_eq!(notice.1.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En), "Sheet fill is already running.");
        assert_eq!(notice.1.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::De), "Das Füllen des Materials läuft bereits.");
    }
}
