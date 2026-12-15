//! 📝️ Artifact editor of the WFC bitmap editor: the editor type, its `ArtifactEditor` implementation and its helpers. See [`super`].

use super::*;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Editor
#[derive(Default, Clone, Copy)]
pub struct BitmapEditor;

impl ArtifactEditor for BitmapEditor {
    /// 📢️ The localized notices of this editor's user-reachable refusals (design §20.12).
    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        use semio_ui_locale::LocalizedLabel;
        static NOTICES: std::sync::LazyLock<[(&str, LocalizedLabel); 29]> = std::sync::LazyLock::new(|| {
            [
            ("wfc.bitmap.stroke.phase-invalid", LocalizedLabel::native("This stroke step is not known.", "Dieser Strichschritt ist unbekannt.")),
            ("wfc.bitmap.stroke.points-invalid", LocalizedLabel::native("The stroke's cells are not valid.", "Die Zellen des Strichs sind ungültig.")),
            ("wfc.bitmap.stroke.points-required", LocalizedLabel::native("A stroke needs at least one cell.", "Ein Strich braucht mindestens eine Zelle.")),
            ("wfc.bitmap.stroke.window-required", LocalizedLabel::native("A streamed stroke needs an open input window.", "Ein gestreamter Strich braucht ein geöffnetes Eingabefenster.")),
            ("wfc.bitmap.palette.unknown-color", LocalizedLabel::native("This colour is not in the palette.", "Diese Farbe ist nicht in der Palette.")),
            ("wfc.bitmap.window.view-required", LocalizedLabel::native("This action needs an open window.", "Diese Aktion braucht ein geöffnetes Fenster.")),
            ("wfc.bitmap.window.stale", LocalizedLabel::native("The window of this action is no longer open.", "Das Fenster dieser Aktion ist nicht mehr geöffnet.")),
            ("wfc.bitmap.input.window-required", LocalizedLabel::native("Focus the input window for this action.", "Für diese Aktion das Eingabefenster fokussieren.")),
            ("wfc.bitmap.input.window-kind-required", LocalizedLabel::native("This action belongs to the input window.", "Diese Aktion gehört zum Eingabefenster.")),
            ("wfc.bitmap.output.window-required", LocalizedLabel::native("Focus the output window for this action.", "Für diese Aktion das Ausgabefenster fokussieren.")),
            ("wfc.bitmap.output.window-kind-required", LocalizedLabel::native("This action belongs to the output window.", "Diese Aktion gehört zum Ausgabefenster.")),
            ("wfc.bitmap.solution.contradiction", LocalizedLabel::native("A contradicting solve cannot be pinned.", "Eine widersprüchliche Lösung lässt sich nicht fixieren.")),
            ("wfc.bitmap.preview.unavailable", LocalizedLabel::native("Solve the output before pinning its preview.", "Vor dem Anheften der Vorschau die Ausgabe lösen.")),
            ("wfc.bitmap.preview.stale", LocalizedLabel::native("The document changed after this preview. Solve it again before pinning.", "Das Dokument hat sich nach dieser Vorschau geändert. Vor dem Anheften erneut lösen.")),
            ("wfc.bitmap.preview.extent", LocalizedLabel::native("The preview has a different output size. Solve it again before pinning.", "Die Vorschau hat eine andere Ausgabegröße. Vor dem Anheften erneut lösen.")),
            ("wfc.bitmap.solution.pixels-invalid", LocalizedLabel::native("The solved pixels cannot be read.", "Die gelösten Pixel lassen sich nicht lesen.")),
            ("wfc.bitmap.arg.missing", LocalizedLabel::native("This action needs the argument {arg}.", "Diese Aktion braucht das Argument {arg}.")),
            ("wfc.bitmap.arg.invalid", LocalizedLabel::native("The argument {arg} is not a valid whole number or value.", "Das Argument {arg} ist keine gültige ganze Zahl oder kein gültiger Wert.")),
            ("wfc.bitmap.input.cell-outside", LocalizedLabel::native("This cell lies outside the input bitmap.", "Diese Zelle liegt außerhalb der Eingabe.")),
            ("wfc.bitmap.inference.admission-exceeded", LocalizedLabel::native("The input, output or pins are too large or empty to solve.", "Eingabe, Ausgabe oder Anheftungen sind zu groß oder leer für die Berechnung.")),
            ("wfc.bitmap.inference.malformed-input", LocalizedLabel::native("The input pixels do not match the input size.", "Die Eingabepixel passen nicht zur Eingabegröße.")),
            ("wfc.bitmap.inference.unknown-palette-index", LocalizedLabel::native("The input uses a colour that is not in the palette.", "Die Eingabe verwendet eine Farbe, die nicht in der Palette ist.")),
            ("wfc.bitmap.inference.pattern-universe-exceeded", LocalizedLabel::native("The input yields too many patterns. Use a smaller pattern size or less symmetry.", "Die Eingabe ergibt zu viele Muster. Eine kleinere Mustergröße oder weniger Symmetrie wählen.")),
            ("wfc.bitmap.inference.pin-outside-output", LocalizedLabel::native("A pinned pixel lies outside the output.", "Ein angehefteter Pixel liegt außerhalb der Ausgabe.")),
            ("wfc.bitmap.inference.unreachable-pin", LocalizedLabel::native("A pinned colour is not the anchor of any learned pattern, so it cannot be produced.", "Eine angeheftete Farbe ist der Anker keines gelernten Musters und lässt sich nicht erzeugen.")),
            ("wfc.bitmap.inference.unreachable-ground", LocalizedLabel::native("The ground colour is not the anchor of any learned pattern, so the ground cannot be applied.", "Die Bodenfarbe ist der Anker keines gelernten Musters, der Boden lässt sich nicht anwenden.")),
            ("wfc.bitmap.inference.cancelled", LocalizedLabel::native("The solve was cancelled.", "Die Berechnung wurde abgebrochen.")),
            ("wfc-backtrack-budget-exhausted", LocalizedLabel::native("The solve used up its backtrack budget without finishing. Raise the budget or change the solver settings.", "Die Berechnung hat ihr Rücksprungbudget aufgebraucht, ohne fertig zu werden. Das Budget erhöhen oder die Solver-Einstellungen ändern.")),
            ("wfc-attempts-exhausted", LocalizedLabel::native("Every attempt of the solve ended in a contradiction. Allow more attempts or change the solver settings.", "Jeder Versuch der Berechnung endete in einem Widerspruch. Mehr Versuche erlauben oder die Solver-Einstellungen ändern.")),
            ]
        });
        &*NOTICES
    }

    type Snapshot = BitmapSnapshot;
    type Mutation = BitmapMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = BitmapTransient;
    type TransientMutation = BitmapTransientMutation;
    type Command = BitmapEditorCommand;

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        type Preparation<S, M> = store::PagedOneItemPreparationFactory<S, M, store::MutationApplyEdit<S, M>>;
        store::os_store::document_store_owners::bounded_artifact_store_owners_shared_semantic_source_demands::<Self::Snapshot, Self::Mutation, Preparation<Self::Snapshot, Self::Mutation>>(
            semio_plugin::__value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 },
            0,
        )
    }

    fn build_document_store_owners(
        grant: semio_plugin::__value::retained_clone::RetainedCloneGrant,
    ) -> Option<Result<
        (store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress),
        store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>,
    >> {
        type Preparation<S, M> = store::PagedOneItemPreparationFactory<S, M, store::MutationApplyEdit<S, M>>;
        Some(store::os_store::document_store_owners::bounded_artifact_store_owners_with_shared_semantic_preparation(
            grant,
            semio_plugin::__value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 },
            0,
            Preparation::<Self::Snapshot, Self::Mutation>::default,
        ).map(|(mut owners, progress)| {
            owners.operation_wire = owners.operation_wire.with_original_target(|operation| Some(operation)).with_original_receiving();
            (owners, progress)
        }))
    }

    const DIALECT: Dialect = WFC_BITMAP_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = WFC_BITMAP_DOCUMENT_SCHEMA;

    /// 👥️🫧️ The close ladder retires the presence and transient ROOTS through installed factories and
    /// refuses to teardown without them; this editor carries no presence at all, so the `No*` factories
    /// are its exact terminal.
    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_local_root_retirement_factory())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(semio_plugin::no_presence_peer_retirement_factory())
    }

    /// 🗃️ The bounded retirement catalog every store lane is released THROUGH: a store built without
    /// owners answers `artifact store has no owner-supplied bounded disposer` the moment the close
    /// ladder reaches it, so the owners and the disposers below are one declaration in two halves.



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

    fn reference_birth()->Option<fn()->Result<BitmapSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::examples::rooms_16::snapshot())
    })}

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<input::config::BitmapInputWindowConfigOwner>()?;
        registry.register::<output::config::BitmapOutputWindowConfigOwner>()
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        BitmapCommandJobFactory::register(registry)
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<BitmapEditor>,
        owner_file: "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.wfc.bitmap@1/*#editor",
        artifact_schema: "s.wfc.bitmap",
        factory: "BitmapCommandJobFactory",
        factory_type: BitmapCommandJobFactory,
        contract: ToolExecutionContract::bounded_first_step(BITMAP_RETAINED_RAW_BYTES, BITMAP_RETAINED_WORK_ITEMS, pin_solution::BITMAP_PIN_WORK_UNITS_PER_TURN as u64, BITMAP_MUTATION_OUTPUT_MAXIMUM_BYTES, 7_500),
        tools: [
            "change-seed",
            "change-solver",
            "resize-input",
            "set-input-pixels",
            "add-palette-color",
            "change-palette-color",
            "remove-palette-color",
            "resize-output",
            "change-model",
            "pin-pixel",
            "unpin-pixel",
            "set-active-color",
            "paint-stroke",
            "solve",
            "commit-fill-solve",
            "setActiveExample",
            "pin-solution",
            "pin-preview",
            "canvasPointerDown",
            "canvasPointerMove",
            "canvasPointerUp",
            "canvasDoubleClick",
            "setCamera",
            "clear-pins",
            "pick-color",
            "fill-region"
        ]
    }

    /// 📬️ Publication authority for the document lane. Without it every `Artifact`-lane verb is
    /// refused closed with `interactive-job.publication-authority-missing`.
    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::mutation_apply_preparation_factory::<Self::Snapshot,Self::Mutation>())
    }

    /// 🫧️ Publication + retirement authority for the solve cache the output window renders.
    fn build_transient_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Transient, Self::TransientMutation>>> {
        Some(semio_plugin::bounded_transient_preparation_factory::<Self::Transient, Self::TransientMutation>())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Transient>())
    }

    fn build_transient_store_disposer() -> Option<Box<dyn semio_plugin::ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(semio_plugin::bounded_transient_store_disposer::<Self::Transient, Self::TransientMutation>())
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if !BITMAP_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return Ok(false);
        }
        let tool_id = bitmap_command_id(&original.command);
        if tool_id != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "WFC bitmap command does not match its exact registered tool").into());
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, bitmap_command_id, BITMAP_RETAINED_RAW_BYTES, BITMAP_RETAINED_WORK_ITEMS, false, |request| BitmapCommandWork::new(tool_id))
    }

    fn command_id(command: &Self::Command) -> &'static str {
        bitmap_command_id(command)
    }

    /// 🕹️ The `artifact` domain's addressable ids — the very row ids the artifact panel renders.
    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<protocol::InteractionTopology, semio_framework_value::ValueError> {
        Ok(artifact_panel::interaction_topology(doc.snapshot))
    }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        args_bridge::command_from_action(action, args)
    }

    /// ✏️ Dispatches straight onto the real schema-tree mutation builders — one `BitmapMutation` per
    /// document command, no whole-document rewrite anywhere.
    fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Self::Mutation>, Fault> {
        Self::dispatch(command, doc, cfg, view_state)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        Self::render_bodies(body_key, doc, cfg, &BitmapTransient::default(), None, view_state)
    }

    /// 🧮️ The real render path: the same bodies, but reading the solve cache the `Solve` command published on the
    /// transient lane, and the input window's brush stroke in flight from its own window transient.
    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        transient: &TransientView<'_, Self::Transient>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>=(||{
        Self::render_bodies(body_key, doc, cfg, transient.snapshot, doc.original_tool_run(), view_state)

        })();
        rendered.map(Some).map_err(Into::into)
        }

    fn build_tool_run_job(request: semio_plugin::ToolRunJobRequest<'_, EditorApp<Self>>) -> Result<Option<semio_plugin::ToolRunJob>, Fault> {
        if request.tool_id != fill_tool::TOOL_ID || request.purpose != semio_plugin::ToolRunJobPurpose::Run {
            return Ok(None);
        }
        Ok(Some(Box::new(fill_tool::BitmapFillRunJob::from_request(request)?)))
    }

    /// 🫧️ Retained through the tool factory instead: `ArtifactApp::ephemeral` is never called by the
    /// live dispatch path, so the solve is published from [`BitmapCommandWork::step`].
    fn ephemeral(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _presence: &PresenceView<'_, Self::Presence>,
        _transient: &TransientView<'_, Self::Transient>,
    ) -> (Vec<Self::PresenceMutation>, Vec<Self::TransientMutation>) {
        (Vec::new(), Vec::new())
    }
}

impl BitmapEditor {
    /// 🎯️ The pure dispatch every route shares — the ordinary `handle` and the retained work step
    /// both enter here, so a verb can never behave differently depending on which one ran it.
    /// 🖥️ `ui_scope` is the whole point of this arm: `Solve` publishes ONLY on the transient
    /// lane, and a transient publication carries no document revision for the shell to notice,
    /// so with the default scope the collapse landed in the store and the output window kept
    /// rendering the buffer it already had (measured: a black square after a successful solve).
    pub fn dispatch(command: &BitmapEditorCommand, doc: &ArtifactView<'_, BitmapSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: Option<&semio_plugin::ViewModel>) -> Result<Emit<BitmapMutation>, Fault> {
        let Some(mutation) = Self::command_mutation(command) else {
            return match command {
                BitmapEditorCommand::SetActiveColor { index } => Self::set_active_color(doc, cfg, view_state, *index),
                BitmapEditorCommand::PaintStroke { .. } => Self::paint_stroke(command, doc, cfg, &semio_plugin::app::GestureSlot::detached(), false),
                BitmapEditorCommand::SetActiveExample { example_id } => set_active_example::handle(&set_active_example::SetActiveExample { example_id: example_id.clone() }, doc),
                BitmapEditorCommand::ClearPins => Ok(match doc.snapshot.pinned.is_empty() {
                    true => Emit::default(),
                    false => Emit::mutations(vec![crate::mutations::restore_pins(Vec::new())]),
                }),
                BitmapEditorCommand::PickColor { x, y } => Self::pick_color(doc, cfg, view_state, *x, *y),
                BitmapEditorCommand::FillRegion { x, y, color } => Self::fill_region(doc, cfg, *x, *y, *color),
                BitmapEditorCommand::PinPreview => Err(pin_solution::preview_fault("unavailable")),
                BitmapEditorCommand::PinSolution { pixels, contradiction } => pin_solution::handle(&pin_solution::PinSolution { pixels: pixels.clone(), contradiction: *contradiction }, doc),
                BitmapEditorCommand::Solve => Ok(Emit { effects: vec![fill_tool::start_fill_effect()], ui_scope: semio_framework::kernel::UiDirtyScope::Full, ..Default::default() }),
                BitmapEditorCommand::CommitFillSolve { .. } => Ok(Emit { ui_scope: semio_framework::kernel::UiDirtyScope::Full, ..Default::default() }),
                BitmapEditorCommand::CanvasPointerDown { .. } | BitmapEditorCommand::CanvasPointerMove { .. } | BitmapEditorCommand::CanvasPointerUp { .. } | BitmapEditorCommand::CanvasDoubleClick | BitmapEditorCommand::SyncCamera => Ok(Emit::default()),
                _ => Err(Fault::from("wfc-bitmap-command-unmapped")),
            };
        };
        Ok(Emit::mutations(vec![mutation]))
    }



    /// 🗺️ The command→mutation map, lifted out of `dispatch` so it is a pure, testable function: a
    /// command that answers `None` is one of the non-document verbs this file's own doc comment
    /// accounts for, and nothing else.
    pub fn command_mutation(command: &BitmapEditorCommand) -> Option<BitmapMutation> {
        Some(match command {
            BitmapEditorCommand::ChangeSeed { seed } => change_seed(*seed),
            BitmapEditorCommand::ChangeSolver { heuristic, max_backtracks, restart, restart_base, restart_factor, max_attempts } => change_solver(command_solver(heuristic, *max_backtracks, restart, *restart_base, *restart_factor, *max_attempts)),
            BitmapEditorCommand::ResizeInput { width, height } => resize_input(*width, *height),
            BitmapEditorCommand::SetInputPixels { x, y, width, height, pixels } => set_input_pixels(*x, *y, *width, *height, pixels.clone()),
            BitmapEditorCommand::AddPaletteColor { index, r, g, b, a } => add_palette_color(*index, BitmapColor { r: *r, g: *g, b: *b, a: *a }),
            BitmapEditorCommand::ChangePaletteColor { index, r, g, b, a } => change_palette_color(*index, BitmapColor { r: *r, g: *g, b: *b, a: *a }),
            BitmapEditorCommand::RemovePaletteColor { index } => remove_palette_color(*index),
            BitmapEditorCommand::ResizeOutput { width, height, periodic } => resize_output(*width, *height, *periodic),
            BitmapEditorCommand::ChangeModel { pattern_size, symmetry, periodic_input, ground } => change_model(*pattern_size, *symmetry, *periodic_input, *ground),
            BitmapEditorCommand::PinPixel { x, y, color } => pin_pixel(*x, *y, *color),
            BitmapEditorCommand::UnpinPixel { x, y } => unpin_pixel(*x, *y),
            BitmapEditorCommand::SetActiveColor { .. }
            | BitmapEditorCommand::PaintStroke { .. }
            | BitmapEditorCommand::Solve
            | BitmapEditorCommand::CommitFillSolve { .. }
            | BitmapEditorCommand::SetActiveExample { .. }
            | BitmapEditorCommand::PinSolution { .. }
            | BitmapEditorCommand::PinPreview
            | BitmapEditorCommand::CanvasPointerDown { .. }
            | BitmapEditorCommand::CanvasPointerMove { .. }
            | BitmapEditorCommand::CanvasPointerUp { .. }
            | BitmapEditorCommand::CanvasDoubleClick
            | BitmapEditorCommand::SyncCamera
            | BitmapEditorCommand::ClearPins
            | BitmapEditorCommand::PickColor { .. }
            | BitmapEditorCommand::FillRegion { .. } => return None,
        })
    }

    fn render_bodies(body_key: &str, doc: &ArtifactView<'_, BitmapSnapshot>, cfg: &ConfigView<'_, NoConfig>, transient: &BitmapTransient, tool_run: Option<semio_plugin::OriginalToolRunView<'_>>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let locale = view_state.locale;
        match body_key {
            artifact_panel::WFC_BITMAP_BODY_ARTIFACT => artifact_panel::render(doc.snapshot, view_state).map(semio_plugin::built_to_component_tree),
            input::BODY_KEY => input::render(doc.snapshot, &input::config::current(cfg), locale).map(semio_plugin::built_to_component_tree),
            output::BODY_KEY => match semio_plugin::WindowResourceRequests::scene(view_state, body_key) {
                Some(requests) => output::render_with_resources(doc.snapshot, transient, &output::config::current(cfg), tool_run, doc.render_operation_ref().map(|operation| operation.canonical_base_revision), locale, &requests),
                None => output::render(doc.snapshot, transient, &output::config::current(cfg), tool_run, doc.render_operation_ref().map(|operation| operation.canonical_base_revision), locale),
            }.map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }

    /// 🖌️ One `paint-stroke` dispatch through the dispatching window's gesture `slot`: the stroke's colour is the
    /// payload's, else the window's armed colour, refused when the palette has no such entry; the committed stroke is ONE
    /// edit stamped with its `TransactionRef` (plain without an admission seed — a render or test view), a stream tick or
    /// a cancel publishes nothing on the document. `interrupt` first drops a stroke a lost release left open
    /// (`captureLost`, zero trace). A stroke left open outside a window is refused: nothing would hold it.
    pub fn paint_stroke(command: &BitmapEditorCommand, doc: &ArtifactView<'_, BitmapSnapshot>, cfg: &ConfigView<'_, NoConfig>, slot: &semio_plugin::app::GestureSlot<BitmapMutation>, interrupt: bool) -> Result<Emit<BitmapMutation>, Fault> {
        let BitmapEditorCommand::PaintStroke { xs, ys, color, phase, reason } = command else { return Err(Fault::from("wfc-bitmap-command-unmapped")) };
        let phase = GesturePhase::parse(phase.as_deref(), reason.as_deref()).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.bitmap.stroke.phase-invalid"), "wfc.bitmap.stroke.phase-invalid"))?;
        if xs.len() != ys.len() {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.bitmap.stroke.points-invalid"), "wfc.bitmap.stroke.points-invalid"));
        }
        let color = color.unwrap_or_else(|| input::config::current(cfg).active_color);
        let open = !interrupt && slot.open().is_some();
        let opens = matches!(phase, GesturePhase::Once) || (!open && matches!(phase, GesturePhase::Stream | GesturePhase::Commit));
        if opens && color as usize >= doc.snapshot.input.palette.len() {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.bitmap.palette.unknown-color"), "wfc.bitmap.palette.unknown-color"));
        }
        if matches!(phase, GesturePhase::Once) && xs.is_empty() {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.bitmap.stroke.points-required"), "wfc.bitmap.stroke.points-required"));
        }
        let points = xs.iter().zip(ys).map(|(x, y)| BitmapStrokePoint { x: *x, y: *y }).collect();
        let seed = doc.operation_optional().map(|operation| operation.authoring_seed.as_str()).unwrap_or_default();
        if interrupt {
            slot.drive::<BitmapBrush>(None, BITMAP_PAINT_STROKE_VERB, GesturePhase::Abort(ToolAbortReason::CaptureLost), None, seed)?;
        }
        let committed = slot.drive::<BitmapBrush>(None, BITMAP_PAINT_STROKE_VERB, phase, Some(BrushToolRequest::on(doc.snapshot, points, color)), seed)?;
        if slot.window().is_empty() && slot.open().is_some() {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.bitmap.stroke.window-required"), "wfc.bitmap.stroke.window-required"));
        }
        Ok(semio_plugin::app::gesture_emit(committed, seed))
    }

    /// 🖱️ The `paint-stroke` a canvas pointer event on the input surface means for a window whose gesture slot holds an
    /// `open` stroke or not, in the window's armed colour, and whether a stroke a lost release left open is dropped first
    /// because a fresh press opens a new one. `None` when the event means nothing to the brush: zero trace, no write.
    pub fn pointer_stroke(pointer: &BitmapBrushPointer, snapshot: &BitmapSnapshot, open: bool) -> Option<(BitmapEditorCommand, bool)> {
        let stroke = bitmap_brush_pointer_stroke(pointer, snapshot.input.width, snapshot.input.height, open)?;
        let (xs, ys) = stroke.points.iter().map(|point| (point.x, point.y)).unzip();
        let (phase, reason) = match stroke.phase {
            GesturePhase::Once => (None, None),
            GesturePhase::Stream => (Some("stream"), None),
            GesturePhase::Commit => (Some("commit"), None),
            GesturePhase::Abort(reason) => (Some("abort"), Some(reason.as_str())),
        };
        Some((BitmapEditorCommand::PaintStroke { xs, ys, color: None, phase: phase.map(str::to_string), reason: reason.map(str::to_string) }, stroke.interrupt))
    }

    /// 🖱️ The press of a non-brush button or an output press. On the input surface the secondary button picks the colour under the pointer and the
    /// middle button floods the region; on the output surface the primary press unpins a pinned cell or pins the finished preview's colour there.
    /// `None` for every other event, so the brush keeps its primary press.
    pub fn surface_click(command: &BitmapEditorCommand, doc: &ArtifactView<'_, BitmapSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: Option<&semio_plugin::ViewModel>, preview: Option<(&BitmapTransient, &[u8; 32])>) -> Result<Option<Emit<BitmapMutation>>, Fault> {
        let BitmapEditorCommand::CanvasPointerDown { surface_id, world_x: Some(world_x), world_y: Some(world_y), button } = command else { return Ok(None) };
        if !world_x.is_finite() || !world_y.is_finite() || *world_x < 0.0 || *world_y < 0.0 {
            return Ok(None);
        }
        let (x, y) = (world_x.floor() as u32, world_y.floor() as u32);
        if input::owns_surface(surface_id) && matches!(button, 1 | 2) {
            if x >= doc.snapshot.input.width || y >= doc.snapshot.input.height {
                return Ok(None);
            }
            return match button {
                2 => Self::pick_color(doc, cfg, view_state, x, y),
                _ => Self::fill_region(doc, cfg, x, y, None),
            }.map(Some);
        }
        if output::owns_surface(surface_id) && *button == 0 {
            if x >= doc.snapshot.output.width || y >= doc.snapshot.output.height {
                return Ok(None);
            }
            if crate::schema::snapshot::pin_index(doc.snapshot, x, y).is_some() {
                return Ok(Some(Emit::mutations(vec![unpin_pixel(x, y)])));
            }
            let (transient, revision) = preview.ok_or_else(|| pin_solution::preview_fault("unavailable"))?;
            let pixels = crate::standards::v1::subsets::any::io::text::snapshot::decode_base64(pin_solution::preview_pixels(doc.snapshot, transient, revision)?).ok_or_else(|| pin_solution::preview_fault("unavailable"))?;
            let color = pixels.get(y as usize * doc.snapshot.output.width as usize + x as usize).copied().ok_or_else(|| pin_solution::preview_fault("extent"))?;
            return Ok(Some(Emit::mutations(vec![pin_pixel(x, y, u32::from(color))])));
        }
        Ok(None)
    }

    /// 💧️ Arms the colour of input cell `(x, y)`; a cell outside the sample is refused by name.
    fn pick_color(doc: &ArtifactView<'_, BitmapSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: Option<&semio_plugin::ViewModel>, x: u32, y: u32) -> Result<Emit<BitmapMutation>, Fault> {
        let color = doc.snapshot.input.cell(x, y).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.bitmap.input.cell-outside"), "wfc.bitmap.input.cell-outside"))?;
        Self::set_active_color(doc, cfg, view_state, u32::from(color))
    }

    /// 🪣️ One `set-input-pixels` over the bounding box of the flooded region; nothing when the region already holds the colour.
    fn fill_region(doc: &ArtifactView<'_, BitmapSnapshot>, cfg: &ConfigView<'_, NoConfig>, x: u32, y: u32, color: Option<u32>) -> Result<Emit<BitmapMutation>, Fault> {
        let color = color.unwrap_or_else(|| input::config::current(cfg).active_color);
        if color as usize >= doc.snapshot.input.palette.len() {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.bitmap.palette.unknown-color"), "wfc.bitmap.palette.unknown-color"));
        }
        let fill = doc.snapshot.input.flood_region(x, y, color as u8).ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.bitmap.input.cell-outside"), "wfc.bitmap.input.cell-outside"))?;
        Ok(match fill {
            Some((rx, ry, width, height, pixels)) => Emit::mutations(vec![set_input_pixels(rx, ry, width, height, pixels)]),
            None => Emit::default(),
        })
    }

    /// 🎨️ The active brush colour is per-window-instance state: refused outright when the index is
    /// not a real palette entry, so a pane can never arm a colour the document does not have.
    fn set_active_color(doc: &ArtifactView<'_, BitmapSnapshot>, _cfg: &ConfigView<'_, NoConfig>, view_state: Option<&semio_plugin::ViewModel>, index: u32) -> Result<Emit<BitmapMutation>, Fault> {
        if index as usize >= doc.snapshot.input.palette.len() {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.bitmap.palette.unknown-color"), "wfc.bitmap.palette.unknown-color"));
        }
        let view = view_state.ok_or_else(|| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.bitmap.window.view-required"), "wfc.bitmap.window.view-required"))?;
        let mutation: WindowConfigMutation = input::config::addressed(view, input::config::BitmapInputWindowConfigMutation::SetActiveColor { color: index })?;
        Ok(Emit { window_config_mutations: vec![mutation], ..Default::default() })
    }
}
//#endregion 🔖️Editor

#[cfg(test)]
#[path = "🧪️tests/🔬️render-source/🦀️.rs"]
mod render_source_tests;
