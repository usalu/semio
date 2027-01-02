//! 🔁️ The verbs of parametric runs. The queue lives in the journal of the results window that started it; a beat
//! re-arms itself as a delayed host effect, asks the framework for the next parametric run once the previous one is
//! terminal, and dismisses every variant run it has read. While the queue runs, that window holds the normal
//! simulation back through the editor config. Only applying a variant writes the document, as one emission and so one
//! undo step.

use super::*;
use crate::editor_config::ChangeParametricHold;
use crate::editor_edit::windows::results::config::{EnergyResultsWindowConfig, ResultsViewState};
use crate::editor_edit::windows::results::parametric::ADVANCE_ACTION_ID;
use crate::editor_results::indexed::PayloadLedger;
use crate::editor_results::parametric::driver::{Driver, DriverRefusal, JournalFull, Turn, BEAT_MS};
use crate::editor_results::parametric::journal;
use crate::editor_results::report::{self, Comparable};
use crate::session::run_queue::{QueueEnd, RunStatus, Sighting};
use crate::session::run_record;
use crate::session::variation::{expand, validate, Parameter, Setting};
use semio_framework_tool_run::{ToolRunState, TOOL_RUN_ABORT_ACTION_ID, TOOL_RUN_ARG_GENERATION, TOOL_RUN_ARG_RUN_ID, TOOL_RUN_ARG_TOOL_ID, TOOL_RUN_ARG_WINDOW_ID, TOOL_RUN_DISMISS_ACTION_ID, TOOL_RUN_START_ACTION_ID};
use semio_plugin::{DslValue, OriginalToolRunView};

type Emission = Emit<EnergyModelMutation, EnergyModelConfigMutation, NoDraftMutation>;

/// 🪪️ The request every self-dispatched effect of the queue carries.
const REQUEST: u64 = 0x7061_7261;

pub(super) fn handles(command: &EnergyModelEditorCommand) -> bool {
    matches!(
        command,
        EnergyModelEditorCommand::StartParametricRuns
            | EnergyModelEditorCommand::AdvanceParametricRun { .. }
            | EnergyModelEditorCommand::CancelParametricRuns { .. }
            | EnergyModelEditorCommand::ApplyParametricVariant { .. }
            | EnergyModelEditorCommand::DiscardParametricRuns
    )
}

/// 🗂️ The entities a parametric input can address, read as engine rows.
pub(super) fn catalog(snapshot: &EnergyModelSnapshot) -> Result<crate::model::Model, Fault> {
    let latch = crate::snapshot::state::ProjectionFault::default();
    let view = snapshot.model.read();
    let rows = view.rows(&latch);
    let catalog = crate::model::Model {
        materials: rows.materials.iter().collect(),
        fenestrations: rows.fenestrations.iter().collect(),
        infiltrations: rows.infiltrations.iter().collect(),
        lighting: rows.lighting.iter().collect(),
        equipment: rows.equipment.iter().collect(),
        ..Default::default()
    };
    latch.finish().map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("energy.model.projection"), error.to_string()))?;
    Ok(catalog)
}

fn sighting(run: Option<OriginalToolRunView<'_>>, view: &ResultsViewState) -> Option<Sighting<Comparable>> {
    let run = run.filter(|run| run.tool_id == crate::editor_edit::tools::parametric::TOOL_ID)?;
    let outcome = matches!(run.state, ToolRunState::Complete | ToolRunState::Finalizing | ToolRunState::Finalized)
        .then(|| run.payload.and_then(PayloadLedger::new).and_then(|source| crate::results_ledger::LedgerFigures::read(&source).map(|figures| report::comparable(&figures, &source, &results_window::assumptions(view)))))
        .flatten();
    Some(Sighting { run: run.identity.id.run, tag: run_record(run.progress).variant, state: run.state, completed: run.progress.completed, total: run.progress.total, outcome })
}

/// 🔒️ A normal run the hold refused: it is dismissed so that it does not hide the queue's run in this window.
fn refused_normal(run: Option<OriginalToolRunView<'_>>) -> Option<u64> {
    run.filter(|run| run.tool_id == crate::editor_edit::tools::simulation::TOOL_ID && run.state.is_terminal() && run_record(run.progress).held_back).map(|run| run.identity.id.run)
}

fn effect(action: &str, arguments: Vec<(&str, DslValue)>, delay_ms: u32) -> semio_plugin::kernel::Effect {
    semio_plugin::kernel::Effect::DispatchAction { req: semio_plugin::RequestId(REQUEST), action: action.into(), args: Some(DslValue::object(arguments.into_iter().map(|(key, value)| (key.to_string(), value)).collect())), delay_ms }
}

fn running_refusal() -> Fault {
    refusal("energy.parametric.busy", "parametric runs are still in progress; cancel them or wait", "Parameterläufe sind noch unterwegs; abbrechen oder warten")
}

fn hold_mutations(held: &str, wanted: &str) -> Vec<EnergyModelConfigMutation> {
    if held == wanted {
        Vec::new()
    } else {
        vec![EnergyModelConfigMutation::ChangeParametricHold(ChangeParametricHold { window: wanted.to_string() })]
    }
}

/// 📤️ The journal when it changed, the hold when the queue starts or stops holding, and the effects.
fn publish(view_state: Option<&semio_plugin::ViewModel>, stored: &ResultsViewState, driver: &Driver, window: &str, held: &str, effects: Vec<semio_plugin::kernel::Effect>) -> Result<Emission, Fault> {
    let window_config_mutations = if driver.journal() == stored.parametric_journal { Vec::new() } else { vec![results_window::view_mutation(view_state, ResultsViewState { parametric_journal: driver.journal().to_string(), ..stored.clone() })?] };
    let wanted = if driver.queue().active() {
        window
    } else if held == window {
        ""
    } else {
        held
    };
    let config_mutations = hold_mutations(held, wanted);
    let mut window_bodies = Vec::new();
    if !window_config_mutations.is_empty() {
        window_bodies.push(results_window::BODY_KEY.into());
    }
    if !config_mutations.is_empty() {
        window_bodies.push(simulation::BODY_KEY.into());
    }
    Ok(Emit { window_config_mutations, config_mutations, effects, ui_scope: UiDirtyScope::Partial { window_bodies, panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false }, ..Default::default() })
}

/// ✍️ The leaves that write one run's settings into the document; unchanged values emit nothing.
fn apply_steps(model: &crate::snapshot::state::EnergyRowsView<'_>, settings: &[Setting]) -> Result<Vec<EnergyModelMutation>, Fault> {
    let mut steps = Vec::new();
    for setting in settings {
        let Setting { parameter, target, value } = *setting;
        let addressed = |id: EntityId| target.is_none_or(|target| target == id);
        let mut found = 0_usize;
        match parameter {
            Parameter::MaterialThickness => model.materials.iter().filter(|row| addressed(row.id)).for_each(|row| {
                found += 1;
                steps.extend(step_if(row.thickness_m != value, || crate::material_mutations::change_material_thickness(row.id, value)));
            }),
            Parameter::MaterialConductivity => model.materials.iter().filter(|row| addressed(row.id)).for_each(|row| {
                found += 1;
                steps.extend(step_if(row.conductivity_w_m_k != value, || crate::material_mutations::change_material_conductivity(row.id, value)));
            }),
            Parameter::WindowUValue => model.fenestrations.iter().filter(|row| addressed(row.id)).for_each(|row| {
                found += 1;
                steps.extend(step_if(row.u_value_w_m2k != value, || crate::glazing_mutations::change_fenestration_u_value(row.id, value)));
            }),
            Parameter::WindowShgc => model.fenestrations.iter().filter(|row| addressed(row.id)).for_each(|row| {
                found += 1;
                steps.extend(step_if(row.shgc != value, || crate::glazing_mutations::change_fenestration_shgc(row.id, value)));
            }),
            Parameter::NorthAxis => {
                found += 1;
                steps.extend(step_if(model.site.north_axis_deg != value, || crate::site_mutations::change_site_north_axis(value)));
            }
            Parameter::InfiltrationRate => model.infiltrations.iter().filter(|row| addressed(row.id)).for_each(|row| {
                found += 1;
                steps.extend(step_if(row.design_flow_ach != value, || crate::infiltration_mutations::change_infiltration_design_flow_ach(row.id, value)));
            }),
            Parameter::LightingPower => model.lighting.iter().filter(|row| addressed(row.id)).for_each(|row| {
                found += 1;
                steps.extend(step_if(row.watts_per_area != value, || crate::lighting_gain_emission_mutations::change_lighting_gain_watts_per_area(row.id, value)));
            }),
            Parameter::EquipmentPower => model.equipment.iter().filter(|row| addressed(row.id)).for_each(|row| {
                found += 1;
                steps.extend(step_if(row.watts_per_area != value, || crate::equipment_gain_mutations::change_equipment_gain_watts_per_area(row.id, value)));
            }),
        }
        if found == 0 {
            return Err(refusal("mutation.target-missing", "an element of this variant is no longer in the model", "ein Element dieser Variante ist nicht mehr im Modell"));
        }
    }
    Ok(steps)
}

fn run_effects(turn: Turn, shown: Option<OriginalToolRunView<'_>>, window: &str) -> Vec<semio_plugin::kernel::Effect> {
    let mut effects = Vec::new();
    let number = |run: u64| DslValue::String(run.to_string());
    if let (Some(run), Some(shown)) = (turn.abort, shown) {
        effects.push(effect(TOOL_RUN_ABORT_ACTION_ID, vec![(TOOL_RUN_ARG_RUN_ID, number(run)), (TOOL_RUN_ARG_GENERATION, DslValue::uint(u64::from(shown.identity.generation)))], 0));
    }
    if let Some(run) = turn.dismiss {
        effects.push(effect(TOOL_RUN_DISMISS_ACTION_ID, vec![(TOOL_RUN_ARG_RUN_ID, number(run))], 0));
    }
    if turn.start {
        effects.push(effect(TOOL_RUN_START_ACTION_ID, vec![(TOOL_RUN_ARG_TOOL_ID, DslValue::String(crate::editor_edit::tools::parametric::TOOL_ID.into())), (TOOL_RUN_ARG_WINDOW_ID, DslValue::String(window.to_string()))], 0));
    }
    effects
}

fn held_elsewhere(held: &str, window: &str) -> Result<(), Fault> {
    if held.is_empty() || held == window {
        Ok(())
    } else {
        Err(refusal("energy.parametric.busy", "another results window is running parametric runs", "ein anderes Ergebnisfenster führt gerade Parameterläufe aus"))
    }
}

fn full_journal(_: JournalFull) -> Fault {
    refusal("energy.parametric.journal-full", "the results window cannot record another parameter-run event", "das Ergebnisfenster kann kein weiteres Parameterlaufereignis speichern")
}

fn driver_refusal(error: DriverRefusal) -> Fault {
    match error {
        DriverRefusal::Journal(error) => full_journal(error),
        DriverRefusal::Settled => refusal("energy.parametric.settled", "this run is already settled", "dieser Lauf ist bereits abgeschlossen"),
        DriverRefusal::Queue(_) => running_refusal(),
    }
}

fn reduce_parametric(command: &EnergyModelEditorCommand, doc: &ArtifactView<'_, EnergyModelSnapshot>, view_state: Option<&semio_plugin::ViewModel>, stored: Option<&EnergyResultsWindowConfig>, held: &str) -> Result<Emission, Fault> {
    let required = || refusal("energy.results.window-required", "parametric runs require a results window", "Parameterläufe brauchen ein Ergebnisfenster");
    let open = view_state.ok_or_else(required)?;
    let window = open.window_id.clone().ok_or_else(required)?;
    if !open.window_instances.iter().any(|instance| instance.id == window && instance.window_kind_id == results_window::WINDOW_KIND_ID) {
        return match command {
            EnergyModelEditorCommand::CancelParametricRuns { run: None } => Ok(Emit { config_mutations: hold_mutations(held, ""), ..Default::default() }),
            _ => Err(required()),
        };
    }
    let view = results_window::stored(stored);
    let mut driver = Driver::new(&view.parametric_journal).map_err(full_journal)?;
    let shown = doc.original_tool_run();
    let seen = sighting(shown, &view);
    let beat = |delay_ms| effect(ADVANCE_ACTION_ID, vec![(TOOL_RUN_ARG_WINDOW_ID, DslValue::String(window.clone()))], delay_ms);
    match command {
        EnergyModelEditorCommand::StartParametricRuns => {
            held_elsewhere(held, &window)?;
            if driver.queue().active() {
                return Err(running_refusal());
            }
            if !doc.snapshot.weather_link.is_some() {
                return Err(refusal("energy.weather.required", "choose a weather source before starting the runs", "vor den Läufen eine Wetterquelle wählen"));
            }
            let model = catalog(doc.snapshot)?;
            let axes = journal::axes(&journal::drafts(&view.parametric_axes));
            let fault = match &axes {
                Ok(axes) => validate(axes, &model).into_iter().next(),
                Err(fault) => Some(*fault),
            };
            if let Some(fault) = fault {
                return Err(refusal("energy.parametric.inputs", fault.reason.message(semio_ui_locale::Locale::En), fault.reason.message(semio_ui_locale::Locale::De)).with_param("reason", fault.reason.code()));
            }
            let events = driver.queue().start(expand(&axes.unwrap_or_default()), doc.operation()?.canonical_base_revision).map_err(|_| running_refusal())?;
            driver.take(events).map_err(full_journal)?;
            publish(view_state, &view, &driver, &window, held, vec![beat(BEAT_MS)])
        }
        EnergyModelEditorCommand::AdvanceParametricRun { resume } => {
            let revision = doc.operation()?.canonical_base_revision;
            if *resume && driver.queue().end() == Some(QueueEnd::Superseded) {
                held_elsewhere(held, &window)?;
                driver.continue_with(revision).map_err(driver_refusal)?;
                return publish(view_state, &view, &driver, &window, held, vec![beat(BEAT_MS)]);
            }
            let turn = driver.advance(seen.as_ref(), revision, held == window, *resume).map_err(full_journal)?;
            let mut effects = run_effects(turn, shown, &window);
            if let Some(run) = refused_normal(shown) {
                effects.push(effect(TOOL_RUN_DISMISS_ACTION_ID, vec![(TOOL_RUN_ARG_RUN_ID, DslValue::String(run.to_string()))], 0));
            }
            if turn.again {
                effects.push(beat(BEAT_MS));
            }
            publish(view_state, &view, &driver, &window, held, effects)
        }
        EnergyModelEditorCommand::CancelParametricRuns { run } => {
            let turn = driver.cancel(run.map(|run| run as usize), seen.as_ref()).map_err(driver_refusal)?;
            publish(view_state, &view, &driver, &window, held, run_effects(turn, shown, &window))
        }
        EnergyModelEditorCommand::DiscardParametricRuns => {
            driver.discard().map_err(driver_refusal)?;
            publish(view_state, &view, &driver, &window, held, Vec::new())
        }
        EnergyModelEditorCommand::ApplyParametricVariant { run } => {
            if driver.queue().active() {
                return Err(running_refusal());
            }
            let index = *run as usize;
            let finished = matches!(driver.queue().runs().get(index), Some(RunStatus::Done(_)));
            let settings = driver
                .queue()
                .plan()
                .get(index)
                .filter(|settings| finished && !settings.is_empty())
                .ok_or_else(|| refusal("energy.parametric.not-a-variant", "only a finished variant can be applied", "nur eine fertige Variante lässt sich übernehmen"))?;
            let latch = crate::snapshot::state::ProjectionFault::default();
            let snapshot = doc.snapshot.model.read();
            let steps = apply_steps(&snapshot.rows(&latch), settings)?;
            latch.finish().map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("energy.model.projection"), error.to_string()))?;
            if steps.is_empty() {
                return Err(refusal("energy.parametric.unchanged", "the model already holds the values of this variant", "das Modell hat bereits die Werte dieser Variante"));
            }
            Ok(Emit { artifact_mutations: steps, ..Default::default() })
        }
        _ => Ok(Emit::default()),
    }
}

/// 📨️ `None` for every other command; both dispatch routes call this before the plain reducer.
pub(super) fn parametric_emit(command: &EnergyModelEditorCommand, doc: &ArtifactView<'_, EnergyModelSnapshot>, view_state: Option<&semio_plugin::ViewModel>, stored: Option<&EnergyResultsWindowConfig>, held: &str) -> Option<Result<Emission, Fault>> {
    handles(command).then(|| reduce_parametric(command, doc, view_state, stored, held).map_err(|fault| localized(fault, view_state.map(|view| view.locale))))
}
