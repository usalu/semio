//! ⚡️ Accessible Energy simulation window: the editable run settings and the state of the energy
//! simulation tool run as the framework ledger reports it (`ArtifactView::tool_run`). Progress, the
//! step log with the published quality tiers and the start/pause/step/abort/finalize buttons are the
//! framework ToolRun panel's (`📋️tool-run-contract.md` §2.5, §4.1); this window never keeps run state of
//! its own. Every plugin label is authored in English and German with no default; framework labels come
//! from the framework table for the OS-owned locale.

use crate::editor_config::EnergyModelConfig;
use semio_framework_artifact_reference::io::text::artifact_reference::ArtifactReferenceText;
use semio_plugin::plugin_app_close_prelude::{Buildable,HasBase,HasChildren,InputKind};
use crate::tools;
use crate::editor_config::ResultField;
use crate::editor_config::display_units::{Dimension, UnitSystem};
use crate::session::{denver_summary, results_staleness, run_record, EnergyResultsStaleness, EnergyRunRecord, EnergyRunSettings, EnergySimulationRunReason, EnergyWeatherSource, WeatherSummary};
use semio_plugin::app::{TreeNodeView, TreeView, TreeWindowKit, WindowKit};
use semio_plugin::ActionArgDef;
use semio_plugin::ActionArgOption;
use semio_plugin::CommandDefinition;
use semio_plugin::ActionKind;
use semio_plugin::BuiltNode;
use semio_plugin::InteractiveJobClassification;
use semio_ui_locale::Locale;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::SurfaceKind;
use semio_plugin::OriginalToolRunView as ToolRunView;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_framework_tool_run::{ToolRunAction, ToolRunState};

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "energy.simulation";
pub const BODY_KEY: &str = "energy.simulation";
pub const SET_SETTINGS_ACTION_ID: &str = semio_s_artifact_energy_model_editor_commands::SET_SIMULATION_SETTINGS_ACTION_ID;
pub const SET_RESULT_FIELD_ACTION_ID: &str = semio_s_artifact_energy_model_editor_commands::SET_RESULT_FIELD_ACTION_ID;
pub const SET_UNIT_SYSTEM_ACTION_ID: &str = semio_s_artifact_energy_model_editor_commands::SET_UNIT_SYSTEM_ACTION_ID;
//#endregion 🔖️Constants

#[path = "🫧️transient/🦀️.rs"]
pub mod transient;
#[path = "🌦️epw-binding/🦀️.rs"]
pub mod epw_binding;
#[path = "🧭️getting-started/🦀️.rs"]
mod getting_started;

//#region 🔖️Definition
/// ⚙️ The config verb this window owns: it publishes the run settings into the config store, whose
/// generation change the framework applies to a live run as its `reconfigure: restart` policy.
pub fn settings_command() -> CommandDefinition {
    let mut action = CommandDefinition::bounded_catalog(SET_SETTINGS_ACTION_ID, LocalizedLabel::native("Set simulation settings", "Simulationseinstellungen setzen"), "settings", ActionKind::View).with_args(vec![
        ActionArgDef::slider("zoneTimestepMinutes", LocalizedLabel::native("Zone timestep (min)", "Zonen-Zeitschritt (min)"), 1.0, 60.0).required(),
        ActionArgDef::slider("systemTimestepMinutes", LocalizedLabel::native("System timestep (min)", "Anlagen-Zeitschritt (min)"), 1.0, 60.0).required(),
        ActionArgDef::slider("warmupDays", LocalizedLabel::native("Warmup days", "Einschwingtage"), 0.0, 365.0).required(),
    ]);
    action.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
    action
}

/// 🎨️ The second config verb this window owns: which published per-surface field the 3d model window
/// colours by. Shaped exactly like `set-simulation-settings` — an `ActionKind::View` reducing to a
/// config-store mutation — but it touches no pointer in `ENERGY_SIMULATION_RUN_SETTINGS`, so a
/// recolour never restarts a live run.
pub fn result_field_command() -> CommandDefinition {
    let options = ResultField::ALL
        .iter()
        .map(|field| {
            ActionArgOption::new(
                field.id(),
                match field {
                    ResultField::ConductionLoss => LocalizedLabel::native("Conduction loss", "Transmissionsverlust"),
                    ResultField::ConductionGain => LocalizedLabel::native("Conduction gain", "Transmissionsgewinn"),
                    ResultField::SolarTransmitted => LocalizedLabel::native("Solar transmitted", "Solare Transmission"),
                    ResultField::SolarAbsorbed => LocalizedLabel::native("Solar absorbed", "Solare Absorption"),
                },
            )
        })
        .collect();
    let mut action = CommandDefinition::bounded_catalog(SET_RESULT_FIELD_ACTION_ID, LocalizedLabel::native("Set result field", "Ergebnisfeld setzen"), "appearance", ActionKind::View)
        .with_args(vec![ActionArgDef::select("field", LocalizedLabel::native("Coloured by", "Eingefärbt nach"), options).required()]);
    action.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
    action
}

/// 📏️ The unit system values are shown and typed in: a local display preference, never a document edit.
pub fn unit_system_command() -> CommandDefinition {
    let options = crate::editor_config::display_units::UnitSystem::ALL
        .iter()
        .map(|system| ActionArgOption::new(system.id(), LocalizedLabel::native(system.label(semio_ui_locale::Locale::En), system.label(semio_ui_locale::Locale::De))))
        .collect();
    let mut action = CommandDefinition::bounded_catalog(SET_UNIT_SYSTEM_ACTION_ID, LocalizedLabel::native("Set units", "Einheiten setzen"), "appearance", ActionKind::View)
        .with_args(vec![ActionArgDef::select("system", LocalizedLabel::native("Units", "Einheiten"), options).required()]);
    action.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
    action
}

/// 📅️ The one DOCUMENT verb this window owns. The run period is model data, so it is an
/// `ActionKind::Mutation` reduced through the field-granular `change-run-period-*` kinds — declared HERE because
/// this window is where it is rendered and edited.
pub fn run_period_command() -> CommandDefinition {
    let mut action = CommandDefinition::bounded_catalog(crate::editor_commands::SET_RUN_PERIOD_ACTION_ID, LocalizedLabel::native("Set run period", "Simulationszeitraum setzen"), "document", ActionKind::Mutation).with_args(vec![
        ActionArgDef::slider("startMonth", LocalizedLabel::native("Start month", "Startmonat"), 1.0, 12.0).required(),
        ActionArgDef::slider("startDay", LocalizedLabel::native("Start day", "Starttag"), 1.0, 31.0).required(),
        ActionArgDef::slider("endMonth", LocalizedLabel::native("End month", "Endmonat"), 1.0, 12.0).required(),
        ActionArgDef::slider("endDay", LocalizedLabel::native("End day", "Endtag"), 1.0, 31.0).required(),
    ]);
    action.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
    action
}

pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Energy simulation", "Energiesimulation"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::BlockList,
        icon_id: "activity".into(),
        options: WindowOptions::default(),
        actions: vec![epw_binding::import_weather_action(), epw_binding::capture_weather_action()],
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: Some(<EnergyModelConfig as pack::snapshot::ArtifactDsl>::envelope_id().into()),
        artifact_snapshot_schema: Some(crate::snapshot::ENERGY_MODEL_DOCUMENT_SCHEMA.into()),
        input_event_schema: None,
        output_schema: Some(crate::session::ENERGY_SIMULATION_RUN_SCHEMA.into()),
        capabilities: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🗣️Language
/// 🗣️ Picks one of the two authored languages for the OS-owned locale.
fn say(locale: Locale, en: &'static str, de: &'static str) -> &'static str {
    if locale == Locale::De {
        de
    } else {
        en
    }
}

/// 🏁️ What the run's state means for the simulation result, beside the framework state label.
fn result_text(state: ToolRunState, locale: Locale) -> &'static str {
    match state {
        ToolRunState::Starting | ToolRunState::Running | ToolRunState::Paused => say(locale, "Quality tiers publish into the run steps as they complete", "Qualitätsstufen erscheinen nach Abschluss in den Laufschritten"),
        ToolRunState::Complete => say(locale, "The final result is ready to finalize", "Das Endergebnis ist bereit zum Abschließen"),
        ToolRunState::Finalizing | ToolRunState::Finalized => say(locale, "The final result is accepted; the simulation never writes the document", "Das Endergebnis ist übernommen; die Simulation schreibt nie ins Dokument"),
        ToolRunState::Aborting | ToolRunState::Aborted | ToolRunState::Faulted => say(locale, "No result was accepted", "Kein Ergebnis wurde übernommen"),
    }
}
//#endregion 🗣️Language

//#region 🔖️Render
fn leaf(id: impl Into<String>, label: String) -> TreeNodeView {
    TreeNodeView { id: id.into(), label, children: Vec::new() }
}

/// 🎛️ The editable run settings, rendered as addressable leaves so a keyboard user can read the current
/// values before invoking `set-simulation-settings`/`set-run-period` on them.
fn settings_nodes(settings: &EnergyModelConfig, run_period: &crate::snapshot::state::RunPeriod, weather: Option<&store::ArtifactLink>, locale: Locale) -> TreeNodeView {
    TreeNodeView {
        id: "energy-settings".into(),
        label: say(locale, "Run settings (editable)", "Laufeinstellungen (bearbeitbar)").to_string(),
        children: vec![
            leaf("energy-setting-zone-timestep", format!("{}: {} min", say(locale, "Zone timestep", "Zonen-Zeitschritt"), settings.zone_timestep_minutes)),
            leaf("energy-setting-system-timestep", format!("{}: {} min", say(locale, "System timestep", "Anlagen-Zeitschritt"), settings.system_timestep_minutes)),
            leaf("energy-setting-warmup-days", format!("{}: {}", say(locale, "Warmup days", "Einschwingtage"), settings.warmup_days)),
            leaf("energy-setting-run-period", format!("{}: {:02}-{:02} → {:02}-{:02}", say(locale, "Run period (month-day)", "Simulationszeitraum (Monat-Tag)"), run_period.start_month, run_period.start_day, run_period.end_month, run_period.end_day)),
            leaf("energy-setting-weather", format!("{}: {}", say(locale, "Weather", "Wetter"), weather_text(weather, locale))),
            leaf(
                "energy-setting-result-field",
                format!("{}: {}", say(locale, "Surfaces coloured by", "Flächen eingefärbt nach"), result_field_text(crate::editor_config::result_field(settings), locale)),
            ),
        ],
    }
}

fn source_text(source: EnergyWeatherSource, locale: Locale) -> String {
    source.label().resolve(semio_ui_locale::Terminology::Native, locale).to_string()
}

/// 🌦️ The selected source; a linked artifact also states its address and which revision a run captures.
fn weather_text(weather: Option<&store::ArtifactLink>, locale: Locale) -> String {
    let Some(link) = weather else { return say(locale, "No weather source selected", "Keine Wetterquelle gewählt").to_string() };
    let source = EnergyWeatherSource::of(link);
    if source != EnergyWeatherSource::Linked {
        return source_text(source, locale);
    }
    let pin = match &link.pin {
        store::LinkPin::Head => say(locale, "capture target head at run start", "Zielstand beim Laufstart erfassen").to_string(),
        store::LinkPin::Checkpoint { id } => format!("{} {id}", say(locale, "Checkpoint", "Prüfpunkt")),
        store::LinkPin::Snapshot { blob } => format!("{} {}", say(locale, "Snapshot", "Momentaufnahme"), blob.hash),
    };
    format!("{} · {} · {pin}", source_text(source, locale), link.target.to_uri())
}

fn month_day((month, day): (u8, u8)) -> String {
    format!("{month:02}-{day:02}")
}

/// 🔭️ Place, coverage, temperature and sun of one weather file.
fn summary_nodes(summary: &WeatherSummary, system: UnitSystem, locale: Locale) -> Vec<TreeNodeView> {
    let degrees = |celsius: f64| system.convert(Dimension::Temperature, celsius);
    let temperature = system.symbol(Dimension::Temperature);
    let sun = |kwh_m2: f64| system.convert(Dimension::EnergyPerArea, kwh_m2);
    let months = summary.monthly_mean_dry_bulb_c.iter().enumerate().filter_map(|(index, mean)| mean.map(|mean| format!("{:02}: {:.1}", index + 1, degrees(mean)))).collect::<Vec<_>>().join(" · ");
    vec![
        leaf("energy-weather-location", format!("{}: {}", say(locale, "Location", "Standort"), summary.location)),
        leaf("energy-weather-coordinates", format!("{}: {:.2}°, {:.2}° · {} {:.0} {} · UTC{:+}", say(locale, "Latitude, longitude", "Breite, Länge"), summary.latitude_deg, summary.longitude_deg, say(locale, "elevation", "Höhe"), system.convert(Dimension::Length, summary.elevation_m), system.symbol(Dimension::Length), summary.time_zone_hours)),
        leaf("energy-weather-coverage", format!("{}: {} {} · {} – {}", say(locale, "Coverage (month-day)", "Zeitraum (Monat-Tag)"), summary.hours, say(locale, "hours", "Stunden"), month_day(summary.first_month_day), month_day(summary.last_month_day))),
        leaf("energy-weather-temperature", format!("{}: {:.1} / {:.1} / {:.1} {temperature}", say(locale, "Dry bulb mean / minimum / maximum", "Trockentemperatur Mittel / Minimum / Maximum"), degrees(summary.mean_dry_bulb_c), degrees(summary.minimum_dry_bulb_c), degrees(summary.maximum_dry_bulb_c))),
        leaf("energy-weather-monthly", format!("{} ({temperature}): {months}", say(locale, "Monthly mean dry bulb", "Monatsmittel Trockentemperatur"))),
        leaf("energy-weather-solar", format!("{}: {:.0} / {:.0} {}", say(locale, "Sun, direct normal / diffuse horizontal", "Sonne, direkt normal / diffus horizontal"), sun(summary.direct_normal_kwh_m2), sun(summary.diffuse_horizontal_kwh_m2), system.symbol(Dimension::EnergyPerArea))),
    ]
}

/// 📈️ The values a run recorded from its weather file.
fn recorded_nodes(record: &EnergyRunRecord, system: UnitSystem, locale: Locale) -> Vec<TreeNodeView> {
    let Some(weather) = record.weather else { return Vec::new() };
    let mut nodes = vec![leaf("energy-weather-used", format!("{}: {}", say(locale, "Weather used by this run", "Von diesem Lauf verwendetes Wetter"), source_text(weather.source, locale)))];
    if let (Some(hours), Some(latitude), Some(longitude), Some(elevation)) = (weather.hours, weather.latitude_deg, weather.longitude_deg, weather.elevation_m) {
        nodes.push(leaf("energy-weather-used-place", format!("{hours} {} · {latitude:.2}°, {longitude:.2}° · {:.0} {}", say(locale, "hours", "Stunden"), system.convert(Dimension::Length, elevation), system.symbol(Dimension::Length))));
    }
    if let (Some(mean), Some(minimum), Some(maximum)) = (weather.mean_dry_bulb_c, weather.minimum_dry_bulb_c, weather.maximum_dry_bulb_c) {
        let [mean, minimum, maximum] = [mean, minimum, maximum].map(|celsius| system.convert(Dimension::Temperature, celsius));
        nodes.push(leaf("energy-weather-used-statistics", format!("{}: {mean:.1} / {minimum:.1} / {maximum:.1} {}", say(locale, "Dry bulb mean / minimum / maximum", "Trockentemperatur Mittel / Minimum / Maximum"), system.symbol(Dimension::Temperature))));
    }
    if let Some(direct) = weather.direct_normal_kwh_m2 {
        let direct = system.convert(Dimension::EnergyPerArea, direct);
        nodes.push(leaf("energy-weather-used-solar", format!("{}: {direct:.0} {}", say(locale, "Sun, direct normal", "Sonne, direkt normal"), system.symbol(Dimension::EnergyPerArea))));
    }
    nodes
}

/// 🔍️ What is known about the selected source before and after a run.
fn preview_nodes(weather: Option<&store::ArtifactLink>, portable: Option<&crate::snapshot::portable_weather::PortableWeather>, station: Option<&epw_binding::Station>, record: &EnergyRunRecord, document_changed: bool, system: UnitSystem, locale: Locale) -> Option<TreeNodeView> {
    let source = EnergyWeatherSource::of(weather?);
    let linked_summary = station.and_then(epw_binding::Station::weather_summary);
    let mut children = match source {
        EnergyWeatherSource::Linked if linked_summary.is_some() => summary_nodes(linked_summary.as_ref().unwrap(), system, locale),
        EnergyWeatherSource::DenverTmy3 => denver_summary().map(|summary| summary_nodes(summary, system, locale)).unwrap_or_default(),
        EnergyWeatherSource::Linked if !document_changed && record.weather.is_some_and(|used| used.source == source) => recorded_nodes(record, system, locale),
        EnergyWeatherSource::Linked if portable.is_some() => Vec::new(),
        EnergyWeatherSource::Linked => vec![leaf("energy-weather-preview-pending", say(locale, "The station of this artifact has not been read yet", "Die Station dieses Artefakts ist noch nicht gelesen").to_string())],
        _ => vec![leaf("energy-weather-preview-synthetic", say(locale, "Generated test conditions without a weather file; results do not describe a real place", "Erzeugte Testbedingungen ohne Wetterdatei; die Ergebnisse beschreiben keinen realen Ort").to_string())],
    };
    if source == EnergyWeatherSource::Linked {
        if linked_summary.is_none() {
            if let Some(name) = portable.and_then(crate::session::portable_station_name) {
                children.insert(0, leaf("energy-weather-location", format!("{}: {name}", say(locale, "Location", "Standort"))));
            }
        }
        let storage = if portable.is_some() {
            say(locale, "Weather file included in this model", "Wetterdatei ist in diesem Modell enthalten")
        } else {
            say(locale, "Keep the separate weather file to use this model on another device", "Bewahren Sie die separate Wetterdatei auf, um das Modell auf einem anderen Gerät zu nutzen")
        };
        children.push(leaf("energy-weather-storage", storage.into()));
    }
    Some(TreeNodeView { id: "energy-weather-preview".into(), label: say(locale, "Weather preview", "Wettervorschau").into(), children })
}

/// 🚨️ Whether a run can start and whether the finished one still describes the document.
fn status_node(weather: Option<&store::ArtifactLink>, staleness: EnergyResultsStaleness, locale: Locale) -> Option<TreeNodeView> {
    if staleness.outdated() {
        let changed = match (staleness.document, staleness.settings) {
            (true, true) => say(locale, "model or weather and run settings changed", "Modell oder Wetter und Laufeinstellungen geändert"),
            (true, false) => say(locale, "model or weather changed", "Modell oder Wetter geändert"),
            _ => say(locale, "run settings changed", "Laufeinstellungen geändert"),
        };
        return Some(leaf("energy-results-outdated", format!("{}: {changed}", say(locale, "Results are outdated", "Ergebnisse sind veraltet"))));
    }
    weather.is_none().then(|| leaf("energy-weather-required", say(locale, "A weather source is required before a run: choose one below", "Vor einem Lauf ist eine Wetterquelle nötig: unten wählen").to_string()))
}

/// 🏡️ The localized name of the field the 3d model window currently colours by.
fn result_field_text(field: ResultField, locale: Locale) -> &'static str {
    match field {
        ResultField::ConductionLoss => say(locale, "Conduction loss", "Transmissionsverlust"),
        ResultField::ConductionGain => say(locale, "Conduction gain", "Transmissionsgewinn"),
        ResultField::SolarTransmitted => say(locale, "Solar transmitted", "Solare Transmission"),
        ResultField::SolarAbsorbed => say(locale, "Solar absorbed", "Solare Absorption"),
    }
}

/// 🚦️ The run as the framework ledger reports it: its localized state and the identity the framework
/// panel's buttons carry.
fn run_nodes(run: Option<ToolRunView<'_>>, record: &EnergyRunRecord, locale: Locale) -> TreeNodeView {
    let Some(run) = run.filter(|run| run.tool_id == tools::simulation::TOOL_ID) else {
        return TreeNodeView {
            id: "energy-simulation-live-region".into(),
            label: say(locale, "No energy simulation run", "Kein Energiesimulationslauf").into(),
            children: vec![leaf("energy-simulation-start-hint", format!("{} — {}", ToolRunAction::Start.chord(), ToolRunAction::Start.label().text(locale)))],
        };
    };
    let mut node = TreeNodeView {
        id: "energy-simulation-live-region".into(),
        label: run.state.label().text(locale).into(),
        children: vec![
            leaf("energy-run", format!("{}: {} · {}: {}", say(locale, "Run", "Lauf"), run.identity.id.run, say(locale, "Generation", "Generation"), run.identity.generation)),
            leaf("energy-result", format!("{}: {}", say(locale, "Result", "Ergebnis"), result_text(run.state, locale))),
            meter_node(&run, crate::session::EnergySimulationRunCounter::HeatingWh, "energy-meter-heating", say(locale,"Heating","Heizen"), locale),
            meter_node(&run, crate::session::EnergySimulationRunCounter::CoolingWh, "energy-meter-cooling", say(locale,"Cooling","Kühlen"), locale),
            meter_node(&run, crate::session::EnergySimulationRunCounter::FacilityElectricityWh, "energy-meter-facility", say(locale,"Facility electricity","Anlagenelektrizität"), locale),
        ],
    };
    if let Some(weather) = record.weather {
        node.children.push(leaf("energy-run-weather", format!("{}: {}", say(locale, "Weather used", "Verwendetes Wetter"), source_text(weather.source, locale))));
    }
    let problem = run.progress.steps.original_steps().iter().rev().filter_map(|step| EnergySimulationRunReason::from_code(step.reason)).find(|reason| matches!(reason, EnergySimulationRunReason::WeatherNotOpen | EnergySimulationRunReason::WeatherUnresolved | EnergySimulationRunReason::WeatherUnreadable | EnergySimulationRunReason::WeatherChronology | EnergySimulationRunReason::WeatherRunHourMissing));
    if let Some(reason) = problem {
        node.children.push(leaf("energy-run-weather-problem", reason.template().resolve(semio_ui_locale::Terminology::Native, locale).to_string()));
    }
    node
}

/// ⌨️ The framework chords that drive the run, rendered rather than assumed.
fn keyboard_node(locale: Locale) -> TreeNodeView {
    let actions = [ToolRunAction::Start, ToolRunAction::Pause, ToolRunAction::Step, ToolRunAction::Abort, ToolRunAction::Finalize];
    TreeNodeView {
        id: "energy-keyboard-help".into(),
        label: say(locale, "Keyboard", "Tastatur").into(),
        children: actions.iter().map(|action| leaf(format!("energy-keyboard-{}", action.id()), format!("{} — {}", action.chord(), action.label().text(locale)))).collect(),
    }
}

/// 🪟️ The whole window. With no run the settings are still shown and editable, so a user can configure
/// the run before starting it. `revision` is the document revision this frame renders.
pub fn render(run: Option<ToolRunView<'_>>, settings: &EnergyModelConfig, run_period: &crate::snapshot::state::RunPeriod, weather: Option<&store::ArtifactLink>, portable: Option<&crate::snapshot::portable_weather::PortableWeather>, revision: Option<[u8; 32]>, station: &transient::EnergySimulationWindowTransient, locale: Locale) -> BuiltNode {
    let selected_capture = portable.filter(|capture| capture.selected_by(weather));
    let station = match selected_capture {
        Some(_) => weather.zip(revision).and_then(|(link, revision)| {
            let capture = station.captured_station.as_ref()?;
            (capture.revision == revision && capture.station.link == semio_framework_pack_json::to_json_string(link)).then(|| capture.station.clone())
        }),
        None => epw_binding::Station::of(station, weather),
    };
    let run = run.filter(|run| run.tool_id == tools::simulation::TOOL_ID);
    let record = run.map(|run| run_record(run.progress)).unwrap_or_default();
    let current = EnergyRunSettings { zone_timestep_minutes: settings.zone_timestep_minutes, system_timestep_minutes: settings.system_timestep_minutes, warmup_days: settings.warmup_days };
    let staleness = run.map(|run| results_staleness(run.state, run.identity.base_revision, revision, &record, current)).unwrap_or_default();
    let busy = run.is_some_and(|run| !run.state.is_terminal());
    let roots = run.is_none().then(|| getting_started::node(locale)).into_iter().chain(status_node(weather, staleness, locale)).chain([run_nodes(run, &record, locale), settings_nodes(settings, run_period, weather, locale)]).chain(preview_nodes(weather, selected_capture, station.as_ref(), &record, staleness.document, crate::editor_config::unit_system(settings), locale)).chain([keyboard_node(locale)]).collect();
    let mut tree = TreeWindowKit::render(&TreeView { roots }).unwrap_or_else(|_| semio_plugin::built_text_node(semio_ui_locale::Label::data("Energy simulation UI unavailable")).expect("static label is valid"));
    if let Ok(mut section) = weather_section(weather, portable, staleness, run.is_none(), run.is_some_and(|run| run.state.is_terminal()), station.as_ref(), locale) {
        for child in tree.children.iter_mut() {
            std::mem::swap(child, &mut section);
        }
        tree.children.try_push(section).expect("the weather section fits the authored simulation tree");
    }
    announce_run(&mut tree, busy);
    tree
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

/// 📢️ The native accessibility record drives actual live announcements and busy attributes.
fn announce_run(node: &mut BuiltNode, busy: bool) {
    if node.key.as_str() == "energy-simulation-live-region" {
        node.accessibility.live = semio_plugin::plugin_app_close_prelude::Liveness::Polite;
        if busy { node.activity = semio_plugin::plugin_app_close_prelude::Activity::Loading; }
        return;
    }
    for child in node.children.iter_mut() { announce_run(child, busy); }
}

/// 🎛️ A one-argument UI payload.
fn argument(key: &str, value: &str) -> semio_plugin::UiAssemblyResult<semio_ui_contract::UiValue> {
    use semio_plugin::{PluginAssemblyError, UiMapBuilder, UiText};
    let refusal = || PluginAssemblyError::new("energy.weather.control", "Weather artifact controls exceed their native UI extent");
    let mut map = UiMapBuilder::try_new().ok_or_else(refusal)?;
    map.push(key.to_string(), semio_ui_contract::UiValue::Text(UiText::try_from_str(value).ok_or_else(refusal)?)).map_err(|_| refusal())?;
    Ok(semio_ui_contract::UiValue::Map(map.finish()))
}

/// 🌦️ Built-in choices, the artifact address, import and clear use the document's ordinary mutation history; a rerun is offered
/// once results are outdated.
fn weather_controls(weather: Option<&store::ArtifactLink>, portable: Option<&crate::snapshot::portable_weather::PortableWeather>, staleness: EnergyResultsStaleness, idle: bool, finished: bool, station: Option<&epw_binding::Station>, locale: Locale) -> semio_plugin::UiAssemblyResult<Vec<BuiltNode>> {
    use crate::editor_commands::{energy_model_action, ui_label, CLEAR_WEATHER_FILE_ACTION_ID, SELECT_WEATHER_FILE_ACTION_ID};
    use semio_plugin::{PluginAssemblyError, Trigger, UiText};
    let refusal = || PluginAssemblyError::new("energy.weather.control", "Weather artifact controls exceed their native UI extent");
    let mut controls = Vec::new();
    let selected_capture = portable.is_some_and(|capture| capture.selected_by(weather));
    if (idle || finished || staleness.outdated()) && (selected_capture || !station.is_some_and(epw_binding::Station::blocks_run)) {
        let action = energy_model_action(ToolRunAction::Start.id(), Some(argument(semio_framework_tool_run::TOOL_RUN_ARG_TOOL_ID, tools::simulation::TOOL_ID)?))?;
        let (id, label) = if idle { ("energy-run-start", say(locale, "Start simulation", "Simulation starten")) } else { ("energy-results-rerun", say(locale, "Run again", "Erneut simulieren")) };
        controls.push(semio_plugin::tree_item_with_action(id, ui_label(label)?, None, action)?);
    }
    controls.extend(epw_binding::station_controls(weather, station, selected_capture, locale)?);
    let selected = weather.map(EnergyWeatherSource::of);
    for source in EnergyWeatherSource::BUILT_IN {
        let (Some(id), Some(uri)) = (source.artifact_id(), source.uri()) else { continue };
        let mark = if selected == Some(source) { say(locale, " (selected)", " (gewählt)") } else { "" };
        let label = format!("{} {}{mark}", say(locale, "Use", "Verwenden:"), source_text(source, locale));
        controls.push(semio_plugin::tree_item_with_action(id, ui_label(&label)?, None, energy_model_action(SELECT_WEATHER_FILE_ACTION_ID, Some(argument("value", &uri)?))?)?);
    }
    let uri = weather.filter(|_| selected == Some(EnergyWeatherSource::Linked)).map(|link| link.target.to_uri()).unwrap_or_default();
    let value = UiText::try_from_str(&uri).ok_or_else(refusal)?;
    let address_label = say(locale, "EPW artifact address", "EPW-Artefaktadresse");
    let (action, _) = energy_model_action(SELECT_WEATHER_FILE_ACTION_ID, None)?;
    let input = semio_ui_contract::input(InputKind::Text).value(value).commit(UiText::try_from_str("blur").ok_or_else(refusal)?)
        .try_id("energy-weather-address-input").map_err(|_| refusal())?.try_label(address_label).map_err(|_| refusal())?
        .try_on(Trigger::Commit, action).map_err(|_| refusal())?.try_build().map_err(|_| refusal())?;
    controls.push(semio_ui_contract::tree_item(ui_label(address_label)?).try_id("energy-weather-address").map_err(|_| refusal())?.try_child(input).map_err(|_| refusal())?.try_build().map_err(|_| refusal())?);
    controls.push(epw_binding::import_tree_item(locale)?);
    let mut clear = semio_plugin::tree_item_with_action("energy-weather-clear", ui_label(say(locale, "Clear weather source", "Wetterquelle lösen"))?, None, energy_model_action(CLEAR_WEATHER_FILE_ACTION_ID, None)?)?;
    clear.disabled = weather.is_none() && portable.is_none();
    controls.push(clear);
    Ok(controls)
}

/// 🗂️ The controls as their own open section: a tree shows only what its sections hold.
fn weather_section(weather: Option<&store::ArtifactLink>, portable: Option<&crate::snapshot::portable_weather::PortableWeather>, staleness: EnergyResultsStaleness, idle: bool, finished: bool, station: Option<&epw_binding::Station>, locale: Locale) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    use crate::editor_commands::ui_label;
    let refusal = || semio_plugin::PluginAssemblyError::new("energy.weather.control", "Weather artifact controls exceed their native UI extent");
    let mut section = semio_ui_contract::tree_section(ui_label(say(locale, "Weather and run", "Wetter und Lauf"))?).default_open(true).try_id("energy-weather-controls").map_err(|_| refusal())?;
    for control in weather_controls(weather, portable, staleness, idle, finished, station, locale)? {
        section = section.try_child(control).map_err(|_| refusal())?;
    }
    section.try_build().map_err(|_| refusal())
}

/// 🧮️ Reads the numerical meter counter retained by the framework ledger without inventing a missing value.
fn meter_node(run:&ToolRunView,counter:crate::session::EnergySimulationRunCounter,id:&str,label:&str,locale:Locale)->TreeNodeView{
 let value=run.progress.counters.iter().find(|value|value.counter==counter.index()).map_or_else(||say(locale,"Pending","Ausstehend").to_string(),|value|format!("{}.{:03} kWh",value.value/1000,value.value%1000));
 leaf(id,format!("{label}: {value}"))
}
