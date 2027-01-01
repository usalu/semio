//! 🌦️ Import an EPW file and use it: the window's Open File entry asks the shell to keep the picked file and to answer with
//! `select-weather-file` for the new artifact, and the station of a linked artifact is read at once by a task that resolves
//! the link and stores what it says in the simulation window's transient state. A file that is not open is offered to be
//! opened; the shell then answers with `read-weather-station`.

use super::say;
use super::transient::{EnergySimulationWindowTransient, EnergySimulationWindowTransientMutation, EnergySimulationWindowTransientOwner};
use crate::editor_commands::{energy_model_action, ui_label, EnergyModelEditorCommand, CAPTURE_PORTABLE_WEATHER_ACTION_ID, CAPTURE_PORTABLE_WEATHER_MAXIMUM_BYTES, CAPTURE_PORTABLE_WEATHER_MEDIA_TYPE, OPEN_WEATHER_FILE_ACTION_ID, READ_WEATHER_STATION_ACTION_ID, SELECT_WEATHER_FILE_ACTION_ID, STORE_WEATHER_STATION_ACTION_ID};
use crate::session::{station_summary, EnergyWeatherSource, WeatherSummary};
use semio_framework_diagnostic::FaultFrom as _;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::app::{AsyncTask, TaskCtx, TaskResolution};
use semio_plugin::plugin_app_close_prelude::{Buildable, HasBase};
use semio_plugin::{ActionArgDef, ActionKind, AsyncTaskSource, BuiltNode, CommandDefinition, Emit, EphemeralWrite, Fault, InteractiveJobClassification, PluginAssemblyError, UiAssemblyResult, UiMapBuilder, UiText};
use semio_ui_locale::{Locale, LocalizedLabel};

/// 🗃️ The file extensions the dialog of the import entry offers.
pub const EXTENSIONS: &str = ".epw";
/// 🗄️ The document schema of the stdio EPW artifact.
const EPW_DOCUMENT_SCHEMA: &str = "stdio.epw";

//#region 🛰️Station
/// 📈️ The stored form of one [`WeatherSummary`].
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
pub struct StationSummary {
    pub location: String,
    pub latitude_deg: f64,
    pub longitude_deg: f64,
    pub elevation_m: f64,
    pub time_zone_hours: f64,
    pub hours: u32,
    pub first_month: u32,
    pub first_day: u32,
    pub last_month: u32,
    pub last_day: u32,
    pub mean_dry_bulb_c: f64,
    pub minimum_dry_bulb_c: f64,
    pub maximum_dry_bulb_c: f64,
    pub monthly_mean_dry_bulb_c: [Option<f64>; 12],
    pub direct_normal_kwh_m2: f64,
    pub diffuse_horizontal_kwh_m2: f64,
}

impl From<WeatherSummary> for StationSummary {
    fn from(summary: WeatherSummary) -> Self {
        Self {
            location: summary.location,
            latitude_deg: summary.latitude_deg,
            longitude_deg: summary.longitude_deg,
            elevation_m: summary.elevation_m,
            time_zone_hours: summary.time_zone_hours,
            hours: u32::try_from(summary.hours).unwrap_or(u32::MAX),
            first_month: summary.first_month_day.0.into(),
            first_day: summary.first_month_day.1.into(),
            last_month: summary.last_month_day.0.into(),
            last_day: summary.last_month_day.1.into(),
            mean_dry_bulb_c: summary.mean_dry_bulb_c,
            minimum_dry_bulb_c: summary.minimum_dry_bulb_c,
            maximum_dry_bulb_c: summary.maximum_dry_bulb_c,
            monthly_mean_dry_bulb_c: summary.monthly_mean_dry_bulb_c,
            direct_normal_kwh_m2: summary.direct_normal_kwh_m2,
            diffuse_horizontal_kwh_m2: summary.diffuse_horizontal_kwh_m2,
        }
    }
}

impl StationSummary {
    pub fn weather_summary(&self) -> WeatherSummary {
        let summary = self;
        let day = |month: u32, day: u32| (u8::try_from(month).unwrap_or_default(), u8::try_from(day).unwrap_or_default());
        let mut monthly_mean_dry_bulb_c = [None; 12];
        for (slot, mean) in monthly_mean_dry_bulb_c.iter_mut().zip(&summary.monthly_mean_dry_bulb_c) {
            *slot = *mean;
        }
        WeatherSummary {
            location: summary.location.clone(),
            latitude_deg: summary.latitude_deg,
            longitude_deg: summary.longitude_deg,
            elevation_m: summary.elevation_m,
            time_zone_hours: summary.time_zone_hours,
            hours: summary.hours as usize,
            first_month_day: day(summary.first_month, summary.first_day),
            last_month_day: day(summary.last_month, summary.last_day),
            mean_dry_bulb_c: summary.mean_dry_bulb_c,
            minimum_dry_bulb_c: summary.minimum_dry_bulb_c,
            maximum_dry_bulb_c: summary.maximum_dry_bulb_c,
            monthly_mean_dry_bulb_c,
            direct_normal_kwh_m2: summary.direct_normal_kwh_m2,
            diffuse_horizontal_kwh_m2: summary.diffuse_horizontal_kwh_m2,
        }
    }

}

/// 🛰️ The station of the authored `link`: being read, read, or refused with a problem code.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
pub struct Station {
    pub link: String,
    pub problem: String,
    pub summary: Option<StationSummary>,
}

impl Station {
    pub fn reading(link: &str) -> Self {
        Self { link: link.into(), problem: String::new(), summary: None }
    }

    /// 🚫️ A refused read: a host without a link reader cannot read imported files at all, any other one needs the file open.
    pub fn refused(link: &str, code: &str) -> Self {
        let problem = if matches!(code, "not-wired" | "not_wired") { "unsupported" } else { "unresolved" };
        Self { problem: problem.into(), ..Self::reading(link) }
    }

    /// 🛑️ Whether a run of this station's artifact cannot start here.
    pub fn blocks_run(&self) -> bool {
        matches!(self.problem.as_str(), "unresolved" | "unsupported")
    }

    /// 📥️ What the bytes the link read answered say.
    pub fn answered(link: String, pack: &[u8]) -> Self {
        match station_summary(pack) {
            Some(summary) => Self::ready(link, summary),
            None => Self { link, problem: "unreadable".into(), summary: None },
        }
    }

    /// 📦️ Moves the selected link and its owned climate into the station record.
    pub fn ready(link: String, summary: WeatherSummary) -> Self {
        Self { link, problem: String::new(), summary: Some(summary.into()) }
    }

    pub fn weather_summary(&self) -> Option<WeatherSummary> {
        self.summary.as_ref().map(StationSummary::weather_summary)
    }

    /// 🔎️ The stored station, if it is the one of the linked artifact the document names now.
    pub fn of(transient: &EnergySimulationWindowTransient, weather: Option<&store::ArtifactLink>) -> Option<Self> {
        let link = weather.filter(|link| EnergyWeatherSource::of(link) == EnergyWeatherSource::Linked)?;
        let station: Self = semio_framework_pack_json::from_json_str(&transient.station, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
        (station.link == semio_framework_pack_json::to_json_string(link)).then_some(station)
    }
}
//#endregion 🛰️Station

//#region 🧵️Read
/// 🧵️ Resolves one linked artifact and answers its station to the windows that wait for it.
#[derive(Debug, semio_framework_value::RetireOwned)]
pub struct ReadStation {
    pub identity: String,
    pub link: String,
    pub windows: String,
}

impl<M: 'static, C: 'static, D: 'static> AsyncTaskSource<M, C, D> for ReadStation {
    type Future = std::pin::Pin<Box<dyn std::future::Future<Output = Result<TaskResolution<M, C, D>, Fault>>>>;

    fn run(self, context: TaskCtx) -> Self::Future {
        Box::pin(async move {
            let station = match context.host.resolve_link(self.link).await {
                Ok(pack) => Station::answered(self.identity, &pack),
                Err(fault) => Station::refused(&self.identity, &fault.code.0),
            };
            let command = EnergyModelEditorCommand::StoreWeatherStation { windows: self.windows, station: semio_framework_pack_json::to_json_string(&station) };
            Ok(TaskResolution::Command(<EnergyModelEditorCommand as protocol::OpBinary>::encode_op(&command).map_err(|error| error.into_fault())?))
        })
    }
}

/// 🪟️ The simulation windows of the view, comma separated.
pub fn station_windows(view_state: Option<&semio_plugin::ViewModel>) -> String {
    view_state.map(|view| view.window_instances.iter().filter(|window| window.window_kind_id == super::WINDOW_KIND_ID).map(|window| window.id.as_str()).collect::<Vec<_>>().join(",")).unwrap_or_default()
}

/// 📝️ Puts one station into every named window.
pub fn station_writes(windows: &str, station: &str) -> Vec<EphemeralWrite> {
    windows.split(',').filter(|window| !window.is_empty()).map(|window| EphemeralWrite::of::<EnergySimulationWindowTransientOwner>(window, EnergySimulationWindowTransientMutation::Snapshot { transient: EnergySimulationWindowTransient { station: station.to_string(), ..Default::default() } })).collect()
}

/// 🧭️ Accepts a finished read only while its full authored link is still selected.
pub fn current_station_writes(windows: &str, station: &str, weather: Option<&store::ArtifactLink>) -> Vec<EphemeralWrite> {
    let transient = EnergySimulationWindowTransient { station: station.to_string() };
    if Station::of(&transient, weather).is_some() { station_writes(windows, station) } else { Vec::new() }
}

/// 📤️ The reading state and the read task for a linked artifact; empty for a built-in choice or without a simulation window.
pub fn reading_emit<M: 'static, C: 'static>(link: &store::ArtifactLink, view_state: Option<&semio_plugin::ViewModel>) -> Result<Emit<M, C>, Fault> {
    let mut emit = Emit::<M, C>::default();
    let windows = station_windows(view_state);
    if windows.is_empty() || EnergyWeatherSource::of(link) != EnergyWeatherSource::Linked {
        return Ok(emit);
    }
    let identity = semio_framework_pack_json::to_json_string(link);
    emit.ephemeral_writes = station_writes(&windows, &semio_framework_pack_json::to_json_string(&Station::reading(&identity)));
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 4096, maximum_release_bytes: 0, maximum_depth: 1 };
    let source = ReadStation { identity: identity.clone(), link: identity, windows };
    let (task, _) = AsyncTask::new("energy.weather.station".to_string(), source, grant).map_err(|_| Fault::from("energy.weather.station-task-refused"))?;
    emit.tasks = vec![task.keyed("energy.weather.station")];
    Ok(emit)
}
//#endregion 🧵️Read

/// 📂️ Opens the kept weather artifact or asks the shell to resolve an external link and refresh its station.
pub fn open_emit<M, C>(link: &store::ArtifactLink, captured: bool) -> Emit<M, C> {
    if EnergyWeatherSource::of(link) != EnergyWeatherSource::Linked {
        return Emit::default();
    }
    let effect = if captured {
        semio_framework::kernel::Effect::ReplayShellCommand {
            action_id: "os.open-kept-document".into(),
            args: Some(semio_framework::dsl_value!({ "documentId": link.target.artifact_id.clone() })),
        }
    } else {
        semio_framework::kernel::Effect::ReplayShellCommand {
            action_id: "os.open-artifact".into(),
            args: Some(semio_framework::dsl_value!({ "artifactRef": "s.stdio.epw@energyplus/*", "documentId": link.target.artifact_id.clone(), "schema": EPW_DOCUMENT_SCHEMA, "thenAction": READ_WEATHER_STATION_ACTION_ID })),
        }
    };
    Emit::effect(effect)
}

//#region 🔖️Definition
/// 📇️ The verbs behind "Open weather file" and "Read station" and the hidden verb that carries the answer; none touches
/// the document.
pub fn station_commands() -> [CommandDefinition; 3] {
    let command = |id: &str, label: LocalizedLabel, description: LocalizedLabel, args: Vec<ActionArgDef>| {
        let mut command = CommandDefinition::bounded_catalog(id, label, "weather", ActionKind::View).with_args(args).describe(description);
        command.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
        command
    };
    [
        command(OPEN_WEATHER_FILE_ACTION_ID, LocalizedLabel::native("Open weather file", "Wetterdatei öffnen"), LocalizedLabel::native("Opens the linked EPW weather file.", "Öffnet die verknüpfte EPW-Wetterdatei."), Vec::new()),
        command(READ_WEATHER_STATION_ACTION_ID, LocalizedLabel::native("Read station", "Station lesen"), LocalizedLabel::native("Reads place, coverage and climate values of the linked EPW artifact.", "Liest Ort, Zeitraum und Klimawerte des verknüpften EPW-Artefakts."), Vec::new()),
        command(
            STORE_WEATHER_STATION_ACTION_ID,
            LocalizedLabel::native("Store station", "Station speichern"),
            LocalizedLabel::native("Shows a station that was read in the simulation windows.", "Zeigt eine gelesene Station in den Simulationsfenstern."),
            vec![
                ActionArgDef::text("windows", LocalizedLabel::native("Windows", "Fenster")).hidden(),
                ActionArgDef::text("station", LocalizedLabel::native("Station", "Station")).hidden(),
            ],
        ),
    ]
}
//#endregion 🔖️Definition

//#region 🔖️Render
fn refusal() -> PluginAssemblyError {
    PluginAssemblyError::new("energy.weather.control", "Weather artifact controls exceed their native UI extent")
}

fn arguments(entries: &[(&str, &str)]) -> UiAssemblyResult<semio_ui_contract::UiValue> {
    let mut map = UiMapBuilder::try_new().ok_or_else(refusal)?;
    for (key, value) in entries {
        map.push((*key).to_string(), semio_ui_contract::UiValue::Text(UiText::try_from_str(value).ok_or_else(refusal)?)).map_err(|_| refusal())?;
    }
    Ok(semio_ui_contract::UiValue::Map(map.finish()))
}

/// 📥️ The shell's Open File verb with the hidden arguments that bind the picked file here.
pub fn import_weather_action() -> semio_framework::ActionDefinition {
    semio_framework::ActionDefinition::resumable_framework(semio_framework::OPEN_ARTIFACT_FILE_ACTION_ID, LocalizedLabel::native("Import EPW file…", "EPW-Datei importieren…"), ActionKind::Shell, "folder-open")
        .audience(semio_framework::CapabilityAudience::Chrome)
        .with_args([
            ActionArgDef::text("bindAction", LocalizedLabel::native("Command that binds the file", "Befehl, der die Datei bindet")).hidden(),
            ActionArgDef::text("captureAction", LocalizedLabel::native("Command that stores the selected file", "Befehl, der die ausgewählte Datei speichert")).hidden(),
            ActionArgDef::text("extensions", LocalizedLabel::native("File extensions", "Dateiendungen")).hidden(),
        ])
}

/// 📎️ Declares the native file channel for the imported station and its exact artifact pin.
pub fn capture_weather_action() -> semio_framework::ActionDefinition {
    semio_framework::ActionDefinition::bounded_catalog(CAPTURE_PORTABLE_WEATHER_ACTION_ID, LocalizedLabel::native("Keep weather with the model", "Wetter mit dem Modell speichern"), ActionKind::Mutation)
        .audience(semio_framework::CapabilityAudience::Chrome)
        .with_in_palette(false)
        .with_args([
            ActionArgDef::text("fileAccept", LocalizedLabel::native("Accepted files", "Angenommene Dateien")).default_value(&EXTENSIONS.to_string()).hidden(),
            ActionArgDef::text("fileMediaType", LocalizedLabel::native("Media type", "Medientyp")).default_value(&CAPTURE_PORTABLE_WEATHER_MEDIA_TYPE.to_string()).hidden(),
            ActionArgDef::number("fileMaximumBytes", LocalizedLabel::native("Largest file in bytes", "Größte Datei in Byte")).default_value(&CAPTURE_PORTABLE_WEATHER_MAXIMUM_BYTES).hidden(),
            ActionArgDef::text("value", LocalizedLabel::native("EPW artifact address", "EPW-Artefaktadresse")).hidden(),
            ActionArgDef::text("hash", LocalizedLabel::native("Snapshot digest", "Prüfsumme der Momentaufnahme")).hidden(),
            ActionArgDef::number("size", LocalizedLabel::native("Snapshot size in bytes", "Größe der Momentaufnahme in Byte")).hidden(),
        ])
}

/// 🌳️ The import entry of the weather section.
pub fn import_tree_item(locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let args = arguments(&[("bindAction", SELECT_WEATHER_FILE_ACTION_ID), ("captureAction", CAPTURE_PORTABLE_WEATHER_ACTION_ID), ("extensions", EXTENSIONS)])?;
    semio_plugin::tree_item_with_action("energy-weather-import", ui_label(say(locale, "Import EPW file…", "EPW-Datei importieren…"))?, None, energy_model_action(semio_framework::OPEN_ARTIFACT_FILE_ACTION_ID, Some(args))?)
}

/// 💬️ One announced line about the read in progress or its problem.
fn notice(id: &str, text: &str, busy: bool) -> UiAssemblyResult<BuiltNode> {
    let mut node = semio_ui_contract::tree_item(ui_label(text)?).try_id(id).map_err(|_| refusal())?.try_build().map_err(|_| refusal())?;
    node.accessibility.live = semio_plugin::plugin_app_close_prelude::Liveness::Polite;
    if busy {
        node.activity = semio_plugin::plugin_app_close_prelude::Activity::Loading;
    }
    Ok(node)
}

/// 🛰️ Opens or refreshes a linked station and announces its current read or refusal.
pub fn station_controls(weather: Option<&store::ArtifactLink>, station: Option<&Station>, selected_capture: bool, locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    if weather.map(EnergyWeatherSource::of) != Some(EnergyWeatherSource::Linked) {
        return Ok(Vec::new());
    }
    let entry = |id: &str, text: &str, action: &str| -> UiAssemblyResult<BuiltNode> { semio_plugin::tree_item_with_action(id, ui_label(text)?, None, energy_model_action(action, None)?) };
    let open = || entry("energy-weather-file-open", say(locale, "Open weather file", "Wetterdatei öffnen"), OPEN_WEATHER_FILE_ACTION_ID);
    let read = || entry("energy-weather-station-read", say(locale, "Read station", "Station lesen"), READ_WEATHER_STATION_ACTION_ID);
    let finish = |mut rows: Vec<BuiltNode>| -> UiAssemblyResult<Vec<BuiltNode>> {
        if selected_capture {
            rows.push(entry("energy-weather-embedded-download", say(locale, "Download embedded EPW", "Eingebettete EPW-Datei herunterladen"), semio_plugin::plugin_app_close_prelude::EXPORT_MEDIA_FILE_ACTION_ID)?);
        }
        Ok(rows)
    };
    let blocked = |text: &str| -> UiAssemblyResult<BuiltNode> {
        let mut item = notice("energy-weather-station-run", text, false)?;
        item.disabled = true;
        Ok(item)
    };
    let Some(station) = station else { return finish(vec![open()?, read()?]) };
    if station.summary.is_some() {
        return finish(vec![open()?, read()?]);
    }
    if selected_capture && !station.problem.is_empty() {
        let text = say(locale, "The linked station preview could not be read. You can still simulate with the weather in this model.", "Die verknüpfte Stationsvorschau konnte nicht gelesen werden. Sie können weiterhin mit den Wetterdaten in diesem Modell simulieren.");
        return finish(vec![notice("energy-weather-preview-problem", text, false)?, open()?, read()?]);
    }
    finish(match station.problem.as_str() {
        "" => vec![notice("energy-weather-station-reading", say(locale, "Reading the station…", "Station wird gelesen…"), true)?],
        "unsupported" => vec![
            notice("energy-weather-station-problem", say(locale, "Imported weather is not available in the desktop app yet. Choose a built-in weather source below.", "Importiertes Wetter ist in der Desktop-App noch nicht verfügbar. Unten eine mitgelieferte Wetterquelle wählen."), false)?,
            blocked(say(locale, "Run unavailable: imported weather is not supported here yet", "Lauf nicht möglich: Importiertes Wetter wird hier noch nicht unterstützt"))?,
        ],
        "unreadable" => vec![notice("energy-weather-station-problem", say(locale, "The linked file holds no readable weather", "Die verknüpfte Datei enthält kein lesbares Wetter"), false)?, open()?, read()?],
        _ => vec![
            notice("energy-weather-station-problem", say(locale, "The weather file is not open.", "Die Wetterdatei ist nicht geöffnet."), false)?,
            open()?,
            read()?,
            blocked(say(locale, "Run unavailable: the weather file is not open", "Lauf nicht möglich: Die Wetterdatei ist nicht geöffnet"))?,
        ],
    })
}
//#endregion 🔖️Render

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
