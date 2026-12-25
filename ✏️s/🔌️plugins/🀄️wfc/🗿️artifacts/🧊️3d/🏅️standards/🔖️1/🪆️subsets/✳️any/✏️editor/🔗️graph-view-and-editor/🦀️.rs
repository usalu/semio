//! 🔗️ Graph view and artifact editor of the WFC 3D editor: the slot graph view, the editor type with its `ArtifactEditor` implementation, command emission and the body renderer. See [`super`].

use super::*;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️GraphView
/// 🕸️ The `wfc-graph` window's whole view of this document — the projection lives HERE, not in the
/// window, which is what lets `wfc2d` and `wfc3d` share one window file byte for byte. The canvas is
/// a plan that draws height upwards (`y - z`), so that stacked slots stand above each other instead of
/// hiding each other; a drag moves a slot in the plan and keeps its height.
pub struct Wfc3dGraphView<'a>(pub &'a Wfc3dSnapshot);

impl graph::SlotGraphView for Wfc3dGraphView<'_> {
    fn graph_slots(&self) -> Vec<graph::GraphSlotView> {
        self.0
            .slots
            .iter()
            .map(|slot| graph::GraphSlotView {
                id: slot.id.clone(),
                x: slot.x * WFC_3D_GRAPH_UNIT,
                y: (slot.y - slot.z) * WFC_3D_GRAPH_UNIT,
                width: slot.width * WFC_3D_GRAPH_UNIT,
                height: slot.height * WFC_3D_GRAPH_UNIT,
                pinned_tile_id: slot.pinned_tile_id.clone(),
            })
            .collect()
    }
    fn graph_edges(&self) -> Vec<graph::GraphEdgeView> {
        self.0.edges.iter().map(|edge| graph::GraphEdgeView { id: edge.id.clone(), from_slot_id: edge.from_slot_id.clone(), to_slot_id: edge.to_slot_id.clone(), relation: edge.relation.clone() }).collect()
    }
}
//#endregion 🔖️GraphView

//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct Wfc3dEditor;

impl ArtifactEditor for Wfc3dEditor {
    /// 🚪️ A closing instance still owes the release of its run records.
    fn mounted_jobs_terminal_is_empty(instance_id: u32) -> bool {
        !crate::editor::wfc3d::modes::edit::tools::fill::problem::holds_instance(instance_id)
    }

    fn mounted_job_close_step(instance_id: u32, _cx: &mut semio_framework_job::StepContext<'_>, _grant: semio_framework_value::RetainedCloneGrant) -> Result<semio_plugin::PluginLifecycleStep, semio_plugin::PluginLifecycleFailure> {
        crate::editor::wfc3d::modes::edit::tools::fill::problem::release_instance(instance_id);
        Ok(semio_plugin::PluginLifecycleStep::Complete(Default::default()))
    }

    /// 📢️ The localized notices of this editor's user-reachable refusals (design §20.12).
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        use semio_ui_locale::LocalizedLabel;
        static NOTICES: std::sync::LazyLock<Vec<(&str, LocalizedLabel)>> = std::sync::LazyLock::new(|| {
            let mut notices = vec![
            ("wfc3d.tile.unknown-pin", LocalizedLabel::native("This pin does not exist.", "Diese angeheftete Kachel existiert nicht.")),
            ("wfc3d.example.unknown", LocalizedLabel::native("This example does not exist.", "Dieses Beispiel existiert nicht.")),
            ("wfc3d.action.unknown", LocalizedLabel::native("This action is not known.", "Diese Aktion ist unbekannt.")),
            ("wfc3d.args.missing", LocalizedLabel::native("A required argument is missing.", "Ein erforderliches Argument fehlt.")),
            ("wfc3d.solver.invalid", LocalizedLabel::native("These solver settings are not valid: the attempts must be at least 1, a restart needs a base of at least 1 and a geometric restart a factor above 1.", "Diese Solver-Einstellungen sind ungültig: es braucht mindestens 1 Versuch, ein Neustart eine Basis von mindestens 1 und ein geometrischer Neustart einen Faktor über 1.")),
            ("wfc3d.args.invalid", LocalizedLabel::native("An argument has an invalid value.", "Ein Argument hat einen ungültigen Wert.")),
            ("wfc3d.slot.unknown", LocalizedLabel::native("{count} named slot(s) are not in this document. Select again.", "{count} benannte Slot(s) sind nicht in diesem Dokument. Erneut auswählen.")),
            ("wfc3d.slot.tile-excluded", LocalizedLabel::native("{count} slot(s) do not allow this tile. Change or lift the restriction first.", "{count} Slot(s) erlauben diese Kachel nicht. Zuerst die Einschränkung ändern oder aufheben.")),
            ("wfc3d.selection.empty", LocalizedLabel::native("Select at least one slot first.", "Wählen Sie zuerst mindestens einen Slot aus.")),
            ("wfc3d.preview.nothing-shown", LocalizedLabel::native("There is nothing to keep yet: solve first.", "Es gibt noch nichts zu übernehmen: zuerst lösen.")),
            ("wfc3d.preview.stale", LocalizedLabel::native("The document changed after this solve. Solve again, then keep the result.", "Das Dokument wurde nach dieser Lösung geändert. Erneut lösen und das Ergebnis dann übernehmen.")),
            ("wfc3d.run.closing", LocalizedLabel::native("The cancelled run is still closing. Try again in a moment.", "Der abgebrochene Lauf wird noch beendet. In einem Moment erneut versuchen.")),
            ("wfc3d.window.required", LocalizedLabel::native("Open a window of this document to run the solver.", "Öffnen Sie ein Fenster dieses Dokuments, um den Löser zu starten.")),
            ("wfc3d.retained.route", LocalizedLabel::native("This action cannot run now. Try again.", "Diese Aktion kann gerade nicht ausgeführt werden. Versuchen Sie es erneut.")),
            ("wfc3d.node-graph.row", LocalizedLabel::native("The graph view cannot make this change.", "Die Graphansicht kann diese Änderung nicht vornehmen.")),
            ("wfc3d.retained.extent", LocalizedLabel::native("The document is too large for this action.", "Das Dokument ist für diese Aktion zu groß.")),
            ];
            notices.extend(semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::io::exchange::REFUSALS.iter().map(|(code, en, de)| (*code, LocalizedLabel::native(*en, *de))));
            notices.extend(crate::editor::wfc3d::modes::edit::tools::fill::WFC_3D_REFUSALS.iter().map(|refusal| (refusal.notice, refusal.label())));
            notices
        });
        &*NOTICES
    }

    type Snapshot = Wfc3dSnapshot;
    type Mutation = Wfc3dMutation;
    type Config = Wfc3dConfig;
    type ConfigMutation = Wfc3dConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = Wfc3dTransient;
    type TransientMutation = Wfc3dTransientMutation;
    type Command = Wfc3dEditorCommand;

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    fn build_document_store_owners(
        grant: semio_plugin::__value::retained_clone::RetainedCloneGrant,
    ) -> Option<Result<
        (store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress),
        store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>,
    >> {
        Some(semio_plugin::cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant).map(|(mut owners, progress)| {
            owners.operation_wire = owners.operation_wire.with_original_target(|operation| Some(operation)).with_original_receiving();
            (owners, progress)
        }))
    }

    const DIALECT: Dialect = WFC3D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = WFC3D_DOCUMENT_SCHEMA;

    /// 👥️🫧️ The close ladder retires the presence and transient ROOTS through installed factories and
    /// refuses to teardown without them; this editor carries no presence at all, so the `No*` factories
    /// are its exact terminal.
    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_local_root_retirement_factory())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_peer_retirement_factory())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Transient>())
    }

    /// 🗃️ The bounded retirement catalog every store lane is released THROUGH: a store built without
    /// owners answers `artifact store has no owner-supplied bounded disposer` the moment the close
    /// ladder reaches it, so the owners and the disposer below are one declaration in two halves.



    /// ♻️ The instance close ladder walks one owned store lane per stage and faults the whole close
    /// with `interactive-job.close-owned-disposer-missing` the moment a lane answers `None`, so an
    /// editor must declare how EVERY store it types is released, not only the ones it edits.
    fn build_document_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(semio_plugin::bounded_document_store_disposer::<Self::Snapshot, Self::Mutation>())
    }

    fn build_config_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(semio_plugin::bounded_config_store_disposer::<Self::Config, Self::ConfigMutation>())
    }

    fn build_draft_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(semio_plugin::no_draft_store_disposer())
    }

    fn build_presence_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(semio_plugin::no_presence_store_disposer())
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::bounded_transient_store_disposer::<Self::Transient, Self::TransientMutation>())
    }

    fn build_transient_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Transient, Self::TransientMutation>>> {
        Some(semio_plugin::bounded_transient_preparation_factory::<Self::Transient, Self::TransientMutation>())
    }

    /// 📬️ The document lane's one-item retained preparation. Without one, EVERY route declaring
    /// `ArtifactToolPublicationLane::Artifact` is registered with an unsupported publication contract
    /// and stays dispatch-dead however it is classified.
    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }

    /// 📬️ The same, for the pane config the camera and armed-tile verbs publish into.
    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(store::snapshot_clone_preparation::config_apply_preparation_factory::<Self::Config, Self::ConfigMutation>())
    }

    fn reference_birth()->Option<fn()->Result<Wfc3dSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::examples::two_room_corridor::snapshot())
    })}

    fn command_id(command: &Self::Command) -> &'static str {
        wfc3d_command_id(command)
    }

    /// 🕹️ The `slot` domain's addressable ids — the framework validates every selection write against
    /// this, so a node the canvas picks is only ever selectable while the document still declares it.
    /// Flat: adjacency is a peer relation, never a parent one.
    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<protocol::InteractionTopology, semio_framework_value::ValueError> {
 Ok((||{
        artifact_panel::interaction_topology(doc.snapshot)
    
})())
}

    fn register_tool_job_factories(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(Wfc3dRetainedCommandJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<semio_plugin::app::ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !WFC_3D_RETAINED_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        let tool_id = wfc3d_command_id(&original.command);
        if tool_id != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "WFC 3D command does not match its exact registered tool").into());
        }
        if wfc3d_retained_extent(&original.command).is_none() {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "WFC 3D bounded route exceeded its declared work extent").into());
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, wfc3d_command_id, WFC_3D_RETAINED_RAW_BYTES, WFC_3D_RETAINED_WORK_ITEMS, false, |request| Wfc3dCommandWork::new(tool_id))
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Wfc3dEditor>,
        owner_file: "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.wfc.wfc3d@1/*#editor",
        artifact_schema: "s.wfc.wfc3d",
        factory: "Wfc3dRetainedCommandJobFactory",
        factory_type: Wfc3dRetainedCommandJobFactory,
        contract: semio_framework::ToolExecutionContract::bounded_first_step(WFC_3D_RETAINED_RAW_BYTES, WFC_3D_RETAINED_WORK_ITEMS, 1, WFC_3D_RETAINED_OUTPUT_BYTES, 7_500),
        tools: [
            "change-seed", "create-slot", "delete-slot", "move-slot", "resize-slot", "connect-slots", "disconnect-slots", "pin-slot", "unpin-slot",
            "create-tile", "delete-tile", "change-tile-weight", "change-tile-label", "change-tile-media", "create-rule", "change-rule", "delete-rule", "change-edge", "change-solver",
            "change-camera", "change-orbit", "setCamera", "change-active-tile", "solve", "pin-slots", "restrict-slots", "release-slots", "keep-preview", "collapse-selected-slots", "select-neighbours", "select-connected", "change-view", "exportMedia", "loadMediaRequest", "importMediaFile", "commit-fill", "setActiveExample", "nodeGraphEdit", "nodeGraphViewport"
        ]
    }

    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<Wfc3dEditorCommand>> {
        Some(&semio_plugin::OriginalActionCommandBridge(<Self as ArtifactEditor>::command_from_action, wfc3d_command_wire_maximum))
    }

    /// 🎯️ Maps the shell's stringly `{action, args}` wire onto `Wfc3dEditorCommand`. The trait default
    /// REFUSES every app action ("dispatched exclusively through the typed command channel"), which is
    /// why — before this bridge existed — every Actions-pane row, the navbar example picker and every
    /// canvas gesture answered `dispatch-failed` in the live playground. Each key below is the
    /// `ActionArgDef.id` that action declares.
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        let edited = args.and_then(|value| value.get("field")).and_then(semio_framework_value::DslValue::as_str);
        let value = |key: &str| args.and_then(|found| found.get(if edited == Some(key) && found.get("value").is_some() { "value" } else { key }));
        let missing = |key: &str| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc3d.args.missing"), format!("wfc3d action '{action}' requires the argument '{key}'"));
        let text = |key: &str| value(key).and_then(semio_framework_value::DslValue::as_str).map(str::to_string);
        let need_text = |key: &str| text(key).filter(|text| !text.is_empty()).ok_or_else(|| missing(key));
        let number = |key: &str| value(key).and_then(|found| found.as_f64().or_else(|| found.as_str().and_then(|text| text.trim().parse().ok())));
        let need_number = |key: &str| number(key).filter(|number| number.is_finite()).ok_or_else(|| missing(key));
        let optional_number = |key: &str| number(key).filter(|number| number.is_finite());
        let optional_whole = |key: &str| optional_number(key).filter(|number| *number >= 0.0 && number.fract() == 0.0).map(|number| number as u64);
        let list = |key: &str| -> Vec<String> {
            match value(key) {
                Some(semio_framework_value::DslValue::Array(items)) => items.iter().filter_map(semio_framework_value::DslValue::as_str).map(str::to_string).collect(),
                Some(found) => found.as_str().map_or_else(Vec::new, |joined| joined.split(',').map(str::trim).filter(|item| !item.is_empty()).map(str::to_string).collect()),
                None => Vec::new(),
            }
        };
        let need_flag = |key: &str| value(key).and_then(|found| found.as_bool().or_else(|| found.as_str().and_then(|text| text.parse().ok()))).ok_or_else(|| missing(key));
        let viewport = |key: &str| args.and_then(|value| value.get("viewport")).and_then(|value| value.get(key)).and_then(semio_framework_value::DslValue::as_f64).filter(|number| number.is_finite());
        let need_zoom = |key: &str| viewport(key).or_else(|| optional_number(key)).filter(|zoom| *zoom > 0.0).ok_or_else(|| missing(key));
        let need_axis = |key: &str| viewport(key).or_else(|| optional_number(key)).ok_or_else(|| missing(key));
        match action {
            "setActiveExample" => Ok(Wfc3dEditorCommand::SetActiveExample { example_id: text("exampleId").or_else(|| text("id")).ok_or_else(|| missing("exampleId"))? }),
            "nodeGraphEdit" => Ok(Wfc3dEditorCommand::NodeGraphEdit { operations_json: graph_operations_json(args) }),
            "nodeGraphViewport" => Ok(Wfc3dEditorCommand::NodeGraphViewport { x: need_axis("x")?, y: need_axis("y")?, zoom: need_zoom("zoom")? }),
            "change-seed" => Ok(Wfc3dEditorCommand::ChangeSeed { seed: need_number("seed").and_then(|seed| if seed >= 0.0 { Ok(seed as u64) } else { Err(missing("seed")) })? }),
            "create-slot" => Ok(Wfc3dEditorCommand::CreateSlot {
                id: need_text("id")?,
                x: need_number("x")?,
                y: need_number("y")?,
                z: need_number("z")?,
                width: need_number("width")?,
                height: need_number("height")?,
                depth: need_number("depth")?,
            }),
            "delete-slot" => Ok(Wfc3dEditorCommand::DeleteSlot { id: need_text("id")? }),
            "move-slot" => Ok(Wfc3dEditorCommand::MoveSlot { id: need_text("id")?, x: need_number("x")?, y: need_number("y")?, z: optional_number("z") }),
            "resize-slot" => Ok(Wfc3dEditorCommand::ResizeSlot { id: need_text("id")?, width: need_number("width")?, height: need_number("height")?, depth: optional_number("depth") }),
            "connect-slots" => Ok(Wfc3dEditorCommand::ConnectSlots {
                id: need_text("id")?,
                from_slot_id: need_text("fromSlotId")?,
                to_slot_id: need_text("toSlotId")?,
                relation: text("relation").unwrap_or_default(),
            }),
            "disconnect-slots" => Ok(Wfc3dEditorCommand::DisconnectSlots { id: need_text("id")? }),
            "pin-slot" => Ok(Wfc3dEditorCommand::PinSlot { id: need_text("id")?, tile_id: text("tileId").unwrap_or_default() }),
            "unpin-slot" => Ok(Wfc3dEditorCommand::UnpinSlot { id: need_text("id")? }),
            "create-tile" => Ok(Wfc3dEditorCommand::CreateTile { id: need_text("id")?, label: text("label").filter(|label| !label.is_empty()), weight: need_number("weight")? }),
            "delete-tile" => Ok(Wfc3dEditorCommand::DeleteTile { id: need_text("id")? }),
            "change-tile-weight" => Ok(Wfc3dEditorCommand::ChangeTileWeight { tile_id: need_text("tileId")?, weight: need_number("weight")? }),
            "change-tile-label" => Ok(Wfc3dEditorCommand::ChangeTileLabel { tile_id: need_text("tileId")?, label: text("label").filter(|label| !label.is_empty()) }),
            "change-tile-media" => Ok(Wfc3dEditorCommand::ChangeTileMedia {
                tile_id: need_text("tileId")?,
                shape: need_text("shape")?,
                width: need_number("width")?,
                height: need_number("height")?,
                depth: need_number("depth")?,
                color: text("color").unwrap_or_default(),
            }),
            "create-rule" => Ok(Wfc3dEditorCommand::CreateRule {
                id: need_text("id")?,
                tile_a_id: need_text("tileAId")?,
                tile_b_id: need_text("tileBId")?,
                relation: text("relation").filter(|relation| !relation.is_empty()),
                allowed: need_flag("allowed")?,
            }),
            "change-rule" => Ok(Wfc3dEditorCommand::ChangeRule { id: need_text("id")?, relation: text("relation").filter(|relation| !relation.is_empty()), allowed: need_flag("allowed")? }),
            "delete-rule" => Ok(Wfc3dEditorCommand::DeleteRule { id: need_text("id")? }),
            "change-edge" => Ok(Wfc3dEditorCommand::ChangeEdge { id: need_text("id")?, from_slot_id: need_text("fromSlotId")?, to_slot_id: need_text("toSlotId")?, relation: need_text("relation")? }),
            "change-solver" => Ok(Wfc3dEditorCommand::ChangeSolver {
                heuristic: text("heuristic").filter(|heuristic| !heuristic.is_empty()).unwrap_or_else(|| "weighted-entropy".into()),
                max_backtracks: optional_whole("maxBacktracks"),
                restart: text("restart").filter(|restart| !restart.is_empty()).unwrap_or_else(|| "never".into()),
                restart_base: optional_whole("restartBase"),
                restart_factor: optional_number("restartFactor"),
                max_attempts: optional_whole("maxAttempts").ok_or_else(|| missing("maxAttempts"))?,
            }),
            "change-camera" => Ok(Wfc3dEditorCommand::ChangeCamera { x: need_number("x")?, y: need_number("y")?, zoom: need_zoom("zoom")? }),
            "change-orbit" => Ok(Wfc3dEditorCommand::ChangeOrbit {
                target_x: need_number("targetX")?,
                target_y: need_number("targetY")?,
                target_z: need_number("targetZ")?,
                yaw: need_number("yaw")?,
                pitch: need_number("pitch")?,
                distance: need_number("distance")?,
            }),
            "setCamera" => {
                let point = |key: &str| {
                    let axes = args.and_then(|found| found.get("camera")).and_then(|camera| camera.get(key));
                    match axes {
                        Some(semio_framework_value::DslValue::Array(axes)) => <[f64; 3]>::try_from(axes.iter().filter_map(semio_framework_value::DslValue::as_f64).filter(|axis| axis.is_finite()).collect::<Vec<_>>()).map_err(|_| missing(key)),
                        _ => Err(missing(key)),
                    }
                };
                let ([position_x, position_y, position_z], [target_x, target_y, target_z]) = (point("position")?, point("target")?);
                Ok(Wfc3dEditorCommand::SetCamera { position_x, position_y, position_z, target_x, target_y, target_z })
            }
            "change-active-tile" => Ok(Wfc3dEditorCommand::ChangeActiveTile { tile_id: need_text("tileId")? }),
            "solve" => Ok(Wfc3dEditorCommand::Solve),
            "exportMedia" => Ok(Wfc3dEditorCommand::ExportMedia { format: need_text("format")? }),
            "loadMediaRequest" => Ok(Wfc3dEditorCommand::LoadMediaRequest {}),
            "importMediaFile" => Ok(Wfc3dEditorCommand::ImportMediaFile { name: text("name").unwrap_or_default(), payload: text("payload").unwrap_or_default() }),
            "pin-slots" => Ok(Wfc3dEditorCommand::PinSlots { ids: list("ids"), tile_id: text("tileId").unwrap_or_default() }),
            "restrict-slots" => Ok(Wfc3dEditorCommand::RestrictSlots { ids: list("ids"), tile_ids: list("tileIds") }),
            "release-slots" => Ok(Wfc3dEditorCommand::ReleaseSlots { ids: list("ids") }),
            "keep-preview" => Ok(Wfc3dEditorCommand::KeepPreview { ids: list("ids") }),
            "collapse-selected-slots" => Ok(Wfc3dEditorCommand::CollapseSelectedSlots { ids: list("ids") }),
            "select-neighbours" => Ok(Wfc3dEditorCommand::SelectNeighbours { ids: list("ids") }),
            "select-connected" => Ok(Wfc3dEditorCommand::SelectConnected { ids: list("ids") }),
            "change-view" => Ok(Wfc3dEditorCommand::ChangeView { view_mode: need_text("viewMode")?, neighbour_depth: optional_whole("neighbourDepth") }),
            action if action == fill::COMMIT_FILL_ACTION_ID => {
                let payload_json = text("payloadJson").or_else(|| text("payload_json")).or_else(|| text("value")).ok_or_else(|| Fault::from("wfc3d-commit-fill-args"))?;
                Ok(Wfc3dEditorCommand::CommitFill { payload_json })
            }
            other => Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc3d.action.unknown"), format!("wfc3d declares no action '{other}'"))),
        }
    }

    /// ✏️ Dispatches straight onto the schema tree's own mutation builders. A pin gesture reads the
    /// PANE's armed tile rather than a global one, so two panes can pin different tiles.
    fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Self::Mutation, Self::ConfigMutation>, Fault> {
        let operation = doc.operation_optional();
        let selected = &interaction.selection(WFC_3D_INTERACTION_DOMAIN).ids;
        let scope = operation.map_or_else(|| Wfc3dCommandScope { selected: selected.clone(), ..Default::default() }, |operation| Wfc3dCommandScope::of(operation.app_instance_id, &operation.canonical_base_revision, selected)).in_window(view_state);
        command_emit_scoped(command, doc.snapshot, cfg.snapshot, operation.map(|operation| operation.authoring_seed.as_str()).unwrap_or_default(), &scope)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        render_body(body_key, doc.snapshot, cfg.snapshot, &Wfc3dTransient::default(), None, None, view_state)
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &semio_plugin::app::InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>=(||{
        let revision = doc.render_operation_ref().map(|operation| operation.canonical_base_revision);
        let tool_run = doc.original_tool_run().filter(|run| revision.is_some_and(|revision| run.identity.base_revision == revision));
        let run_state = tool_run.as_ref().map(|run| run.state);
        let (fill, lane) = preview::live_fill(tool_run).unzip();
        render_body_selected(body_key, doc.snapshot, cfg.snapshot, transient.snapshot, fill, lane.flatten(), run_state, revision, &interaction.selection(WFC_3D_INTERACTION_DOMAIN).ids, view_state)

        })();
        rendered.map(Some).map_err(Into::into)
        }

    fn build_tool_run_job(request: ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<ToolRunJob>, Fault> {
        fill::build_tool_run_job(request)
    }
}

/// 📏️ The most bytes the wire of one command may take: an opened file and a finished result are as large as the route
/// admits, everything else keeps the runtime's bound.
pub fn wfc3d_command_wire_maximum(command: &Wfc3dEditorCommand) -> usize {
    match command {
        Wfc3dEditorCommand::ImportMediaFile { .. } | Wfc3dEditorCommand::CommitFill { .. } => WFC_3D_RETAINED_RAW_BYTES,
        _ => semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM,
    }
}

/// ✏️ The whole command→mutation mapping, as a PURE function of the document and the pane config —
/// `handle` is the thin `ArtifactView`/`ConfigView` adapter over it. Split out so the mapping is
/// reachable from a unit test: `ArtifactView`'s own fields are private, so nothing outside the
/// framework can build one. A node-graph gesture commits through the drag tool as ONE transaction minted from
/// `authoring_seed` (the admission's; empty for a view without command authority, which publishes plainly).
pub fn command_emit(command: &Wfc3dEditorCommand, document: &Wfc3dSnapshot, config: &Wfc3dConfig, authoring_seed: &str) -> Result<Emit<Wfc3dMutation, Wfc3dConfigMutation>, Fault> {
    command_emit_scoped(command, document, config, authoring_seed, &Wfc3dCommandScope::default())
}

/// ✏️ [`command_emit`] with the selection and the shown solve a multi-slot command reads.
pub fn command_emit_scoped(command: &Wfc3dEditorCommand, document: &Wfc3dSnapshot, config: &Wfc3dConfig, authoring_seed: &str, scope: &Wfc3dCommandScope) -> Result<Emit<Wfc3dMutation, Wfc3dConfigMutation>, Fault> {
    if let Some(emit) = batch_emit(command, document, config, scope)? {
        return Ok(emit);
    }
    {
        let mutation = match command {
            Wfc3dEditorCommand::ChangeCamera { x, y, zoom } => {
                let emitted = vec![Wfc3dConfigMutation::ChangeCamera(crate::editor::wfc3d::config::ChangeCamera { x: *x, y: *y, zoom: *zoom })];
                return Ok(Emit::config(emitted));
            }
            Wfc3dEditorCommand::NodeGraphViewport { x, y, zoom } => {
                let emitted = vec![Wfc3dConfigMutation::ChangeCamera(crate::editor::wfc3d::config::ChangeCamera { x: *x, y: *y, zoom: if *zoom > 0.0 { *zoom } else { 1.0 } })];
                return Ok(Emit::config(emitted));
            }
            Wfc3dEditorCommand::SetCamera { position_x, position_y, position_z, target_x, target_y, target_z } => {
                let pose = preview::OrbitPose::looking([*position_x, *position_y, *position_z], [*target_x, *target_y, *target_z]);
                let [target_x, target_y, target_z] = pose.target;
                let emitted = vec![Wfc3dConfigMutation::ChangeOrbit(crate::editor::wfc3d::config::ChangeOrbit { target_x, target_y, target_z, yaw: pose.yaw, pitch: pose.pitch, distance: pose.distance })];
                return Ok(Emit::config(emitted));
            }
            Wfc3dEditorCommand::ChangeActiveTile { tile_id } => {
                let emitted = vec![Wfc3dConfigMutation::ChangeActiveTile(crate::editor::wfc3d::config::ChangeActiveTile { tile_id: tile_id.clone() })];
                return Ok(Emit::config(emitted));
            }
            Wfc3dEditorCommand::Solve
            | Wfc3dEditorCommand::PinSlots { .. }
            | Wfc3dEditorCommand::RestrictSlots { .. }
            | Wfc3dEditorCommand::ReleaseSlots { .. }
            | Wfc3dEditorCommand::KeepPreview { .. }
            | Wfc3dEditorCommand::CollapseSelectedSlots { .. }
            | Wfc3dEditorCommand::SelectNeighbours { .. }
            | Wfc3dEditorCommand::SelectConnected { .. }
            | Wfc3dEditorCommand::ChangeView { .. } => unreachable!("batch_emit answers every multi-slot command"),
            Wfc3dEditorCommand::ExportMedia { format } => return media::export(document, &scope.shown, format, scope.locale),
            Wfc3dEditorCommand::LoadMediaRequest {} => return Ok(media::request()),
            Wfc3dEditorCommand::ImportMediaFile { name, payload } => return media::import(document, name, payload),
            Wfc3dEditorCommand::CommitFill { .. } => {
                return Ok(Emit::default());
            }
            Wfc3dEditorCommand::SetActiveExample { example_id } => {
                if example_id.is_empty() {
                    return Ok(Emit::default());
                }
                let leaves = replace_document_mutations(document, &example_snapshot(example_id)?);
                return Ok(if leaves.is_empty() { Emit::default() } else { Emit::mutations(leaves) });
            }
            Wfc3dEditorCommand::ChangeOrbit { target_x, target_y, target_z, yaw, pitch, distance } => {
                let emitted = vec![Wfc3dConfigMutation::ChangeOrbit(crate::editor::wfc3d::config::ChangeOrbit { target_x: *target_x, target_y: *target_y, target_z: *target_z, yaw: *yaw, pitch: *pitch, distance: distance.max(0.0) })];
                return Ok(Emit::config(emitted));
            }
            Wfc3dEditorCommand::NodeGraphEdit { operations_json } => {
                let gesture = graph_edit_gesture(document, operations_json)?;
                return Ok(drag::wfc3d_drag_tool(WFC_3D_NODE_GRAPH_EDIT, authoring_seed, document, gesture.prepared, &gesture.records, WFC_3D_GRAPH_UNIT).into());
            }
            Wfc3dEditorCommand::ChangeSeed { seed } => change_seed(*seed),
            Wfc3dEditorCommand::CreateSlot { id, x, y, z, width, height, depth } => create_slot(
                canonical_slot_index(document, id),
                Slot3d { id: id.clone(), x: *x, y: *y, z: *z, width: positive_or(*width), height: positive_or(*height), depth: positive_or(*depth), pinned_tile_id: None, restricted_tile_ids: Vec::new() },
            ),
            Wfc3dEditorCommand::DeleteSlot { id } => delete_slot(id.clone()),
            Wfc3dEditorCommand::MoveSlot { id, x, y, z } => {
                let authored = document.slots.iter().find(|slot| &slot.id == id).map(|slot| slot.z).unwrap_or_default();
                move_slot(id.clone(), *x, *y, z.unwrap_or(authored))
            }
            Wfc3dEditorCommand::ResizeSlot { id, width, height, depth } => {
                let authored = document.slots.iter().find(|slot| &slot.id == id).map_or(1.0, |slot| slot.depth);
                resize_slot(id.clone(), positive_or(*width), positive_or(*height), positive_or(depth.unwrap_or(authored)))
            }
            Wfc3dEditorCommand::ConnectSlots { id, from_slot_id, to_slot_id, relation } => connect_slots(
                canonical_edge_index(document, id),
                SlotEdge { id: id.clone(), from_slot_id: from_slot_id.clone(), to_slot_id: to_slot_id.clone(), relation: if relation.is_empty() { WFC_3D_DEFAULT_RELATION.into() } else { relation.clone() } },
            ),
            Wfc3dEditorCommand::DisconnectSlots { id } => disconnect_slots(id.clone()),
            Wfc3dEditorCommand::PinSlot { id, tile_id } => {
                let tile = if tile_id.is_empty() { wfc3d_active_tile_id(config, document) } else { Some(tile_id.clone()) };
                let Some(tile) = tile else { return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc3d.tile.unknown-pin"), "No tile is armed and the document declares none.")) };
                if !document.slots.iter().any(|slot| &slot.id == id) {
                    return Err(unknown_slot(1));
                }
                if !document.tiles.iter().any(|declared| declared.id == tile) {
                    return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc3d.tile.unknown-pin"), "No tile is armed or the named tile is not declared."));
                }
                if document.slots.iter().any(|slot| &slot.id == id && !slot.restricted_tile_ids.is_empty() && !slot.restricted_tile_ids.contains(&tile)) {
                    return Err(excluded_tile(1));
                }
                pin_slot(id.clone(), tile.clone())
            }
            Wfc3dEditorCommand::UnpinSlot { id } => {
                if !document.slots.iter().any(|slot| &slot.id == id) {
                    return Err(unknown_slot(1));
                }
                unpin_slot(id.clone())
            }
            Wfc3dEditorCommand::CreateTile { id, label, weight } => create_tile(canonical_tile_index(document, id), Tile { id: id.clone(), label: label.clone(), weight: positive_or(*weight), media: TileMedia3d::default() }),
            Wfc3dEditorCommand::DeleteTile { id } => delete_tile(id.clone()),
            Wfc3dEditorCommand::ChangeTileWeight { tile_id, weight } => change_tile_weight(tile_id.clone(), positive_or(*weight)),
            Wfc3dEditorCommand::ChangeTileLabel { tile_id, label } => change_tile_label(tile_id.clone(), label.clone()),
            Wfc3dEditorCommand::ChangeTileMedia { tile_id, shape, width, height, depth, color } => change_tile_media(tile_id.clone(), primitive_media(shape, [*width, *height, *depth], parse_media_color(color)?)?),
            Wfc3dEditorCommand::ChangeRule { id, relation, allowed } => change_rule(id.clone(), relation.clone(), *allowed),
            Wfc3dEditorCommand::ChangeSolver { heuristic, max_backtracks, restart, restart_base, restart_factor, max_attempts } => {
                let restart_kind = restart.as_str();
                let (base, factor) = match restart_kind {
                    "never" => (None, None),
                    "geometric" => (*restart_base, *restart_factor),
                    _ => (*restart_base, None),
                };
                let solver = Wfc3dSolver::from_parts(heuristic, *max_backtracks, restart_kind, base, factor, *max_attempts)
                    .map_err(|reason| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc3d.solver.invalid"), reason))?;
                change_solver(solver)
            }
            Wfc3dEditorCommand::ChangeEdge { id, from_slot_id, to_slot_id, relation } => change_edge(id.clone(), from_slot_id.clone(), to_slot_id.clone(), relation.clone()),
            Wfc3dEditorCommand::CreateRule { id, tile_a_id, tile_b_id, relation, allowed } => create_rule(canonical_rule_index(document, id), GraphRule { id: id.clone(), tile_a_id: tile_a_id.clone(), tile_b_id: tile_b_id.clone(), relation: relation.clone(), allowed: *allowed }),
            Wfc3dEditorCommand::DeleteRule { id } => delete_rule(id.clone()),
        };
        Ok(Emit::mutations(vec![mutation]))
    }
}

/// 🖍️ What the graph canvas shows of the solve: the live tick of a run, otherwise the committed solve completed by
/// propagation, in the same marks the 3d preview draws.
pub fn graph_run(document: &Wfc3dSnapshot, transient: &Wfc3dTransient, fill: Option<&crate::editor::wfc3d::modes::edit::tools::fill::Wfc3dFillTickPayload>, run_state: Option<semio_framework_tool_run::ToolRunState>) -> graph::GraphRun {
    use semio_framework_tool_run::ToolRunState;
    let marks = fill.map_or_else(|| preview::scene::PreviewMarks::from_transient(document, transient), preview::scene::PreviewMarks::from_fill);
    let phase = match (fill, run_state) {
        (Some(_), Some(ToolRunState::Paused)) => graph::GraphRunPhase::Paused,
        (Some(fill), _) if fill.done => graph::GraphRunPhase::Finished,
        (Some(_), _) => graph::GraphRunPhase::Solving,
        (None, _) if transient.cells.is_empty() && !transient.contradiction => graph::GraphRunPhase::Idle,
        (None, _) => graph::GraphRunPhase::Finished,
    };
    graph::GraphRun { phase, collapsed: marks.shown, open: marks.counts, active: marks.active, wave: marks.wave, conflict: marks.conflict, undone: marks.undone }
}

/// 🖼️ The whole per-window render, as a PURE function of the document and the pane config — the same
/// split, for the same reason.
/// 🎥️ The preview frames the document itself and deliberately does NOT read `camera_zoom`:
/// that field is the GRAPH pane's viewport, and the two panes share one config instance, so
/// feeding it here made a pan or a wheel on the graph canvas warp the 3d view (measured live:
/// one graph pan put the preview inside a tile). `camera_json`'s own framing distance is the
/// pose authority.
pub fn render_body(body_key: &str, document: &Wfc3dSnapshot, config: &Wfc3dConfig, transient: &Wfc3dTransient, tool_run: Option<semio_plugin::OriginalToolRunView<'_>>, revision: Option<[u8;32]>, view: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    let tool_run = tool_run.filter(|run| revision.is_some_and(|revision| run.identity.base_revision == revision));
    let run_state = tool_run.as_ref().map(|run| run.state);
    let live = preview::live_fill(tool_run);
    let (fill, lane) = live.unzip();
    render_body_selected(body_key, document, config, transient, fill, lane.flatten(), run_state, revision, &[], view)
}

pub fn render_body_with_payload(body_key: &str, document: &Wfc3dSnapshot, config: &Wfc3dConfig, transient: &Wfc3dTransient, fill: Option<crate::editor::wfc3d::modes::edit::tools::fill::Wfc3dFillTickPayload>, revision: Option<[u8;32]>, view: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    render_body_selected(body_key, document, config, transient, fill, None, None, revision, &[], view)
}

/// 🖱️ [`render_body_with_payload`] with the targets the shared domain holds selected: the graph canvas, the 3d preview
/// and the inspector read them, so a pick in any of them shows in all.
#[allow(clippy::too_many_arguments)]
pub fn render_body_selected(body_key: &str, document: &Wfc3dSnapshot, config: &Wfc3dConfig, transient: &Wfc3dTransient, fill: Option<crate::editor::wfc3d::modes::edit::tools::fill::Wfc3dFillTickPayload>, lane: Option<crate::editor::wfc3d::modes::edit::tools::fill::Wfc3dFillLane>, run_state: Option<semio_framework_tool_run::ToolRunState>, revision: Option<[u8;32]>, selected: &[String], view: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    let locale = view.locale;
    let empty = Wfc3dTransient::default();
    let transient = if crate::editor::wfc3d::transient::source_matches(&transient.source_revision, revision.as_ref()) { transient } else { &empty };
    match body_key {
        artifact_panel::WFC_3D_BODY_ARTIFACT => artifact_panel::render(document, view).map(semio_plugin::built_to_component_tree),
        inspection::WFC_3D_BODY_INSPECTION => inspection::render(document, view, &inspection::Wfc3dInspection { transient, live: fill.as_ref(), selected, view_mode: &config.view_mode, neighbour_depth: config.neighbour_depth }).map(semio_plugin::built_to_component_tree),
        graph::WFC_GRAPH_BODY => {
            let camera = graph::GraphCamera { x: config.camera_x, y: config.camera_y, zoom: config.camera_zoom };
            graph::render(&Wfc3dGraphView(document), camera, selected, &graph_run(document, transient, fill.as_ref(), run_state), locale).map(semio_plugin::built_to_component_tree)
        }
        preview::WFC_3D_PREVIEW_BODY => {
            let mode = match config.view_mode.as_str() {
                "ghost" => preview::scene::ViewMode::Ghost,
                "isolate" => preview::scene::ViewMode::Isolate,
                _ => preview::scene::ViewMode::All,
            };
            let pane = preview::Wfc3dPreviewPane {
                orbit: preview::OrbitPose { target: [config.orbit_target_x, config.orbit_target_y, config.orbit_target_z], yaw: config.orbit_yaw, pitch: config.orbit_pitch, distance: config.orbit_distance },
                view: preview::scene::PreviewView { mode, depth: config.neighbour_depth },
                selected,
                live: fill.as_ref(),
                window: view.window_id.as_deref().or(view.focused_window_id.as_deref()).unwrap_or_default(),
                view_state: Some(view),
            };
            preview::render_picked(document, transient, &pane, lane.as_ref(), locale).map(semio_plugin::built_to_component_tree)
        }
        _ => semio_plugin::built_text_to_component_tree(Label::data(format!("{}: {body_key}", semio_plugin::surface_name(locale, "Unknown body", "Unbekannter Bereich")))),
    }
}
//#endregion 🔖️Editor

/// 🪟️ Projects only cache and run data bound to the mounted render authority.
pub fn render_with_transient(body_key: &str, doc: &ArtifactView<'_, Wfc3dSnapshot>, cfg: &ConfigView<'_, Wfc3dConfig>, transient: &semio_plugin::TransientView<'_, Wfc3dTransient>, view: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> { render_body(body_key, doc.snapshot, cfg.snapshot, transient.snapshot, doc.original_tool_run(), doc.render_operation_ref().map(|operation| operation.canonical_base_revision), view) }
