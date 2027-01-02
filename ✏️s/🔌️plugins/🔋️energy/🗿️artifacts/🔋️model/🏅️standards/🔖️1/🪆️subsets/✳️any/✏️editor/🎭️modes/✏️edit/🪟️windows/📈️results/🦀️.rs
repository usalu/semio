//! 📈️ Energy model editor `results` window: the figures of the energy simulation run as a chart with its
//! table, one section at a time. The builders of `editor_results::report` own every figure; this window
//! chooses the section, binds the selections and never keeps run state of its own.

#![allow(async_fn_in_trait)]
#![allow(clippy::too_many_arguments)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_s_plugin_energy_engine_model as model;
extern crate semio_s_plugin_energy_engine_results as results;
extern crate semio_s_artifact_energy_model_session as session;
extern crate semio_s_artifact_energy_model_snapshot as snapshot;
extern crate semio_s_artifact_energy_model_editor_commands as editor_commands;
extern crate semio_s_artifact_energy_model_editor_config as editor_config;
extern crate semio_s_artifact_energy_model_editor_interaction as editor_interaction;
extern crate semio_s_artifact_energy_model_editor_results as editor_results;
#[cfg(test)]
extern crate semio_s_artifact_energy_model_examples as examples;

#[path = "🎚️config/🦀️.rs"]
pub mod config;

#[path = "🔎️variation-preview/🦀️.rs"]
mod variation_preview;

#[path = "🚨️findings/🦀️.rs"]
pub mod findings;

use crate::editor_commands::{energy_model_action, refusal, ui_label};
use crate::editor_config::EnergyModelConfig;
use crate::editor_interaction::catalogue::findings::cache::RevisionKey;
use crate::snapshot::EnergyModelSnapshot;
use crate::editor_results::indexed::PayloadLedger;
use crate::editor_results::report::{self, say, Assumptions, Comparable, Measure, Span, Table};
use crate::results::ledger::{Carrier, FactorKind, FactorSource, Factors, LedgerFigures, LedgerSource, FACTOR_CARRIERS};
use crate::session::{results_staleness, run_record, EnergyRunSettings};
use config::{EnergyResultsWindowConfig, EnergyResultsWindowConfigMutation, ResultsViewState, SetView, KEPT_BYTES};
use semio_plugin::plugin_app_close_prelude::{Buildable, HasBase, HasChildren, InputKind};
use semio_plugin::{tree_item_with_action, ActionArgDef, ActionDefinition, ActionKind, BuiltNode, InteractiveJobClassification, OriginalToolRunView as ToolRunView, PanelTreeBuilder, PluginAssemblyError, SurfaceKind, TreeWindows, Trigger, UiAssemblyResult, UiFixedList, UiMapBuilder, UiText, UiValue, WindowKindDefinition, WindowOptions};
use semio_plugin_window_kits::chart_kit::readout::{chart_readout_surface, chart_unit, ChartReadout};
use semio_plugin_window_kits::chart_kit::ChartView;
use semio_ui_contract as ui;
use semio_ui_locale::{Locale, LocalizedLabel};

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "energy.results";
pub const BODY_KEY: &str = "energy.results";
pub const SET_VIEW_ACTION_ID: &str = semio_s_artifact_energy_model_editor_commands::SET_RESULTS_VIEW_ACTION_ID;
pub const KEEP_RUN_ACTION_ID: &str = semio_s_artifact_energy_model_editor_commands::KEEP_RESULTS_RUN_ACTION_ID;
pub const DISCARD_RUNS_ACTION_ID: &str = semio_s_artifact_energy_model_editor_commands::DISCARD_RESULTS_RUNS_ACTION_ID;
pub const EXPORT_ACTION_ID: &str = semio_s_artifact_energy_model_editor_commands::EXPORT_RESULTS_ACTION_ID;
/// 🪟️ Rows of one table page; longer tables are paged, never cut.
pub const PAGE_ROWS: usize = 24;
/// 🧱️ The most runs kept for comparison.
pub const KEPT_RUNS: usize = 3;
const ROOT: &str = "energy.results";
//#endregion 🔖️Constants

/// 🗂️ The sections of the window, in the order the section selector offers them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Summary,
    Monthly,
    Electricity,
    ElectricityMonthly,
    Hourly,
    Duration,
    Balance,
    Peaks,
    Sizing,
    Comfort,
    Comparison,
    Notes,
    Prices,
    Factors,
    Environment,
    Variation,
}

impl Section {
    pub const ALL: [Self; 16] = [Self::Summary, Self::Monthly, Self::Electricity, Self::ElectricityMonthly, Self::Hourly, Self::Duration, Self::Balance, Self::Peaks, Self::Sizing, Self::Comfort, Self::Comparison, Self::Notes, Self::Prices, Self::Factors, Self::Environment, Self::Variation];

    pub fn id(self) -> &'static str {
        match self {
            Self::Summary => "summary",
            Self::Monthly => "monthly",
            Self::Electricity => "electricity",
            Self::ElectricityMonthly => "electricityMonthly",
            Self::Hourly => "hourly",
            Self::Duration => "duration",
            Self::Balance => "balance",
            Self::Peaks => "peaks",
            Self::Sizing => "sizing",
            Self::Comfort => "comfort",
            Self::Comparison => "comparison",
            Self::Notes => "notes",
            Self::Prices => "prices",
            Self::Factors => "factors",
            Self::Environment => "environment",
            Self::Variation => "variation",
        }
    }

    pub fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Summary => say(locale, "Annual summary", "Jahresübersicht"),
            Self::Monthly => say(locale, "Monthly end use", "Monatsverbrauch"),
            Self::Electricity => say(locale, "Electricity balance", "Strombilanz"),
            Self::ElectricityMonthly => say(locale, "Monthly electricity balance", "Monatsbilanz Strom"),
            Self::Hourly => say(locale, "Hourly values", "Stundenwerte"),
            Self::Duration => say(locale, "Load duration curve", "Jahresdauerlinie"),
            Self::Balance => say(locale, "Zone heat balance", "Zonen-Wärmebilanz"),
            Self::Peaks => say(locale, "Peaks", "Spitzen"),
            Self::Sizing => say(locale, "Sizing", "Auslegung"),
            Self::Comfort => say(locale, "Comfort hours", "Behaglichkeitsstunden"),
            Self::Comparison => say(locale, "Run comparison", "Laufvergleich"),
            Self::Notes => say(locale, "Ignored and approximated", "Ignoriert und angenähert"),
            Self::Prices => say(locale, "Energy prices", "Energiepreise"),
            Self::Factors => say(locale, "Primary energy and emission factors", "Primärenergie- und Emissionsfaktoren"),
            Self::Environment => say(locale, "Primary energy and emissions", "Primärenergie und Emissionen"),
            Self::Variation => say(locale, "Variation plan", "Variationsplan"),
        }
    }

    pub fn from_id(id: &str) -> Self {
        Self::ALL.into_iter().find(|section| section.id() == id).unwrap_or(Self::Summary)
    }
}

//#region 🔖️Definition
fn action(id: &str, en: &str, de: &str, about: (&str, &str), args: Vec<ActionArgDef>) -> ActionDefinition {
    let mut action = ActionDefinition::bounded_catalog(id, LocalizedLabel::native(en, de), ActionKind::View).with_args(args).describe(LocalizedLabel::native(about.0, about.1));
    action.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
    action
}

/// 🎬️ The verbs of this window; none of them writes the document.
pub fn actions() -> Vec<ActionDefinition> {
    let text = |name: &str, en: &str, de: &str| ActionArgDef::text(name, LocalizedLabel::native(en, de)).required();
    vec![
        action(SET_VIEW_ACTION_ID, "Set results view", "Ergebnisansicht setzen", ("Sets one choice of this results window: section, zone, quantity, period, page or an energy price.", "Setzt eine Auswahl dieses Ergebnisfensters: Abschnitt, Zone, Größe, Zeitraum, Seite oder einen Energiepreis."), vec![text("field", "Field", "Feld"), ActionArgDef::text("value", LocalizedLabel::native("Value", "Wert")).min_length(0).required()]),
        action(KEEP_RUN_ACTION_ID, "Keep run for comparison", "Lauf zum Vergleich behalten", ("Keeps the figures of the current run so a later run can be compared with it.", "Behält die Kennwerte des aktuellen Laufs, damit ein späterer Lauf damit verglichen werden kann."), Vec::new()),
        action(DISCARD_RUNS_ACTION_ID, "Discard kept runs", "Behaltene Läufe verwerfen", ("Removes every run this window keeps for comparison.", "Entfernt alle Läufe, die dieses Fenster zum Vergleich behält."), Vec::new()),
        action(EXPORT_ACTION_ID, "Export results", "Ergebnisse exportieren", ("Downloads the results of the current run as summary CSV, hourly series CSV or a readable report.", "Lädt die Ergebnisse des aktuellen Laufs als Übersichts-CSV, Stundenwerte-CSV oder lesbaren Bericht herunter."), vec![text("format", "Format", "Format")]),
    ]
}

/// 🧱️ Stitched into the editor manifest by `crate::editor::model::create_energy_model_editor`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: LocalizedLabel::native("Results", "Ergebnisse"),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::BlockList,
        icon_id: "activity".into(),
        options: WindowOptions::default(),
        actions: actions(),
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: Some(crate::snapshot::ENERGY_MODEL_DOCUMENT_SCHEMA.into()),
        input_event_schema: None,
        output_schema: Some(crate::session::ENERGY_SIMULATION_RUN_SCHEMA.into()),
        capabilities: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🎚️View
pub fn assumptions(view: &ResultsViewState) -> Assumptions {
    Assumptions {
        factors: Factors::from_text(&view.factors).unwrap_or_default(),
        currency: view.currency.clone(),
        electricity_per_kwh: view.electricity_per_kwh,
        electricity_per_kw_month: view.electricity_per_kw_month,
        electricity_per_month: view.electricity_per_month,
        electricity_export_per_kwh: view.electricity_export_per_kwh,
        natural_gas_per_kwh: view.natural_gas_per_kwh,
        district_heating_per_kwh: view.district_heating_per_kwh,
        district_cooling_per_kwh: view.district_cooling_per_kwh,
        other_fuel_per_kwh: view.other_fuel_per_kwh,
        price_presence: view.price_presence,
    }
}

/// 🗃️ The kept runs as `(name, figures)`, read from `name:v1,…,v13:basis` entries separated by `;`. A malformed
/// entry keeps nothing.
pub fn kept_runs(view: &ResultsViewState) -> Vec<(String, Comparable)> {
    view.kept
        .split(';')
        .filter_map(|entry| {
            let (name, entry) = entry.split_once(':')?;
            let (values, basis) = entry.split_once(':')?;
            let values = values.split(',').map(str::parse::<f64>).collect::<Result<Vec<_>, _>>().ok()?;
            let basis = if basis == "-" { None } else { Some(report::cost_basis::CostBasis::from_text(basis)?) };
            Some((name.to_string(), Comparable { values: values.try_into().ok()?, basis }))
        })
        .collect()
}

fn kept_text(runs: &[(String, Comparable)]) -> String {
    runs.iter().map(|(name, run)| format!("{name}:{}:{}", run.values.map(|value| value.to_string()).join(","), run.basis.map_or_else(|| "-".to_string(), |basis| basis.to_text()))).collect::<Vec<_>>().join(";")
}

/// 🏷️ The ids of the carriers in [`FACTOR_CARRIERS`] order, as the factor fields name them.
const FACTOR_IDS: [&str; 7] = ["electricity", "naturalGas", "districtHeating", "districtCooling", "otherFuel", "idealHeating", "idealCooling"];

fn factor_field(field: &str) -> Option<(FactorKind, Carrier)> {
    let (kind, carrier) = field.split_once("Factor.")?;
    let kind = FactorKind::ALL.into_iter().find(|candidate| candidate.id() == kind)?;
    FACTOR_IDS.iter().position(|candidate| *candidate == carrier).map(|index| (kind, FACTOR_CARRIERS[index]))
}

/// ✏️ One choice applied to a view; `None` for an unknown field or an inadmissible value.
pub fn with_choice(view: &ResultsViewState, field: &str, value: &str) -> Option<ResultsViewState> {
    if field.starts_with("parametric.") { return variation_preview::with_choice(view, field, value); }
    let mut next = view.clone();
    let number = || value.trim().replace(',', ".").parse::<f64>().ok().filter(|number| number.is_finite() && *number >= 0.0);
    let price = |slot: &mut f64, presence: &mut u32, index: u32| -> Option<()> {
        if value.trim().is_empty() { *slot = 0.0; *presence &= !(1 << index); } else { *slot = number()?; *presence |= 1 << index; }
        Some(())
    };
    let index = || value.trim().parse::<u32>().ok();
    match field {
        "section" => {
            next.section = value.to_string();
            next.page = 0;
        }
        "zone" => {
            next.zone = index()?;
            next.page = 0;
            next.trace = String::new();
        }
        "trace" => next.trace = value.to_string(),
        "span" => {
            next.span = Span::from_id(value)?.id().to_string();
            next.offset = 0;
            next.page = 0;
        }
        "offset" => {
            next.offset = index()?;
            next.page = 0;
        }
        "page" => next.page = index()?,
        "currency" => next.currency = value.trim().to_string(),
        "electricityPerKwh" => price(&mut next.electricity_per_kwh, &mut next.price_presence, 0)?,
        "electricityPerKwMonth" => price(&mut next.electricity_per_kw_month, &mut next.price_presence, 1)?,
        "electricityPerMonth" => price(&mut next.electricity_per_month, &mut next.price_presence, 2)?,
        "electricityExportPerKwh" => price(&mut next.electricity_export_per_kwh, &mut next.price_presence, 3)?,
        "naturalGasPerKwh" => price(&mut next.natural_gas_per_kwh, &mut next.price_presence, 4)?,
        "districtHeatingPerKwh" => price(&mut next.district_heating_per_kwh, &mut next.price_presence, 5)?,
        "districtCoolingPerKwh" => price(&mut next.district_cooling_per_kwh, &mut next.price_presence, 6)?,
        "otherFuelPerKwh" => price(&mut next.other_fuel_per_kwh, &mut next.price_presence, 7)?,
        "factorPreset" => {
            next.factors = match value {
                "" => next.factors.clone(),
                "clear" => String::new(),
                preset => Factors::from_text(&next.factors).unwrap_or_default().with_preset(FactorSource::from_id(preset).filter(|source| source.kind().is_some())?).to_text(),
            };
        }
        _ => {
            let (kind, carrier) = factor_field(field)?;
            let mut factors = Factors::from_text(&next.factors).unwrap_or_default();
            factors.set(kind, carrier, if value.trim().is_empty() { None } else { Some(number()?) });
            next.factors = factors.to_text();
        }
    }
    next.is_valid().then_some(next)
}

/// 🗃️ The view with the current run kept, replacing the oldest once [`KEPT_RUNS`] are held.
pub fn with_kept_run<S: LedgerSource>(view: &ResultsViewState, figures: &LedgerFigures, source: &S) -> ResultsViewState {
    let mut runs = kept_runs(view);
    if runs.len() >= KEPT_RUNS {
        runs.remove(0);
    }
    let number = view.kept_count + 1;
    runs.push((format!("#{number}"), report::comparable(figures, source, &assumptions(view))));
    let mut next = view.clone();
    next.kept = kept_text(&runs);
    next.kept_count = number;
    if next.kept.len() > KEPT_BYTES {
        next.kept = view.kept.clone();
    }
    next
}
//#endregion 🎚️View

//#region ✏️Commands
/// 🧾️ The run's result ledger, when the run belongs to the energy simulation and has published one.
pub fn ledger_of<'a>(run: Option<ToolRunView<'a>>) -> Option<PayloadLedger<semio_framework_tool_run::payload_stream::ToolRunPayloadView<'a>>> {
    run.filter(|run| run.tool_id == crate::session::ENERGY_SIMULATION_TOOL_ID).and_then(|run| run.payload).and_then(PayloadLedger::new)
}

/// ✏️ A view change addressed to the results window the gesture came from.
pub fn view_mutation(view_state: Option<&semio_plugin::ViewModel>, next: ResultsViewState) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    let view = view_state.ok_or_else(|| refusal("energy.results.window-required", "a results view change requires a results window", "eine Ansichtsänderung braucht ein Ergebnisfenster"))?;
    config::addressed(view, EnergyResultsWindowConfigMutation::SetView(SetView { view: next }))
}

/// 📤️ The download one export verb produces: `(file name, media type, text)`.
pub fn export<S: LedgerSource>(figures: &LedgerFigures, source: &S, view: &ResultsViewState, format: &str, measure: Measure) -> Result<(String, String, String), semio_plugin::Fault> {
    let locale = measure.locale;
    let (assumptions, kept) = (assumptions(view), kept_runs(view));
    let stem = say(locale, "energy", "energie");
    Ok(match format {
        "summaryCsv" => (format!("{stem}-{}.csv", say(locale, "summary", "uebersicht")), "text/csv".into(), report::summary_csv(figures, source, &assumptions, &kept, measure)),
        "seriesCsv" => (format!("{stem}-{}.csv", say(locale, "hourly", "stundenwerte")), "text/csv".into(), report::series_csv(figures, source, measure)),
        "report" => (format!("{stem}-{}.html", say(locale, "report", "bericht")), "text/html".into(), report::report_html(figures, source, &assumptions, &kept, measure)),
        _ => return Err(refusal("app.command.invalid-payload", "unknown export format", "unbekanntes Exportformat")),
    })
}

/// 🗃️ The view a window holds, the default one before its first change.
pub fn stored(config: Option<&EnergyResultsWindowConfig>) -> ResultsViewState {
    config.map(|config| config.view.clone()).unwrap_or_default()
}
//#endregion ✏️Commands

//#region 🔖️Render
fn error(reason: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new("energy.results", reason)
}

fn text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).map_or_else(|| Ok(ui::UiText::clipped(value)), Ok)
}

fn args(pairs: &[(&str, &str)]) -> UiAssemblyResult<UiValue> {
    let mut map = UiMapBuilder::try_new().ok_or_else(|| error("ui.value.map"))?;
    for (key, value) in pairs {
        map.push((*key).into(), UiValue::Text(text(value)?)).map_err(|_| error("ui.value.map.entry"))?;
    }
    Ok(UiValue::Map(map.finish()))
}

fn labelled(id: &str, label: &str, mut control: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    let label = ui_label(label)?;
    control.accessibility.label = Some(label.clone());
    ui::tree_item(label).try_id(format!("{ROOT}.{id}")).map_err(|_| error("ui.node.id"))?.try_child(control).map_err(|_| error("ui.node.child"))?.try_build().map_err(|_| error("ui.node.build"))
}

fn select(field: &str, label: &str, value: &str, options: &[(String, String)]) -> UiAssemblyResult<BuiltNode> {
    let mut control = ui::select(text(value)?).try_id(format!("{ROOT}.{field}.select")).map_err(|_| error("ui.node.id"))?;
    for (option, name) in options {
        control = control.try_item(text(option)?, ui_label(name)?).map_err(|_| error("ui.select.item"))?;
    }
    let (action, bound) = energy_model_action(SET_VIEW_ACTION_ID, Some(args(&[("field", field)])?))?;
    let control = match bound {
        Some(bound) => control.try_on_with(Trigger::Change, action, bound),
        None => control.try_on(Trigger::Change, action),
    }
    .map_err(|_| error("ui.control.binding"))?;
    labelled(field, label, control.try_build().map_err(|_| error("ui.node.build"))?)
}

fn input(field: &str, label: &str, value: &str, kind: InputKind) -> UiAssemblyResult<BuiltNode> {
    let control = ui::input(kind).value(text(value)?).commit(text("blur")?).try_id(format!("{ROOT}.{field}.input")).map_err(|_| error("ui.node.id"))?;
    let (action, bound) = energy_model_action(SET_VIEW_ACTION_ID, Some(args(&[("field", field)])?))?;
    let control = match bound {
        Some(bound) => control.try_on_with(Trigger::Commit, action, bound),
        None => control.try_on(Trigger::Commit, action),
    }
    .map_err(|_| error("ui.control.binding"))?;
    labelled(field, label, control.try_build().map_err(|_| error("ui.node.build"))?)
}

fn button(id: &str, label: &str, action: &str, bound: Option<UiValue>) -> UiAssemblyResult<BuiltNode> {
    tree_item_with_action(format!("{ROOT}.{id}"), ui_label(label)?, None, energy_model_action(action, bound)?)
}

fn line(id: &str, content: &str) -> UiAssemblyResult<BuiltNode> {
    let mut node = semio_plugin::built_text_node(semio_ui_locale::Label::data(content.to_string())).map_err(|_| error("ui.node.text"))?;
    node.key = text(&format!("{ROOT}.{id}"))?;
    Ok(node)
}

fn table_node(id: &str, table: &Table, page: usize) -> UiAssemblyResult<BuiltNode> {
    let mut columns = UiFixedList::default();
    for column in &table.columns {
        columns.try_push(ui_label(column)?).map_err(|_| error("ui.table.columns"))?;
    }
    let mut node = ui::table(ui_label(&table.title)?, columns).try_id(format!("{ROOT}.{id}")).map_err(|_| error("ui.node.id"))?;
    for (index, row) in table.rows.iter().skip(page * PAGE_ROWS).take(PAGE_ROWS).enumerate() {
        let mut cells = UiFixedList::default();
        for cell in row {
            cells.try_push(text(cell)?).map_err(|_| error("ui.table.cells"))?;
        }
        let row = ui::table_row(cells).try_id(format!("{ROOT}.{id}.{index}")).map_err(|_| error("ui.node.id"))?.try_build().map_err(|_| error("ui.node.build"))?;
        node = node.try_child(row).map_err(|_| error("ui.table.rows"))?;
    }
    node.try_build().map_err(|_| error("ui.node.build"))
}

/// 🦮️ The sentence assistive technology reads for a chart.
pub fn chart_description(name: &str, series: usize, x_title: &str, rows: usize, table_title: &str, locale: Locale) -> String {
    match locale {
        Locale::En => format!("Chart “{name}” with {series} data series along the axis “{x_title}”. The table “{table_title}” below lists its figures, number of rows: {rows}."),
        Locale::De => format!("Diagramm „{name}“ mit {series} Datenreihe(n) entlang der Achse „{x_title}“. Die Tabelle „{table_title}“ darunter nennt die Werte, Anzahl der Zeilen: {rows}."),
    }
}

fn chart(id: &str, view: &ChartView, name: &str, table: &Table, at: &dyn Fn(usize) -> String, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let description = chart_description(name, view.series.len(), &view.x_title, table.rows.len(), &table.title, locale);
    chart_readout_surface(&format!("{ROOT}.{id}"), view, name, ui::UiText::clipped(&description).as_str(), view.series.len() as u32, &ChartReadout { unit: chart_unit(&view.y_title), at, locale })
}

/// 🎛️ What a section shows: its controls, its chart and its table.
struct Body {
    controls: Vec<BuiltNode>,
    chart: Option<BuiltNode>,
    table: Option<Table>,
    notice: Option<&'static str>,
}

fn body<S: LedgerSource>(section: Section, figures: &LedgerFigures, source: &S, view: &ResultsViewState, measure: Measure) -> UiAssemblyResult<Body> {
    let locale = measure.locale;
    let mut body = Body { controls: Vec::new(), chart: None, table: None, notice: None };
    let zone_options = |building: bool| -> Vec<(String, String)> {
        let mut options = Vec::new();
        if building {
            options.push(("0".to_string(), say(locale, "Building", "Gebäude").to_string()));
        }
        options.extend(figures.zones.iter().enumerate().map(|(index, zone)| ((index + 1).to_string(), zone.spec.name.clone())));
        options
    };
    let zone_control = |body: &mut Body, building: bool, value: u32| -> UiAssemblyResult<()> {
        let unavailable = value as usize > figures.zones.len();
        if figures.zones.len() + building as usize + unavailable as usize <= ui::UI_FIXED_LIST_ITEMS {
            let text = value.to_string();
            let mut options = zone_options(building);
            if unavailable { options.insert(0, (text.clone(), format!("{} {value}", say(locale, "Unavailable zone", "Zone nicht verfügbar")))); }
            body.controls.push(select("zone", say(locale, "Zone", "Zone"), &text, &options)?);
        } else {
            let label = if building { say(locale, "Zone number (0 = building)", "Zonennummer (0 = Gebäude)") } else { say(locale, "Zone number", "Zonennummer") };
            body.controls.push(input("zone", label, &value.to_string(), InputKind::Number)?);
        }
        Ok(())
    };
    let zone = if matches!(section, Section::Hourly | Section::Duration | Section::Balance) {
        let building = !matches!(section, Section::Balance);
        if !building && figures.zones.is_empty() {
            body.notice = Some(say(locale, "This run has no zone results.", "Dieser Lauf enthält keine Zonenergebnisse."));
            return Ok(body);
        }
        let value = if building { view.zone } else { view.zone.max(1) };
        zone_control(&mut body, building, value)?;
        let zone = (value as usize).checked_sub(1);
        if zone.is_some_and(|index| index >= figures.zones.len()) {
            body.notice = Some(say(locale, "This zone number is outside the results. Choose a zone from this run.", "Diese Zonennummer liegt außerhalb der Ergebnisse. Wählen Sie eine Zone dieses Laufs."));
            return Ok(body);
        }
        zone
    } else {
        None
    };
    match section {
        Section::Summary => body.table = Some(report::summary_table(figures, source, &assumptions(view), measure)),
        Section::Monthly => {
            let table = report::monthly_table(figures, measure);
            let drawn = report::monthly_chart(figures, measure);
            body.chart = Some(chart("monthly-chart", &drawn, &table.title, &table, &|index| drawn.x_ticks.get(index).map_or_else(String::new, |(_, label)| label.clone()), locale)?);
            body.table = Some(table);
        }
        Section::Hourly | Section::Duration => {
            let traces = report::traces(figures, zone, locale);
            let Some((id, trace, label)) = traces.iter().find(|(id, _, _)| *id == view.trace).or_else(|| traces.first()).cloned() else { return Ok(body) };
            let options: Vec<(String, String)> = traces.iter().map(|(id, trace, label)| (id.clone(), measure.relabel(label, report::trace_dimension(figures, *trace)))).collect();
            body.controls.push(select("trace", say(locale, "Quantity", "Größe"), &id, &options)?);
            let dimension = report::trace_dimension(figures, trace);
            let label = measure.relabel(&label, dimension);
            let measured_samples = |hours| {
                let mut samples = report::samples_in(figures, source, trace, hours);
                for (_, _, value) in &mut samples { *value = measure.value(dimension, *value); }
                samples
            };
            if section == Section::Duration {
                let samples = measured_samples(0..figures.hours_filled);
                let values = report::duration_values(&samples);
                let table = report::duration_table(&values, &label, locale);
                body.chart = Some(chart("duration-chart", &report::duration_chart(&values, &label, locale), &label, &table, &|index| format!("{} h", report::duration_rank(index)), locale)?);
                body.table = Some(table);
            } else {
                let span = Span::from_id(&view.span).unwrap_or_default();
                let spans: Vec<(String, String)> = Span::ALL.iter().map(|span| (span.id().to_string(), span.label(locale).to_string())).collect();
                body.controls.push(select("span", say(locale, "Period", "Zeitraum"), span.id(), &spans)?);
                let (start, end, offset) = span.window(figures, view.offset);
                if span != Span::Run {
                    body.controls.push(input("offset", say(locale, "Period number, from 0", "Zeitraum-Nummer ab 0"), &offset.to_string(), InputKind::Number)?);
                    body.controls.push(button("previous", say(locale, "Previous period", "Vorheriger Zeitraum"), SET_VIEW_ACTION_ID, Some(args(&[("field", "offset"), ("value", &offset.saturating_sub(1).to_string())])?))?);
                    body.controls.push(button("next", say(locale, "Next period", "Nächster Zeitraum"), SET_VIEW_ACTION_ID, Some(args(&[("field", "offset"), ("value", &(offset + 1).to_string())])?))?);
                }
                let samples = measured_samples(start..end);
                let table = report::series_table(figures, &samples, &label, span, start, end, locale);
                let (drawn, hours) = report::series_chart(figures, &samples, &label, span, start, end, locale);
                body.chart = Some(chart("hourly-chart", &drawn, &label, &table, &|index| hours.get(index).map_or_else(String::new, |hour| report::time_label(figures, *hour, locale)), locale)?);
                body.table = Some(table);
            }
        }
        Section::Balance => body.table = zone.and_then(|index| figures.zones.get(index)).map(|zone| report::balance_table(figures, zone, measure)),
        Section::Electricity => body.table = Some(report::electricity_table(figures, locale)),
        Section::ElectricityMonthly => body.table = Some(report::electricity_monthly_table(figures, locale)),
        Section::Peaks => body.table = Some(report::peak_table(figures, measure)),
        Section::Sizing => body.table = figures.sizing_basis.is_some().then(|| report::sizing_table(figures, measure)),
        Section::Comfort => body.table = Some(report::comfort_table(figures, measure)),
        Section::Comparison => {
            body.controls.push(button("keep", say(locale, "Keep this run", "Diesen Lauf behalten"), KEEP_RUN_ACTION_ID, None)?);
            body.controls.push(button("discard", say(locale, "Discard kept runs", "Behaltene Läufe verwerfen"), DISCARD_RUNS_ACTION_ID, None)?);
            body.table = Some(report::comparison_table(report::comparable(figures, source, &assumptions(view)), &kept_runs(view), measure));
        }
        Section::Notes => {}
        Section::Environment => body.table = Some(report::environment_table(figures, &assumptions(view), measure)),
        Section::Prices | Section::Factors | Section::Variation => {}
    }
    Ok(body)
}

fn price_text(value: f64, present: bool, locale: Locale) -> String {
    if present { report::entry(value, locale) } else { String::new() }
}

fn price_controls(view: &ResultsViewState, locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    let mut controls = vec![input("currency", say(locale, "Currency", "Währung"), &view.currency, InputKind::Text)?];
    for (index, (field, en, de, value)) in [
        ("electricityPerKwh", "Grid import per kWh", "Netzbezug je kWh", view.electricity_per_kwh),
        ("electricityPerKwMonth", "Demand per kW and month", "Leistung je kW und Monat", view.electricity_per_kw_month),
        ("electricityPerMonth", "Electricity charge per month", "Stromgrundpreis je Monat", view.electricity_per_month),
        ("electricityExportPerKwh", "Grid export revenue per kWh (optional)", "Einspeisevergütung je kWh (optional)", view.electricity_export_per_kwh),
        ("naturalGasPerKwh", "Natural gas per kWh", "Erdgas je kWh", view.natural_gas_per_kwh),
        ("districtHeatingPerKwh", "District heating per kWh", "Fernwärme je kWh", view.district_heating_per_kwh),
        ("districtCoolingPerKwh", "District cooling per kWh", "Fernkälte je kWh", view.district_cooling_per_kwh),
        ("otherFuelPerKwh", "Other fuel per kWh", "Sonstiger Brennstoff je kWh", view.other_fuel_per_kwh),
    ].into_iter().enumerate() {
        controls.push(input(field, say(locale, en, de), &price_text(value, view.price_presence & (1 << index) != 0, locale), InputKind::Text)?);
    }
    Ok(controls)
}

fn factor_controls(view: &ResultsViewState, locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    let factors = assumptions(view).factors;
    let mut presets = vec![(String::new(), say(locale, "Take over a preset …", "Vorgabe übernehmen …").to_string())];
    presets.extend(FactorSource::PRESETS.map(|source| (source.id().to_string(), report::source_label(source, locale).to_string())));
    presets.push(("clear".to_string(), say(locale, "Clear all factors", "Alle Faktoren löschen").to_string()));
    let mut controls = vec![select("factorPreset", say(locale, "Preset", "Vorgabe"), "", &presets)?];
    for kind in FactorKind::ALL {
        for (id, carrier) in FACTOR_IDS.into_iter().zip(FACTOR_CARRIERS) {
            let (unit, what) = match kind {
                FactorKind::PrimaryEnergy => ("kWh/kWh", say(locale, "Primary energy factor", "Primärenergiefaktor")),
                FactorKind::Emission => ("g CO2e/kWh", say(locale, "Emission factor", "Emissionsfaktor")),
            };
            let factor = factors.get(kind, carrier);
            let source = factor.map_or(say(locale, "not set", "nicht gesetzt"), |factor| report::source_label(factor.source, locale));
            let label = format!("{what} {} [{unit}] ({source})", report::carrier_label(carrier, locale));
            controls.push(input(&format!("{}Factor.{id}", kind.id()), &label, &factor.map_or_else(String::new, |factor| report::entry(factor.value, locale)), InputKind::Text)?);
        }
    }
    Ok(controls)
}

/// 📚️ The note above the factor inputs and the full reference of every preset in use.
fn factor_notes(view: &ResultsViewState, locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    let mut notes = vec![line("factors-note", say(locale, "No factor is assumed. Primary energy and emissions appear once every supplied carrier has its factor. Ideal loads are loads, not fuels: a preset never fills them, enter a factor only if you decide which supply they stand for.", "Es wird kein Faktor angenommen. Primärenergie und Emissionen erscheinen, sobald jeder bezogene Energieträger seinen Faktor hat. Ideale Lasten sind Lasten, keine Brennstoffe: keine Vorgabe füllt sie, geben Sie nur dann einen Faktor ein, wenn Sie festlegen, für welche Versorgung sie stehen."))?];
    for (index, row) in report::factor_sources_table(&assumptions(view).factors, locale).rows.iter().enumerate() {
        notes.push(line(&format!("factors-source.{index}"), &format!("{}: {}", row[0], row[1]))?);
    }
    Ok(notes)
}

fn tree(controls: Vec<BuiltNode>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let mut rows = UiFixedList::default();
    for control in controls {
        rows.try_push(control).map_err(|_| error("ui.fixed-capacity"))?;
    }
    PanelTreeBuilder::new(format!("{ROOT}.controls").as_str())?.section(format!("{ROOT}.view"), Some(ui_label(say(locale, "View", "Ansicht"))?), true, rows)?.build()
}

fn column(children: Vec<BuiltNode>) -> UiAssemblyResult<BuiltNode> {
    ui::column().try_id(format!("{ROOT}.body")).map_err(|_| error("ui.node.id"))?.try_children(children).map_err(|_| error("ui.node.children"))?.try_build().map_err(|_| error("ui.node.build"))
}

/// 🚨️ The state of the figures: progress, outdatedness, the weather used and how much model content was
/// ignored or approximated. Shown above every section.
fn banner(run: &ToolRunView<'_>, figures: &LedgerFigures, settings: &EnergyModelConfig, revision: Option<[u8; 32]>, locale: Locale) -> String {
    let record = run_record(run.progress);
    let current = EnergyRunSettings { zone_timestep_minutes: settings.zone_timestep_minutes, system_timestep_minutes: settings.system_timestep_minutes, warmup_days: settings.warmup_days };
    let mut parts = Vec::new();
    if results_staleness(run.state, run.identity.base_revision, revision, &record, current).outdated() {
        parts.push(say(locale, "OUTDATED: the model or settings changed after this run", "VERALTET: Modell oder Einstellungen wurden nach diesem Lauf geändert").to_string());
    }
    if figures.hours_filled < figures.hours {
        parts.push(format!("{} {} / {} h", say(locale, "Partial results", "Teilergebnisse"), figures.hours_filled, figures.hours));
    }
    let weather = record.weather.map_or_else(|| if figures.synthetic_weather { say(locale, "synthetic", "synthetisch").to_string() } else { figures.location.clone() }, |weather| weather.source.label().resolve(semio_ui_locale::Terminology::Native, locale).to_string());
    parts.push(format!("{}: {weather}", say(locale, "Weather", "Wetter")));
    let findings = figures.approximations.len() + figures.ignored_outputs.len();
    if findings > 0 {
        parts.push(format!("{findings} {}", say(locale, "model items ignored or approximated; affected figures are marked", "Modellinhalte ignoriert oder angenähert; betroffene Werte sind markiert")));
    }
    parts.join(" · ")
}

/// 🪟️ The whole window for one view. Without published figures it says so and keeps the price inputs.
pub fn render(run: Option<ToolRunView<'_>>, settings: &EnergyModelConfig, view: &ResultsViewState, revision: Option<[u8; 32]>, snapshot: &EnergyModelSnapshot, key: Option<&RevisionKey>, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let section = Section::from_id(&view.section);
    let sections: Vec<(String, String)> = Section::ALL.iter().map(|section| (section.id().to_string(), section.label(locale).to_string())).collect();
    let mut controls = vec![select("section", say(locale, "Section", "Abschnitt"), section.id(), &sections)?];
    if section == Section::Variation { return variation_preview::render(view, snapshot, locale, controls); }
    if section == Section::Prices {
        controls.extend(price_controls(view, locale)?);
        return column(vec![tree(controls, locale)?, line("prices-note", say(locale, "Cost appears only for prices entered here. Electricity is priced on grid import, and export earns only at a price entered here. Ideal loads are loads, not purchased energy, and are never priced.", "Kosten erscheinen nur für hier eingegebene Preise. Strom wird auf den Netzbezug bepreist, die Einspeisung bringt nur zu einem hier eingegebenen Preis Erlös. Ideale Lasten sind Lasten, keine bezogene Energie, und werden nie bepreist."))?]);
    }
    if section == Section::Factors {
        controls.extend(factor_controls(view, locale)?);
        let mut children = vec![tree(controls, locale)?];
        children.extend(factor_notes(view, locale)?);
        return column(children);
    }
    let source = ledger_of(run);
    let figures = source.as_ref().and_then(LedgerFigures::read);
    let (Some(run), Some(source), Some(figures)) = (run, source, figures) else {
        return column(vec![tree(controls, locale)?, line("empty", say(locale, "No results yet: start the energy simulation.", "Noch keine Ergebnisse: die Energiesimulation starten."))?]);
    };
    for (format, en, de) in [("summaryCsv", "Export summary (CSV)", "Übersicht exportieren (CSV)"), ("seriesCsv", "Export hourly series (CSV)", "Stundenwerte exportieren (CSV)"), ("report", "Export report (HTML)", "Bericht exportieren (HTML)")] {
        controls.push(button(&format!("export.{format}"), say(locale, en, de), EXPORT_ACTION_ID, Some(args(&[("format", format)])?))?);
    }
    if section == Section::Notes {
        return column(vec![line("banner", &banner(&run, &figures, settings, revision, locale))?, tree(controls, locale)?, findings::run_tree(&figures, snapshot, key, windows, locale)?]);
    }
    let shown = body(section, &figures, &source, view, Measure { system: crate::editor_config::unit_system(settings), locale })?;
    controls.extend(shown.controls);
    let mut pages = None;
    if let Some(table) = shown.table.as_ref().filter(|table| table.rows.len() > PAGE_ROWS) {
        let count = table.rows.len().div_ceil(PAGE_ROWS);
        let page = (view.page as usize).min(count - 1);
        controls.push(input("page", &format!("{} 0–{}", say(locale, "Table page", "Tabellenseite"), count - 1), &page.to_string(), InputKind::Number)?);
        pages = Some(page);
    }
    let mut children = vec![line("banner", &banner(&run, &figures, settings, revision, locale))?, tree(controls, locale)?];
    if let Some(notice) = shown.notice { children.push(line("zone-notice", notice)?); }
    children.extend(shown.chart);
    if let Some(table) = &shown.table {
        children.push(table_node("table", table, pages.unwrap_or(0))?);
    }
    let measure = Measure { system: crate::editor_config::unit_system(settings), locale };
    let notes = match section {
        Section::Sizing => report::sizing_notes(&figures, measure),
        Section::Comfort => report::comfort_notes(measure),
        _ => Vec::new(),
    };
    for (index, note) in notes.iter().enumerate() {
        children.push(line(&format!("note.{index}"), note)?);
    }
    column(children)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
