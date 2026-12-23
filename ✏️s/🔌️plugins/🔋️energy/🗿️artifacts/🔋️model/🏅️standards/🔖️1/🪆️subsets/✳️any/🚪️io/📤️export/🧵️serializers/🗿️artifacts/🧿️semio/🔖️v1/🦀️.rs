//! 🛰️ model -> semio hubs. The energy model is in metres, right handed, `z` up, and a surface ring runs counter-clockwise seen from outside.

use crate::epjson::aperture_rectangle;
use crate::model::{Fenestration, Model, Surface, SurfaceClass};
use crate::snapshot::EnergyModelSnapshot;
use semio_framework_diagnostic::{Diagnostic, Severity, TextSpan};
use semio_framework_value::{FromValue, ToValue, ValueError};
use std::collections::BTreeSet;

#[path = "🏛️model/🦀️.rs"]
pub mod building;
#[path = "🔺️mesh/🦀️.rs"]
pub mod mesh;
#[path = "🧊️brep/🦀️.rs"]
pub mod brep;
#[path = "📊️table/🦀️.rs"]
pub mod table;

/// 🧾️ The engine model behind a snapshot.
pub fn plain_model(snapshot: &EnergyModelSnapshot) -> Result<Model, ValueError> {
    Model::from_value(snapshot.model.to_value())
}

/// ⚠️ One typed loss of a hub conversion.
pub fn loss(code: &'static str, message: impl Into<String>) -> Diagnostic {
    let mut diagnostic = Diagnostic::error(code, TextSpan::at(1, 1), message);
    diagnostic.severity = Severity::Warning;
    diagnostic
}

/// 🧮️ Every non-geometric collection a geometry hub cannot carry, one diagnostic per kind.
pub fn physics_losses(model: &Model) -> Vec<Diagnostic> {
    let schedules = &model.schedules;
    let counted: [(&'static str, &str, usize); 25] = [
        ("energy.hub.materials-dropped", "materials", model.materials.len() + model.glazing_materials.len() + model.gas_materials.len()),
        ("energy.hub.constructions-dropped", "constructions and their surface assignments", model.constructions.len()),
        ("energy.hub.people-dropped", "people gains", model.people.len()),
        ("energy.hub.lighting-dropped", "lighting gains", model.lighting.len()),
        ("energy.hub.equipment-dropped", "equipment gains", model.equipment.len()),
        ("energy.hub.schedules-dropped", "schedules", schedules.constants.len() + schedules.daily.len() + schedules.weekly.len() + schedules.annual.len() + schedules.time_series.len()),
        ("energy.hub.thermostats-dropped", "thermostats and humidistats", model.thermostats.len() + model.humidistats.len() + model.setpoint_managers.len()),
        ("energy.hub.hvac-dropped", "HVAC systems and zone equipment", model.ideal_loads.len() + model.zone_equipment.len() + model.air_loops.len() + model.plant_loops.len() + model.outdoor_air_systems.len()),
        ("energy.hub.infiltration-dropped", "infiltration and ventilation definitions", model.infiltrations.len() + model.mechanical_ventilations.len() + usize::from(model.airflow_network.is_some())),
        ("energy.hub.shading-dropped", "shading surfaces", model.shading_surfaces.len()),
        ("energy.hub.space-lists-dropped", "space lists", model.space_lists.len()),
        ("energy.hub.enclosures-dropped", "thermal enclosures", model.thermal_enclosures.len()),
        ("energy.hub.adjacency-dropped", "adjacency pairs", model.adjacency_pairs.len()),
        ("energy.hub.electrical-dropped", "electrical systems", model.electrical_load_centers.len() + model.pv_systems.len() + model.battery_storage.len()),
        ("energy.hub.shw-dropped", "hot water systems", model.shw_systems.len()),
        ("energy.hub.solar-thermal-dropped", "solar thermal systems", model.solar_thermal_systems.len()),
        ("energy.hub.refrigeration-dropped", "refrigeration systems", model.refrigeration_systems.len()),
        ("energy.hub.water-dropped", "water systems", model.water_systems.len()),
        ("energy.hub.faults-dropped", "fault definitions", model.faults.len()),
        ("energy.hub.outputs-dropped", "output requests", model.output_variables.len()),
        ("energy.hub.sizing-dropped", "sizing objects", model.sizing_objects.len()),
        ("energy.hub.daylighting-dropped", "daylighting zones", model.daylight_zones.len()),
        ("energy.hub.room-air-dropped", "room air models", model.room_air_models.len()),
        ("energy.hub.site-dropped", "site location and north axis", usize::from([model.site.latitude_deg, model.site.longitude_deg, model.site.elevation_m, model.site.north_axis_deg].iter().any(|value| *value != 0.0))),
        ("energy.hub.run-settings-dropped", "record of run period and ground temperatures", 1),
    ];
    counted.iter().filter(|(_, _, count)| *count > 0).map(|(code, what, count)| loss(code, format!("{count} {what} are not carried"))).collect()
}

/// 🪟️ One aperture with its outline resolved against its host.
pub struct Opening<'a> {
    pub window: &'a Fenestration,
    pub ring: Vec<[f64; 3]>,
}

/// 🪟️ The apertures of a host, placed by the artifact's own epJSON aperture convention when they state no polygon.
pub fn openings<'a>(model: &'a Model, host: &Surface, diagnostics: &mut Vec<Diagnostic>) -> Vec<Opening<'a>> {
    let windows: Vec<&Fenestration> = model.fenestrations.iter().filter(|window| window.surface_id == host.id).collect();
    let count = windows.len();
    let mut openings = Vec::new();
    for (index, window) in windows.into_iter().enumerate() {
        match aperture_rectangle(host, window, index, count) {
            Some(ring) => {
                if window.vertices_m.is_empty() {
                    diagnostics.push(loss("energy.hub.window-outline-derived", format!("window {:?} states no polygon; its outline is derived from area, height and sill", window.name)));
                }
                openings.push(Opening { window, ring });
            }
            None => diagnostics.push(loss("energy.hub.window-unplaceable", format!("window {:?} has no outline and cannot be placed on {:?}", window.name, host.name))),
        }
    }
    openings
}

/// 🏷️ Names usable as ids: the authored name when it is non-empty and unused, else `<prefix>-<id>`.
#[derive(Default)]
pub struct Ids(BTreeSet<String>);

impl Ids {
    pub fn take(&mut self, name: &str, prefix: &str, id: u32) -> String {
        let mut candidate = if name.is_empty() { format!("{prefix}-{id}") } else { name.to_string() };
        while !self.0.insert(candidate.clone()) {
            candidate = format!("{candidate}#{id}");
        }
        candidate
    }
}

/// 🔤️ The stable camel case tag of a surface class.
pub fn class_tag(class: SurfaceClass) -> &'static str {
    match class {
        SurfaceClass::ExteriorWall => "exteriorWall",
        SurfaceClass::InteriorWall => "interiorWall",
        SurfaceClass::Roof => "roof",
        SurfaceClass::Ceiling => "ceiling",
        SurfaceClass::Floor => "floor",
        SurfaceClass::Interzone => "interzone",
        SurfaceClass::Adiabatic => "adiabatic",
        SurfaceClass::Ground => "ground",
    }
}

/// 🔤️ The class a camel case tag names.
pub fn class_of_tag(tag: &str) -> Option<SurfaceClass> {
    use SurfaceClass::*;
    [ExteriorWall, InteriorWall, Roof, Ceiling, Floor, Interzone, Adiabatic, Ground].into_iter().find(|class| class_tag(*class) == tag)
}

/// 🧭️ The unit Newell normal of a ring, or none for a degenerate one.
pub fn newell(ring: &[[f64; 3]]) -> Option<[f64; 3]> {
    let mut normal = [0.0; 3];
    for (index, a) in ring.iter().enumerate() {
        let b = ring[(index + 1) % ring.len()];
        normal[0] += (a[1] - b[1]) * (a[2] + b[2]);
        normal[1] += (a[2] - b[2]) * (a[0] + b[0]);
        normal[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    let length = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
    (length > 1e-12).then(|| [normal[0] / length, normal[1] / length, normal[2] / length])
}

/// 🧾️ What the EnergyPlus subset of the epJSON and IDF codec never writes, one diagnostic per kind.
pub fn unwritten_by_epjson(model: &Model) -> Vec<Diagnostic> {
    const WRITTEN: [&str; 6] = ["energy.hub.materials-dropped", "energy.hub.constructions-dropped", "energy.hub.people-dropped", "energy.hub.lighting-dropped", "energy.hub.equipment-dropped", "energy.hub.schedules-dropped"];
    const PARTLY: [&str; 6] = ["energy.hub.thermostats-dropped", "energy.hub.hvac-dropped", "energy.hub.infiltration-dropped", "energy.hub.outputs-dropped", "energy.hub.sizing-dropped", "energy.hub.site-dropped"];
    let mut diagnostics: Vec<Diagnostic> = physics_losses(model).into_iter().filter(|diagnostic| {
        let code = diagnostic.code.as_str();
        !WRITTEN.contains(&code) && !PARTLY.contains(&code) && code != "energy.hub.run-settings-dropped"
    }).collect();
    let unwritten = [
        ("spaces", model.spaces.len()),
        ("humidistats and setpoint managers", model.humidistats.len() + model.setpoint_managers.len()),
        ("zone equipment assignments, air loops, plant loops and outdoor air systems", model.zone_equipment.len() + model.air_loops.len() + model.plant_loops.len() + model.outdoor_air_systems.len()),
        ("mechanical ventilations and airflow networks", model.mechanical_ventilations.len() + usize::from(model.airflow_network.is_some())),
        ("annual schedules", model.schedules.annual.len()),
    ];
    diagnostics.extend(unwritten.iter().filter(|(_, count)| *count > 0).map(|(what, count)| loss("energy.epjson.unwritten", format!("{count} {what} are not written"))));
    diagnostics
}
