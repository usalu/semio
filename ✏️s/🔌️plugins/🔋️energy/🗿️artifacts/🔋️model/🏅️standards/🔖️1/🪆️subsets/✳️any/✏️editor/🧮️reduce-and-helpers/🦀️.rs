//! 🧮️ The editor reducer, its run-period, ordering and lookup helpers and the camera emit.

use super::*;
use crate::editor_interaction::catalogue;

use semio_s_artifact_energy_model_editor_air_design as air_design;

#[path = "🧮️multi-edit/🦀️.rs"]
pub(super) mod multi_edit;
pub(super) use multi_edit::reduce_selected;


fn current_ip_unchanged(view: &crate::snapshot::state::EnergyModelView<'_>, target: &str, field: &str, typed: &str, held: &str, unit: &str, original: &str, value: &str) -> Result<bool, Fault> {
    use crate::editor_config::display_units::{Dimension, UnitSystem};
    let stale = || refusal(crate::editor_commands::STALE_INPUT_CODE, crate::editor_commands::STALE_INPUT_EN, crate::editor_commands::STALE_INPUT_DE);
    let (family, index) = catalogue::resolve(view, target).ok_or_else(stale)?;
    let row = catalogue::row(view, &family.family, index).ok_or_else(stale)?;
    let field = catalogue::fields(family, &row).into_iter().find(|item| item.name == field).ok_or_else(stale)?;
    let input = field.input.as_ref().filter(|input| input.ty == catalogue::InputType::Number).ok_or_else(stale)?;
    let raw = field.value.as_f64().filter(|value| value.is_finite()).ok_or_else(stale)?;
    let dimension = Dimension::of_field(&input.unit, &field.name).filter(|dimension| dimension.unit().id == unit).ok_or_else(stale)?;
    let baseline = original.parse::<f64>().ok().filter(|value| value.is_finite()).ok_or_else(stale)?;
    if baseline.to_bits() != raw.to_bits() || held != (raw * input.factor).to_string() || value != UnitSystem::Ip.entered(dimension, typed, held) {
        return Err(stale());
    }
    Ok(typed.trim().parse::<f64>().is_ok_and(|value| value.is_finite()) && typed.trim() == UnitSystem::Ip.shown(dimension, held))
}

/// ⏳️ Only completed results with matching recorded provenance can describe the current model.
pub(super) fn results_current(run: &semio_plugin::OriginalToolRunView<'_>, settings: &EnergyModelConfig, revision: Option<[u8; 32]>) -> bool {
    let record = crate::session::run_record(run.progress);
    let current = crate::session::EnergyRunSettings { zone_timestep_minutes: settings.zone_timestep_minutes, system_timestep_minutes: settings.system_timestep_minutes, warmup_days: settings.warmup_days };
    results_current_parts(run.state, run.identity.base_revision, revision, &record, current)
}
fn results_current_parts(state: semio_framework_tool_run::ToolRunState, base: [u8; 32], revision: Option<[u8; 32]>, record: &crate::session::EnergyRunRecord, current: crate::session::EnergyRunSettings) -> bool {
    revision.is_some() && record.settings.is_some() && matches!(state, semio_framework_tool_run::ToolRunState::Complete | semio_framework_tool_run::ToolRunState::Finalizing | semio_framework_tool_run::ToolRunState::Finalized) && !crate::session::results_staleness(state, base, revision, record, current).outdated()
}
/// 🚫️ Export cannot attach old surface values to current model names.
pub(super) fn ensure_results_export_current(command: &EnergyModelEditorCommand, run: Option<&semio_plugin::OriginalToolRunView<'_>>, settings: &EnergyModelConfig, revision: Option<[u8; 32]>) -> Result<(), Fault> {
    if matches!(command, EnergyModelEditorCommand::ExportSurfaceResults { .. }) && run.is_some_and(|run| run.tool_id == crate::editor_edit::tools::simulation::TOOL_ID && !results_current(run, settings, revision)) {
        return Err(refusal("energy.export.outdated", "Simulation results are outdated. Run the simulation again before exporting.", "Die Simulationsergebnisse sind veraltet. Führen Sie die Simulation vor dem Export erneut aus."));
    }
    Ok(())
}

fn surface_result_names<'a>(model: &crate::snapshot::state::EnergyRowsView<'a>) -> std::collections::BTreeMap<u32, &'a str> {
    let surfaces = model.surfaces.native().map(|row| (row.id.0, row.name.get().as_str()));
    let openings = model.fenestrations.native().map(|row| (row.id.0, row.name.get().as_str()));
    let mut names = std::collections::BTreeMap::new();
    for (id, name) in surfaces.chain(openings) { names.entry(id).or_insert(name); }
    names
}

/// 📤️ An emission of host effects only: a download, a file dialog, a document load or a notice.
fn effects_emit(effects: Vec<semio_plugin::kernel::Effect>) -> Emit<EnergyModelMutation, EnergyModelConfigMutation> {
    Emit { effects, ui_scope: UiDirtyScope::None, ..Default::default() }
}

/// 📅️ The run-period field leaves that carry `was` to `now`, ordered so every intermediate period is a calendar interval
/// whenever such an order exists — a field leaf refuses a period whose bounds disagree (`mutation.target-mismatch`), so
/// moving a whole period later sets its end before its start.
fn run_period_steps(was: crate::calendar::RunPeriod, now: crate::calendar::RunPeriod) -> Vec<EnergyModelMutation> {
    let take = |period: &mut crate::calendar::RunPeriod, field: usize| match field {
        0 => period.start_month = now.start_month,
        1 => period.start_day = now.start_day,
        2 => period.end_month = now.end_month,
        3 => period.end_day = now.end_day,
        _ => period.year = now.year,
    };
    let changed: Vec<usize> = (0..5)
        .filter(|field| {
            let mut probe = was;
            take(&mut probe, *field);
            probe != was
        })
        .collect();
    let valid = |order: &Vec<usize>| {
        let mut period = was;
        order.iter().all(|field| {
            take(&mut period, *field);
            period.is_interval()
        })
    };
    let order = orderings(&changed).into_iter().find(valid).unwrap_or(changed);
    order
        .into_iter()
        .map(|field| match field {
            0 => crate::run_mutations::change_run_start_month(now.start_month),
            1 => crate::run_mutations::change_run_start_day(now.start_day),
            2 => crate::run_mutations::change_run_end_month(now.end_month),
            3 => crate::run_mutations::change_run_end_day(now.end_day),
            _ => crate::run_mutations::change_run_year(now.year),
        })
        .collect()
}

/// 🔀️ Every ordering of `items`, the given order first (at most 5! = 120 for the run period's fields).
fn orderings(items: &[usize]) -> Vec<Vec<usize>> {
    if items.len() < 2 {
        return vec![items.to_vec()];
    }
    (0..items.len())
        .flat_map(|index| {
            let rest: Vec<usize> = items.iter().enumerate().filter(|(other, _)| *other != index).map(|(_, item)| *item).collect();
            orderings(&rest).into_iter().map(move |tail| std::iter::once(items[index]).chain(tail).collect::<Vec<usize>>())
        })
        .collect()
}

/// 📂️ The sanctioned whole-document load: a `kernel::Effect::LoadDocument` carrying a genesis
/// pack+spr the host swaps into the live store through `ArtifactStore::reset`, OUTSIDE undo history.
/// This is why `📚️examples` need no `replace-model` kind — whole-document replace has no mutation
/// representative in this artifact's vocabulary at all (`📓️derivation-rules.md` rule 6), exactly as
/// in `📐️cad`'s `reset_document_effect` and `🔱️trinity`'s. A freshly minted envelope has no edits,
/// so its spr encode is infallible.
fn load_document_effect(model: &crate::model::Model) -> Result<semio_plugin::kernel::Effect, Fault> {
    let pack = EnergyModelSnapshot::encode_weathered_model_pack(model, &example_weather(), &Default::default())
        .map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("app.command.invalid-payload"), error.to_string()))?;
    let spr = ::semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr("model", ENERGY_MODEL_DOCUMENT_SCHEMA));
    Ok(semio_plugin::kernel::Effect::LoadDocument { pack, spr })
}

/// 🗂️ A catalogue operation answers native mutations, or a refusal carried as a two-language fault.
fn catalogue_steps(outcome: Result<Vec<EnergyModelMutation>, catalogue::Refusal>) -> Result<Vec<EnergyModelMutation>, Fault> {
    outcome.map_err(|refused| refusal("app.command.invalid-payload", refused.en, refused.de))
}

fn delete_steps(view: &crate::snapshot::state::EnergyModelView<'_>, target: &str) -> Result<Vec<EnergyModelMutation>, Fault> {
    catalogue::delete(view, target).map_err(|refused| {
        let code = if catalogue::resolve(view, target).is_some() { "app.command.target-in-use" } else { "mutation.target-missing" };
        refusal(code, refused.en, refused.de)
    })
}
//#endregion 🧬️MutationSeam

/// 🧩️ The one pure reducer both `ArtifactEditor::handle` and the retained bounded work step run —
/// identical semantics on the interactive path and on the retained path by construction. Each command is read against the live
/// snapshot and answers the concrete semantic mutations that carry it, one per field it changes; nothing is copied or differenced.
pub(super) fn reduce(command: &EnergyModelEditorCommand, doc: &ArtifactView<'_, EnergyModelSnapshot>, view_state: Option<&semio_plugin::ViewModel>) -> Result<Emit<EnergyModelMutation, EnergyModelConfigMutation>, Fault> {
    if let Some(emit) = view_emit(command, doc, view_state) {
        return emit;
    }
    let latch = crate::snapshot::state::ProjectionFault::default();
    let view = doc.snapshot.model.read();
    let rows = view.rows(&latch);
    let outcome = reduce_rows(command, doc, &rows, view_state).map_err(|fault| localized(fault, view_state.map(|view| view.locale)));
    latch.finish().map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("energy.model.projection"), error.to_string()))?;
    outcome
}

fn reduce_rows(command: &EnergyModelEditorCommand, doc: &ArtifactView<'_, EnergyModelSnapshot>, model: &crate::snapshot::state::EnergyRowsView<'_>, view_state: Option<&semio_plugin::ViewModel>) -> Result<Emit<EnergyModelMutation, EnergyModelConfigMutation>, Fault> {
    let locale = view_state.map(|view| view.locale);
    let steps = match command {
        EnergyModelEditorCommand::SetStructureField { field, value } => match field.as_str() {
            "name" => step_if(model.name != *value, || crate::model_mutations::rename_model(value.clone())),
            "version" => step_if(model.version != *value, || crate::model_mutations::change_model_version(value.clone())),
            _ => return Ok(Emit::default()),
        },
        EnergyModelEditorCommand::SetZoneCell { row, column, value } => {
            let Some(zone) = model.zones.get(*row as usize) else { return Ok(Emit::default()) };
            let id = zone.id;
            match column.as_str() {
                "name" => step_if(zone.name != *value, || crate::zone_mutations::rename_zone(id, value.clone())),
                "volumeM3" => match value.parse::<f64>() {
                    Ok(parsed) => step_if(zone.volume_m3 != parsed, || crate::zone_mutations::change_zone_volume(id, parsed)),
                    Err(_) => return Ok(Emit::default()),
                },
                "multiplier" => match value.parse::<u32>() {
                    Ok(parsed) => step_if(zone.multiplier != parsed, || crate::zone_mutations::change_zone_multiplier(id, parsed)),
                    Err(_) => return Ok(Emit::default()),
                },
                "conditioned" => match value.parse::<bool>() {
                    Ok(parsed) => step_if(zone.conditioned != parsed, || crate::zone_mutations::change_zone_conditioned(id, parsed)),
                    Err(_) => return Ok(Emit::default()),
                },
                "partOfTotalFloorArea" => match value.parse::<bool>() {
                    Ok(parsed) => step_if(zone.part_of_total_floor_area != parsed, || crate::zone_mutations::change_zone_floor_area_participation(id, parsed)),
                    Err(_) => return Ok(Emit::default()),
                },
                _ => return Ok(Emit::default()),
            }
        }
        EnergyModelEditorCommand::CreateZone { name, volume_m3, multiplier, conditioned } => {
            if *volume_m3 <= 0.0 {
                return Err(refusal("app.command.invalid-payload", "a zone volume must be strictly positive", "ein Zonenvolumen muss größer als null sein"));
            }
            let id = EntityId(catalogue::next_entity_id(&doc.snapshot.model.read()));
            vec![crate::zone_mutations::create_zone(id, name.clone(), *volume_m3, (*multiplier).max(1), *conditioned, true, None)]
        }
        EnergyModelEditorCommand::RenameZone { zone, new_name } => {
            let target = model.zones.find(|entry| entry.id.0 == *zone).ok_or_else(|| target_missing("zone", *zone))?;
            step_if(target.name != *new_name, || crate::zone_mutations::rename_zone(target.id, new_name.clone()))
        }
        EnergyModelEditorCommand::DeleteZone { zone } => {
            if !model.zones.holds(|entry| entry.id.0 == *zone) {
                return Err(target_missing("zone", *zone));
            }
            delete_steps(&doc.snapshot.model.read(), &zone.to_string())?
        }
        EnergyModelEditorCommand::CreateEntity { family, name, parent } => catalogue_steps(catalogue::create(&doc.snapshot.model.read(), family, name, parent))?,
        EnergyModelEditorCommand::DeleteEntity { target } => delete_steps(&doc.snapshot.model.read(), target)?,
        EnergyModelEditorCommand::SetEntityField { target, field, value, typed, held, unit, original } => {
            let view = doc.snapshot.model.read();
            if field == "fan_total_efficiency" && catalogue::resolve(&view, target).is_some_and(|(family, _)| family.family == "mechanical_ventilations") && !catalogue::fan_efficiency_admissible(value) {
                return Err(refusal(crate::editor_commands::FAN_EFFICIENCY_CODE, crate::editor_commands::FAN_EFFICIENCY_EN, crate::editor_commands::FAN_EFFICIENCY_DE));
            }
            if let Some(field) = field.strip_prefix("air-design:") { air_design::set(&view, target, field, value)? }
            else {
                let steps = catalogue_steps(catalogue::set(&view, target, field, value))?;
                if let (Some(typed), Some(held), Some(unit), Some(original)) = (typed, held, unit, original) {
                    let unchanged = current_ip_unchanged(&view, target, field, typed, held, unit, original, value)?;
                    if unchanged { Vec::new() } else { steps }
                } else { steps }
            }
        }
        EnergyModelEditorCommand::InsertLibraryItem { item, parent, language } => {
            let locale = match language.as_str() {
                "en" => semio_ui_locale::Locale::En,
                "de" => semio_ui_locale::Locale::De,
                _ => return Err(refusal("app.command.invalid-payload", "name the language of the new names: en or de", "die Sprache der neuen Namen angeben: en oder de")),
            };
            catalogue_steps(catalogue::library::insert(&doc.snapshot.model.read(), item, parent, locale))?
        }
        EnergyModelEditorCommand::CreateSurface { name, zone, construction, class } => {
            let zone_id = EntityId(*zone);
            let construction_id = EntityId(*construction);
            if !model.zones.holds(|entry| entry.id == zone_id) {
                return Err(target_missing("zone", *zone));
            }
            if !model.constructions.holds(|entry| entry.id == construction_id) {
                return Err(target_missing("construction", *construction));
            }
            let class = surface_class_from_id(class).ok_or_else(|| refusal("app.command.invalid-payload", format!("'{class}' is not a surface class"), format!("„{class}“ ist keine Flächenklasse")))?;
            let id = EntityId(catalogue::next_entity_id(&doc.snapshot.model.read()));
            let vertices = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0], [0.0, 0.0, 1.0]];
            vec![crate::surface_mutations::create_surface(id, name.clone(), zone_id, class, vertices, construction_id, OutsideBoundary::OutdoorAir.kind(), None, true, true, 1, None)]
        }
        EnergyModelEditorCommand::DeleteSurface { surface } => {
            let id = EntityId(*surface);
            if !model.surfaces.holds(|entry| entry.id == id) {
                return Err(target_missing("surface", *surface));
            }
            vec![crate::surface_mutations::delete_surface(id)]
        }
        EnergyModelEditorCommand::AssignSurfaceConstruction { surface, construction } => {
            let construction_id = EntityId(*construction);
            if !model.constructions.holds(|entry| entry.id == construction_id) {
                return Err(target_missing("construction", *construction));
            }
            let target = model.surfaces.find(|entry| entry.id.0 == *surface).ok_or_else(|| target_missing("surface", *surface))?;
            step_if(target.construction_id != construction_id, || crate::surface_properties_mutations::change_surface_construction(target.id, construction_id))
        }
        EnergyModelEditorCommand::SetMaterialProperty { material, property, value } => {
            let target = model.materials.find(|entry| entry.id.0 == *material).ok_or_else(|| target_missing("material", *material))?;
            set_material_property(&target, property, value)?
        }
        EnergyModelEditorCommand::SetConstructionProperty { construction, property, value } => set_construction_property(model, *construction, property, value)?,
        EnergyModelEditorCommand::SetSurfaceProperty { surface, property, value, partner_surface } => set_surface_property(model, *surface, property, value, *partner_surface)?,
        EnergyModelEditorCommand::SetFenestrationProperty { fenestration, property, value } => set_fenestration_property(model, *fenestration, property, value)?,
        EnergyModelEditorCommand::SetGlazingMaterialProperty { material, property, value } => {
            let target = model.glazing_materials.find(|entry| entry.id.0 == *material).ok_or_else(|| target_missing("glazing material", *material))?;
            set_glazing_material_property(&target, property, value)?
        }
        EnergyModelEditorCommand::SelectWeatherFile { value } => {
            let link = semio_s_artifact_energy_model_import::epw::weather_link(value).map_err(|error| refusal("energy.weather.link", error.en, error.de))?;
            if let Some(capture) = doc.snapshot.selected_portable_weather().filter(|capture| capture.link.target == link.target && capture.link.role == link.role) {
                return simulation::epw_binding::reading_emit(&capture.link, view_state);
            }
            let mut emit = simulation::epw_binding::reading_emit(&link, view_state)?;
            let mutation = if doc.snapshot.portable_weather.get().is_some() {
                crate::mutations::SetPortableWeather { weather_link: Some(link), portable_weather: None }.into()
            } else {
                crate::model_weather_mutations::bind_weather_file(link)
            };
            emit.artifact_mutations = vec![mutation];
            return Ok(emit);
        }
        EnergyModelEditorCommand::ReadWeatherStation => return doc.snapshot.weather_link.get().as_ref().map_or_else(|| Ok(Emit::default()), |link| simulation::epw_binding::reading_emit(link, view_state)),
        EnergyModelEditorCommand::StoreWeatherStation { windows, station } => return Ok(Emit { ephemeral_writes: simulation::epw_binding::current_station_writes(windows, station, doc.snapshot.weather_link.get().as_ref()), ..Default::default() }),
        EnergyModelEditorCommand::OpenWeatherFile => return Ok(doc.snapshot.weather_link.get().as_ref().map_or_else(Emit::default, |link| simulation::epw_binding::open_emit(link, doc.snapshot.selected_portable_weather().is_some()))),
        EnergyModelEditorCommand::ExportModel { format } => return Ok(effects_emit(crate::file_transfer::export_model(doc.snapshot, &model.name, format, locale)?)),
        EnergyModelEditorCommand::ExportSurfaceResults { format } => {
            let results = doc.original_tool_run().filter(|run| run.tool_id == crate::editor_edit::tools::simulation::TOOL_ID).and_then(|run| run.payload).and_then(crate::editor_results::indexed::IndexedEnergyResults::new);
            let names = std::cell::OnceCell::new();
            let surface_name = |id: u32| names.get_or_init(|| surface_result_names(model)).get(&id).map_or_else(String::new, |name| (*name).to_owned());
            return Ok(effects_emit(crate::file_transfer::export_results(results.as_ref(), &surface_name, &model.name, format, locale)?));
        }
        EnergyModelEditorCommand::ClearWeatherFile if doc.snapshot.portable_weather.get().is_some() =>
            vec![crate::mutations::SetPortableWeather { weather_link: None, portable_weather: None }.into()],
        EnergyModelEditorCommand::ClearWeatherFile => step_if(doc.snapshot.weather_link.is_some(),crate::model_weather_mutations::unbind_weather_file),
        EnergyModelEditorCommand::ApplyNativeMutation { .. } => return Err(Fault::from("app.command.original-admission-required")),
        EnergyModelEditorCommand::SetHvacProperty { system, property, value } => set_hvac_property(model, *system, property, value)?,
        EnergyModelEditorCommand::SetSpaceProperty { space, property, value } => set_space_property(model, *space, property, value)?,
        EnergyModelEditorCommand::SetLoadProperty { load, property, value } => set_load_property(model, *load, property, value)?,
        EnergyModelEditorCommand::SetShadingProperty { shading, property, value } => set_shading_property(model, *shading, property, value)?,
        EnergyModelEditorCommand::SetGasMaterialProperty { material, property, value } => {
            let target = model.gas_materials.find(|entry| entry.id.0 == *material).ok_or_else(|| target_missing("gas material", *material))?;
            set_gas_material_property(&target, property, value)?
        }
        EnergyModelEditorCommand::SetZoneProperty { zone, property, value } => {
            let target = model.zones.find(|entry| entry.id.0 == *zone).ok_or_else(|| target_missing("zone", *zone))?;
            set_zone_property(&target, property, value)?
        }
        EnergyModelEditorCommand::SetThermostatSetpoints { thermostat, zone, heating_schedule, cooling_schedule, heating_throttle_range_k, cooling_throttle_range_k } => {
            if !model.zones.holds(|entry| entry.id.0 == *zone) { return Err(target_missing("zone", *zone)); }
            let schedules = &model.schedules;
            if !schedule_exists(schedules, *heating_schedule) {
                return Err(target_missing("schedule", *heating_schedule));
            }
            if !schedule_exists(schedules, *cooling_schedule) {
                return Err(target_missing("schedule", *cooling_schedule));
            }
            let target = model.thermostats.find(|entry| entry.id.0 == *thermostat).ok_or_else(|| target_missing("thermostat", *thermostat))?;
            let id = target.id;
            [
                step_if(target.zone_id.0 != *zone, || crate::thermostat_mutations::change_thermostat_zone(id, EntityId(*zone))),
                step_if(target.heating_setpoint_schedule_id != ScheduleId(*heating_schedule), || crate::thermostat_mutations::change_thermostat_heating_setpoint_schedule(id, ScheduleId(*heating_schedule))),
                step_if(target.cooling_setpoint_schedule_id != ScheduleId(*cooling_schedule), || crate::thermostat_mutations::change_thermostat_cooling_setpoint_schedule(id, ScheduleId(*cooling_schedule))),
                step_if(target.heating_throttle_range_k != *heating_throttle_range_k, || crate::thermostat_mutations::change_thermostat_heating_throttle_range(id, *heating_throttle_range_k)),
                step_if(target.cooling_throttle_range_k != *cooling_throttle_range_k, || crate::thermostat_mutations::change_thermostat_cooling_throttle_range(id, *cooling_throttle_range_k)),
            ]
            .concat()
        }
        EnergyModelEditorCommand::SetSite { latitude_deg, longitude_deg, elevation_m, time_zone_hours, north_axis_deg } => {
            if latitude_deg.is_some_and(|value| !(-90.0..=90.0).contains(&value)) || longitude_deg.is_some_and(|value| !(-180.0..=180.0).contains(&value)) {
                return Err(refusal("app.command.invalid-payload", "the site latitude/longitude are outside their SI ranges", "Breiten- oder Längengrad des Standorts liegt außerhalb des zulässigen Bereichs"));
            }
            let site = &model.site;
            [
                latitude_deg.filter(|value| *value != site.latitude_deg).map(crate::site_mutations::change_site_latitude),
                longitude_deg.filter(|value| *value != site.longitude_deg).map(crate::site_mutations::change_site_longitude),
                elevation_m.filter(|value| *value != site.elevation_m).map(crate::site_mutations::change_site_elevation),
                time_zone_hours.filter(|value| *value != site.time_zone_hours).map(crate::site_mutations::change_site_time_zone),
                north_axis_deg.filter(|value| *value != site.north_axis_deg).map(crate::site_mutations::change_site_north_axis),
            ]
            .into_iter()
            .flatten()
            .collect()
        }
        EnergyModelEditorCommand::SetRunPeriod { start_month, start_day, end_month, end_day } => {
            let valid = (1..=12).contains(start_month) && (1..=12).contains(end_month) && (1..=31).contains(start_day) && (1..=31).contains(end_day);
            if !valid {
                return Err(refusal("app.command.invalid-payload", "the run period must address real calendar months and days", "der Simulationszeitraum muss gültige Kalendermonate und -tage nennen"));
            }
            let now = crate::calendar::RunPeriod { start_month: *start_month as u8, start_day: *start_day as u8, end_month: *end_month as u8, end_day: *end_day as u8, year: model.run_period.year };
            run_period_steps(model.run_period, now)
        }
        EnergyModelEditorCommand::SetActiveExample { example_id } => {
            let loaded = example_model(example_id).ok_or_else(|| refusal("mutation.target-missing", format!("this artifact bundles no example {example_id:?}"), format!("dieses Artefakt enthält kein Beispiel {example_id:?}")))?;
            return Ok(Emit { effects: vec![load_document_effect(&loaded)?], ..Default::default() });
        }
        EnergyModelEditorCommand::SetSimulationSettings { zone_timestep_minutes, system_timestep_minutes, warmup_days } => {
            let settings = ChangeSimulationSettings { zone_timestep_minutes: *zone_timestep_minutes, system_timestep_minutes: *system_timestep_minutes, warmup_days: *warmup_days };
            if !settings.config().is_valid() {
                return Err(refusal("app.command.invalid-payload", "the simulation settings are outside the engine's admissible timestep and warmup ranges", "die Simulationseinstellungen liegen außerhalb der zulässigen Zeitschritt- und Vorlaufbereiche"));
            }
            return Ok(Emit { config_mutations: vec![EnergyModelConfigMutation::ChangeSimulationSettings(settings)], ..Default::default() });
        }
        EnergyModelEditorCommand::SetUnitSystem { system } => {
            if crate::editor_config::display_units::UnitSystem::from_id(system).is_none() {
                return Err(refusal("app.command.invalid-payload", format!("'{system}' is not a unit system"), format!("„{system}“ ist kein Einheitensystem")));
            }
            return Ok(Emit {
                config_mutations: vec![EnergyModelConfigMutation::ChangeUnitSystem(ChangeUnitSystem { system: system.clone() })],
                ui_scope: UiDirtyScope::Partial {
                    window_bodies: vec![results_window::BODY_KEY.to_string(), simulation::BODY_KEY.to_string(), zones::BODY_KEY.to_string(), model_window::BODY_KEY.to_string()],
                    panel_bodies: vec![artifact_panel::BODY_KEY.to_string(), inspection_panel::BODY_KEY.to_string()],
                    utilities: false,
                    tools: false,
                    engagements: false,
                    measures: false,
                    labels: false,
                },
                ..Default::default()
            });
        }
        EnergyModelEditorCommand::SetResultField { field } => {
            let Some(selected) = crate::editor_config::ResultField::from_id(field) else {
                return Err(refusal("app.command.invalid-payload", format!("'{field}' is not a published per-surface result field"), format!("„{field}“ ist kein veröffentlichtes Flächenergebnis")));
            };
            return Ok(Emit {
                config_mutations: vec![EnergyModelConfigMutation::ChangeResultField(ChangeResultField { field: selected.id().to_string() })],
                ui_scope: UiDirtyScope::Partial {
                    window_bodies: vec![crate::session::ENERGY_MODEL_3D_WINDOW_KIND_ID.to_string(), simulation::BODY_KEY.to_string()],
                    panel_bodies: Vec::new(),
                    utilities: false,
                    tools: false,
                    engagements: false,
                    measures: false,
                    labels: false,
                },
                ..Default::default()
            });
        }
        EnergyModelEditorCommand::ApplyLibraryBundle { .. } => return Ok(Emit::default()),
        arranging @ (EnergyModelEditorCommand::CopyZones { .. } | EnergyModelEditorCommand::ArrayZones { .. } | EnergyModelEditorCommand::MirrorZones { .. } | EnergyModelEditorCommand::RotateZones { .. } | EnergyModelEditorCommand::StackStoreys { .. }) => return arrange_reduce::arrange_emit(arranging, doc, &[], view_state),
        direct @ (EnergyModelEditorCommand::WorldPointerDown { .. } | EnergyModelEditorCommand::WorldPointerMove { .. } | EnergyModelEditorCommand::WorldPointerUp { .. } | EnergyModelEditorCommand::GesturePoint { .. } | EnergyModelEditorCommand::GestureCommit | EnergyModelEditorCommand::GestureCancel | EnergyModelEditorCommand::SetDrawHeight { .. } | EnergyModelEditorCommand::SetResultPeriod { .. } | EnergyModelEditorCommand::DrawZone { .. } | EnergyModelEditorCommand::AddWindow { .. } | EnergyModelEditorCommand::SetWindowRatio { .. } | EnergyModelEditorCommand::MoveSelection { .. } | EnergyModelEditorCommand::MoveCorner { .. } | EnergyModelEditorCommand::MatchZones) => return gesture_reduce::gesture_emit(direct, doc, &[], &[], view_state, &Default::default()).map(|(emit, _)| emit),
        EnergyModelEditorCommand::SetResultsView { .. } | EnergyModelEditorCommand::KeepResultsRun | EnergyModelEditorCommand::DiscardResultsRuns | EnergyModelEditorCommand::ExportResults { .. } => {
            return Err(refusal("energy.results.window-required", "this action requires a results window", "diese Aktion braucht ein Ergebnisfenster"));
        }
        EnergyModelEditorCommand::SetCamera { .. } | EnergyModelEditorCommand::HideZones | EnergyModelEditorCommand::IsolateZones | EnergyModelEditorCommand::ShowAllZones | EnergyModelEditorCommand::ViewPlan | EnergyModelEditorCommand::View3d => {
            return Err(refusal("energy.model.3d.window-required", "a camera change requires a concrete 3d model window", "eine Kameraänderung braucht ein bestimmtes 3D-Modellfenster"));
        }
    };
    Ok(Emit { artifact_mutations: steps, ..Default::default() })
}

/// 🧭️ A view command shows the plan or the 3d view in the addressed 3d window; `None` for every other command.
fn view_emit(command: &EnergyModelEditorCommand, doc: &ArtifactView<'_, EnergyModelSnapshot>, view_state: Option<&semio_plugin::ViewModel>) -> Option<Result<Emit<EnergyModelMutation, EnergyModelConfigMutation>, Fault>> {
    let plan = match command {
        EnergyModelEditorCommand::ViewPlan => true,
        EnergyModelEditorCommand::View3d => false,
        _ => return None,
    };
    Some(model_window::view::mutations(plan, &doc.snapshot.model.read(), view_state).map(|window_config_mutations| Emit {
        window_config_mutations,
        ui_scope: UiDirtyScope::Partial { window_bodies: vec![model_window::BODY_KEY.into()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements: true, measures: false, labels: false },
        ..Default::default()
    }))
}

/// 📈️ The verbs of the results window: view changes and kept runs publish window config, an export is one
/// download effect. `None` for every other command.
pub(super) fn results_emit(command: &EnergyModelEditorCommand, run: Option<semio_plugin::OriginalToolRunView<'_>>, view_state: Option<&semio_plugin::ViewModel>, stored: Option<&results_window::config::EnergyResultsWindowConfig>, system: crate::editor_config::display_units::UnitSystem) -> Option<Result<Emit<EnergyModelMutation, EnergyModelConfigMutation, NoDraftMutation>, Fault>> {
    let view = results_window::stored(stored);
    let publish = |next: results_window::config::ResultsViewState| -> Result<Emit<EnergyModelMutation, EnergyModelConfigMutation, NoDraftMutation>, Fault> { Ok(Emit { window_config_mutations: vec![results_window::view_mutation(view_state, next)?], ui_scope: UiDirtyScope::Partial { window_bodies: vec![results_window::BODY_KEY.into()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false }, ..Default::default() }) };
    let published = || -> Result<_, Fault> {
        let source = results_window::ledger_of(run).ok_or_else(|| refusal("energy.results.unavailable", "no results have been published yet", "es wurden noch keine Ergebnisse veröffentlicht"))?;
        let figures = crate::results_ledger::LedgerFigures::read(&source).ok_or_else(|| refusal("energy.results.unreadable", "the published results cannot be read", "die veröffentlichten Ergebnisse sind nicht lesbar"))?;
        Ok((figures, source))
    };
    Some(match command {
        EnergyModelEditorCommand::SetResultsView { field, value } => results_window::with_choice(&view, field, value).ok_or_else(|| refusal("app.command.invalid-payload", "this results choice is not admissible", "diese Auswahl ist nicht zulässig")).and_then(publish),
        EnergyModelEditorCommand::KeepResultsRun => published().and_then(|(figures, source)| publish(results_window::with_kept_run(&view, &figures, &source))),
        EnergyModelEditorCommand::DiscardResultsRuns => publish(results_window::config::ResultsViewState { kept: String::new(), kept_count: 0, ..view.clone() }),
        EnergyModelEditorCommand::ExportResults { format } => published().and_then(|(figures, source)| {
            let locale = view_state.ok_or_else(|| refusal("energy.results.window-required", "an export requires a results window", "ein Export braucht ein Ergebnisfenster"))?.locale;
            let (filename, mime_type, data) = results_window::export(&figures, &source, &view, format, crate::editor_results::report::Measure { system, locale })?;
            Ok(Emit::effect(semio_plugin::kernel::Effect::DownloadMediaExport { filename, mime_type, data, encoding: None }))
        }),
        _ => return None,
    }
    .map_err(|fault| localized(fault, view_state.map(|view| view.locale))))
}

#[cfg(test)]
#[test]
fn results_freshness_requires_matching_recorded_inputs(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("🧪️fixtures/freshness.json")).unwrap();
 let settings=|v:&serde_json::Value|{let a=v.as_array().unwrap();crate::session::EnergyRunSettings{zone_timestep_minutes:a[0].as_u64().unwrap() as u32,system_timestep_minutes:a[1].as_u64().unwrap() as u32,warmup_days:a[2].as_u64().unwrap() as u32}};
 for case in cases.as_array().unwrap(){let state=if case["state"]=="running"{semio_framework_tool_run::ToolRunState::Running}else{semio_framework_tool_run::ToolRunState::Complete};let revision=case["revision"].as_u64().map(|n|[n as u8;32]);let record=crate::session::EnergyRunRecord{settings:(!case["recorded"].is_null()).then(||settings(&case["recorded"])),..Default::default()};assert_eq!(results_current_parts(state,[case["base"].as_u64().unwrap() as u8;32],revision,&record,settings(&case["current"])),case["expected"].as_bool().unwrap(),"{}",case["name"]);}
}


#[cfg(test)]
#[test]
fn unchanged_ip_numeric_input_uses_current_entity_and_field() {
    use crate::editor_config::display_units::{Dimension, UnitSystem};
    let mut model = crate::examples::bestest_650::model();
    model.mechanical_ventilations[0].design_flow_m3_s = 0.000123456789123;
    let snapshot = crate::snapshot::EnergyModelSnapshot::from_model(&model).unwrap();
    let view = snapshot.model.read();
    let (family, index) = catalogue::resolve(&view, "64").unwrap();
    let row = catalogue::row(&view, &family.family, index).unwrap();
    let field = catalogue::fields(family, &row).into_iter().find(|field| field.name == "design_flow_m3_s").unwrap();
    let input = field.input.as_ref().unwrap();
    let raw = field.value.as_f64().unwrap();
    let dimension = Dimension::of_field(&input.unit, &field.name).unwrap();
    let held = (raw * input.factor).to_string();
    let original = raw.to_string();
    let shown = UnitSystem::Ip.shown(dimension, &held);
    let unchanged = UnitSystem::Ip.entered(dimension, &shown, &held);
    let check = |typed: &str, held: &str, original: &str, value: &str| current_ip_unchanged(&view, "64", &field.name, typed, held, dimension.unit().id, original, value);
    assert_eq!(check(&shown, &held, &original, &unchanged).unwrap(), true);
    assert!(check(&shown, &held, "0.5", &unchanged).is_err());
    let changed = "2";
    let entered = UnitSystem::Ip.entered(dimension, changed, &held);
    assert_eq!(check(changed, &held, &original, &entered).unwrap(), false);
    assert!(catalogue::set(&view, "64", &field.name, "").is_err());
}

#[cfg(test)]
#[test]
fn surface_results_index_borrows_original_surface_and_opening_labels() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧪️fixtures/surface-export-names.json")).unwrap();
    let mut model = crate::examples::bestest_650::model();
    let surface = model.surfaces[0].clone();
    let opening = model.fenestrations[0].clone();
    model.surfaces = law["surfaces"].as_array().unwrap().iter().map(|row| {
        let mut item = surface.clone();
        item.id.0 = row["id"].as_u64().unwrap() as u32;
        item.name = row["name"].as_str().unwrap().into();
        item
    }).collect();
    model.fenestrations = law["openings"].as_array().unwrap().iter().map(|row| {
        let mut item = opening.clone();
        item.id.0 = row["id"].as_u64().unwrap() as u32;
        item.surface_id = model.surfaces[0].id;
        item.name = row["name"].as_str().unwrap().into();
        item
    }).collect();
    let snapshot = EnergyModelSnapshot::from_model(&model).unwrap();
    let latch = crate::snapshot::state::ProjectionFault::default();
    let view = snapshot.model.read();
    let rows = view.rows(&latch);
    let names = surface_result_names(&rows);
    for row in law["lookup"].as_array().unwrap() {
        let id = row["id"].as_u64().unwrap() as u32;
        assert_eq!(names.get(&id).copied().unwrap_or_default(), row["name"].as_str().unwrap());
    }
    let first = rows.surfaces.native().next().unwrap();
    assert!(std::ptr::eq(names[&first.id.0], first.name.get().as_str()));
    assert!(latch.finish().is_ok());
}
