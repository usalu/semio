//! 📰️ model <- epJSON
//!
//! ⚡️ Exact inverse of the export leaf (`🚪️io/📤️export/…/⚡️epjson/🔖️25.2/✳️any/🦀️.rs`), reading a
//! real EnergyPlus 25.2 `epJSON` document with [`pack::json::parse`] and no third-party translator.
//! Two laws hold and are tested:
//!
//! 1. **Round trip.** `export → import → export` is byte-identical for every document this codec
//!    itself wrote (`round_trip_of_every_bestest_case_is_byte_identical`).
//! 2. **Nothing silently dropped.** An object of a type outside the covered subset, a field the
//!    decoder does not read, a skipped object and every approximation each become a localized
//!    [`Notice`] naming the object type and name, never a quiet default.
//!
//! A window whose construction is a layered `WindowMaterial:Glazing`/`:Gas` stack decodes into a
//! [`Fenestration`] bound to that construction, with its fallback optics read from the window's own
//! `WindowMaterial:SimpleGlazingSystem`; sill and height are measured along the host's "up" whatever
//! corner a ring starts at.
//!
//! Entity numbering is re-minted here (epJSON identifies everything by NAME), one contiguous block
//! per collection, so the two directions compose: names, layer order, surface order and window
//! order all survive, which is what makes law 1 hold without an id side-channel.
//!
//! @see https://energyplus.readthedocs.io/en/latest/schema.html
//! @see ../../../../../../../../../../../../.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/📓️w6-epjson-io.md
use crate::air_exchange::InfiltrationMethod;
use crate::export::epjson::{glazing_material_name, is_contract_output, parse_output_cadence, surface_basis, surface_normal, CONSTANT_DESIGN_FLOW_COEFFICIENTS, CONTRACT_OUTPUT_METERS, DUAL_SETPOINT_CONTROL_SCHEDULE, WallInfiltrationExchange};
use crate::export::report::notice;
use semio_framework_diagnostic::notice::{Notice, Noticed};
use crate::model::{
    Construction, EntityId, EquipmentGain, Fenestration, GasKind, GasMaterial, GlazingMaterial, GroundTemperatureConfig, IdealLoadsSystem, Infiltration, LightingGain, Material, Model, OutputVariableSpec, OutsideBoundary,
    PeopleGain, ShadingSurface, Site, Space, Surface, SurfaceClass, Thermostat, Zone,
};
use crate::schedule::ScheduleId;
use crate::schedule::{AnnualSchedule, CompactScheduleRule, ConstantSchedule, DailySchedule, ScheduleInterpolation, WeeklySchedule};
use crate::snapshot::EnergyModelSnapshot;
use semio_framework_pack_json::{Object, Value};
use std::collections::{BTreeMap, BTreeSet};

#[path = "🔎️audit/🦀️.rs"]
mod field_audit;

#[path = "🚪️doors/🦀️.rs"]
mod doors;
pub use field_audit::known_object_types;
use field_audit::audit;

#[path = "🗓️schedules/🦀️.rs"]
mod schedule_decoder;
pub use schedule_decoder::schedule_id_from_name;
use schedule_decoder::{decode_schedules, ScheduleNames};
pub(crate) use schedule_decoder::compose_schedule;

//#region 🔖️Bases
/// 🔢️ First minted [`EntityId`] of each collection; epJSON has no ids, so the two directions agree
/// on names and on these blocks instead.
const ZONE_BASE: u32 = 1;
const MATERIAL_BASE: u32 = 1_000;
const CONSTRUCTION_BASE: u32 = 2_000;
const SURFACE_BASE: u32 = 3_000;
const FENESTRATION_BASE: u32 = 4_000;
const GAIN_BASE: u32 = 5_000;
const HVAC_BASE: u32 = 6_000;
const SPACE_BASE: u32 = 7_000;
const SHADING_BASE: u32 = 8_000;

/// 🧱️ Conductivity assumed for a `Material:NoMass` layer, whose thickness EnergyPlus does not
/// state. `thickness = thermal_resistance × this`, so the export leaf's `R = thickness /
/// conductivity` reproduces the original resistance exactly — the round trip is on R, not on the
/// (unrecoverable) thickness.
pub const NO_MASS_CONDUCTIVITY_W_M_K: f64 = 0.04;
//#endregion 🔖️Bases

//#region 🔖️Report
/// 📋️ One decoded document plus everything the decoder could not represent faithfully.
#[derive(Clone, Debug)]
pub struct EpJsonImport {
    pub model: Model,
    pub diagnostics: Vec<Notice>,
}
//#endregion 🔖️Report

//#region 🔖️Readers
fn objects<'a>(root: &'a Object, kind: &str) -> Vec<(&'a str, &'a Object)> {
    match root.get(kind) {
        Some(Value::Object(group)) => group.iter().filter_map(|(name, value)| if let Value::Object(fields) = value { Some((name, fields)) } else { None }).collect(),
        _ => Vec::new(),
    }
}

fn number(fields: &Object, key: &str) -> Option<f64> {
    fields.get(key).and_then(Value::as_f64)
}

fn number_or(fields: &Object, key: &str, fallback: f64) -> f64 {
    number(fields, key).unwrap_or(fallback)
}

fn text<'a>(fields: &'a Object, key: &str) -> Option<&'a str> {
    fields.get(key).and_then(Value::as_str)
}

fn flag(fields: &Object, key: &str, fallback: bool) -> bool {
    match text(fields, key) {
        Some("Yes") => true,
        Some("No") => false,
        _ => fallback,
    }
}

fn vertices_of(fields: &Object) -> Vec<[f64; 3]> {
    match fields.get("vertices") {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|item| {
                let Value::Object(vertex) = item else { return None };
                Some([number_or(vertex, "vertex_x_coordinate", 0.0), number_or(vertex, "vertex_y_coordinate", 0.0), number_or(vertex, "vertex_z_coordinate", 0.0)])
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// 🔶️ Every `vertex_<n>_…` corner the aperture states, in order, stopping at the first gap.
///
/// `FenestrationSurface:Detailed` itself names four, but a document this codec wrote for an
/// aperture carrying its own polygon states as many as that polygon has — and since ticket
/// 26/09/16/ENERGY-3D-MODEL-TREE-INSPECTOR a semio [`Fenestration`] has somewhere to keep them,
/// so they are read rather than truncated.
fn aperture_corners(fields: &Object) -> Vec<[f64; 3]> {
    let mut corners = Vec::new();
    for index in 1.. {
        let Some(x) = number(fields, &format!("vertex_{index}_x_coordinate")) else { break };
        corners.push([x, number_or(fields, &format!("vertex_{index}_y_coordinate"), 0.0), number_or(fields, &format!("vertex_{index}_z_coordinate"), 0.0)]);
    }
    corners
}

fn aperture_area(corners: &[[f64; 3]]) -> f64 {
    let Some(origin) = corners.first() else { return 0.0 };
    let mut sum = [0.0; 3];
    for pair in corners[1..].windows(2) {
        let a = std::array::from_fn::<_, 3, _>(|i| pair[0][i] - origin[i]);
        let b = std::array::from_fn::<_, 3, _>(|i| pair[1][i] - origin[i]);
        sum[0] += a[1] * b[2] - a[2] * b[1];
        sum[1] += a[2] * b[0] - a[0] * b[2];
        sum[2] += a[0] * b[1] - a[1] * b[0];
    }
    sum[0].hypot(sum[1]).hypot(sum[2]) * 0.5
}
//#endregion 🔖️Readers

//#region 🔖️Decoder
/// 📥️ Decodes an epJSON document tree into a [`Model`] plus its import report.
pub fn decode_model(document: &Value) -> Result<EpJsonImport, String> {
    let Value::Object(root) = document else { return Err("epJSON: the document root must be an object".to_string()) };
    let mut diagnostics = Vec::new();
    audit(root, &mut diagnostics);
    for kind in ["Building", "Site:Location", "Site:GroundTemperature:BuildingSurface", "RunPeriod"] {
        for (name, _) in objects(root, kind).iter().skip(1) {
            diagnostics.push(notice("epjson.object.surplus", kind, name, "only the first object of this type is read", "nur das erste Objekt dieses Typs wird gelesen"));
        }
    }
    let mut model = Model::default();

    let building = objects(root, "Building");
    let Some((building_name, building_fields)) = building.first() else { return Err("epJSON: no Building object — EnergyPlus itself requires one".to_string()) };
    model.name = (*building_name).to_string();
    model.version = objects(root, "Version").first().and_then(|(_, fields)| text(fields, "version_identifier")).unwrap_or("25.2").to_string();

    let location = objects(root, "Site:Location");
    let site_fields = location.first().map(|(_, fields)| *fields);
    model.site = Site {
        latitude_deg: site_fields.and_then(|fields| number(fields, "latitude")).unwrap_or(0.0),
        longitude_deg: site_fields.and_then(|fields| number(fields, "longitude")).unwrap_or(0.0),
        elevation_m: site_fields.and_then(|fields| number(fields, "elevation")).unwrap_or(0.0),
        time_zone_hours: site_fields.and_then(|fields| number(fields, "time_zone")).unwrap_or(0.0),
        north_axis_deg: number_or(building_fields, "north_axis", 0.0),
    };

    if let Some((_, ground)) = objects(root, "Site:GroundTemperature:BuildingSurface").first() {
        const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
        let mut monthly = [18.0f64; 12];
        for (index, month) in MONTHS.iter().enumerate() {
            monthly[index] = number_or(ground, &format!("{month}_ground_temperature"), 18.0);
        }
        model.ground_temperature = GroundTemperatureConfig { building_surface_c: monthly, shallow_c: monthly, deep_c: monthly[0] };
    }

    if let Some((_, period)) = objects(root, "RunPeriod").first() {
        model.run_period = crate::calendar::RunPeriod {
            start_month: number_or(period, "begin_month", 1.0) as u8,
            start_day: number_or(period, "begin_day_of_month", 1.0) as u8,
            end_month: number_or(period, "end_month", 12.0) as u8,
            end_day: number_or(period, "end_day_of_month", 31.0) as u8,
            year: number_or(period, "begin_year", crate::calendar::RunPeriod::default().year as f64) as u16,
        };
    }

    let schedules = decode_schedules(root, &mut model, &mut diagnostics);
    let geometry = Geometry::of(root);
    let material_names = decode_materials(root, &mut model, &mut diagnostics);
    let glazing = decode_constructions(root, &mut model, &material_names, &mut diagnostics);
    let zone_names = decode_zones(root, &mut model);
    decode_surfaces(root, &mut model, &zone_names, &geometry, &mut diagnostics);
    let floor_areas = derive_zone_geometry(root, &mut model, &mut diagnostics);
    decode_apertures(root, &mut model, &glazing, &geometry, &mut diagnostics);
    decode_shading(root, &mut model, &schedules, &geometry, &mut diagnostics);
    let targets = Targets::of(root, &zone_names);
    let wall_exchange = objects(root, "ZoneInfiltration:DesignFlowRate").iter().any(|(_, fields)| text(fields, "design_flow_rate_calculation_method").is_some_and(|method| method.eq_ignore_ascii_case("Flow/ExteriorWallArea"))).then(|| WallInfiltrationExchange::from_document(root)).flatten();
    let wall_zones = wall_exchange.as_ref().map(|exchange| exchange.model_zone_ids(&model, |zone| zone.name.clone(), |surface| surface.name.clone()));
    decode_gains(root, &mut model, &floor_areas, &targets, &schedules, wall_exchange.as_ref().zip(wall_zones.as_ref()), &mut diagnostics);
    decode_hvac(root, &mut model, &targets, &schedules, &mut diagnostics);
    decode_outputs(root, &mut model, &mut diagnostics);
    Ok(EpJsonImport { model, diagnostics })
}

/// 🧭️ How the document writes its vertices: their direction and whether they are relative to zone origins.
struct Geometry {
    clockwise: bool,
    origins: std::collections::BTreeMap<String, ([f64; 3], f64)>,
}

impl Geometry {
    fn of(root: &Object) -> Self {
        let rules = objects(root, "GlobalGeometryRules");
        let is = |key: &str, expected: &str| rules.first().and_then(|(_, fields)| text(fields, key)).is_some_and(|value| value.eq_ignore_ascii_case(expected));
        let relative = is("coordinate_system", "Relative");
        let origins = objects(root, "Zone")
            .into_iter()
            .filter(|_| relative)
            .map(|(name, fields)| (name.to_lowercase(), ([number_or(fields, "x_origin", 0.0), number_or(fields, "y_origin", 0.0), number_or(fields, "z_origin", 0.0)], number_or(fields, "direction_of_relative_north", 0.0))))
            .collect();
        Self { clockwise: is("vertex_entry_direction", "Clockwise") || is("vertex_entry_direction", "ClockWise"), origins }
    }

    /// 🌍️ A ring of a zone in world coordinates, wound counter-clockwise seen from outside.
    fn world(&self, zone: &str, mut ring: Vec<[f64; 3]>) -> Vec<[f64; 3]> {
        if !self.origins.is_empty() && let Some((origin, degrees)) = self.origins.get(&zone.to_lowercase()) {
            let (sin, cos) = degrees.to_radians().sin_cos();
            for vertex in &mut ring {
                let [x, y, z] = *vertex;
                *vertex = [origin[0] + x * cos + y * sin, origin[1] - x * sin + y * cos, origin[2] + z];
            }
        }
        if self.clockwise {
            ring.reverse();
        }
        ring
    }
}

/// 🪨️ EnergyPlus roughness key of a material, `MediumRough` when absent or unrecognized.
fn roughness(fields: &Object) -> crate::model::SurfaceRoughness {
    use crate::model::SurfaceRoughness;
    match fields.get("roughness").and_then(|value| value.as_str()) {
        Some("VeryRough") => SurfaceRoughness::VeryRough,
        Some("Rough") => SurfaceRoughness::Rough,
        Some("MediumSmooth") => SurfaceRoughness::MediumSmooth,
        Some("Smooth") => SurfaceRoughness::Smooth,
        Some("VerySmooth") => SurfaceRoughness::VerySmooth,
        _ => SurfaceRoughness::MediumRough,
    }
}

fn decode_materials(root: &Object, model: &mut Model, diagnostics: &mut Vec<Notice>) -> Vec<String> {
    let mut names = Vec::new();
    let mut next = MATERIAL_BASE;
    let push = |model: &mut Model, names: &mut Vec<String>, material: Material| {
        names.push(material.name.clone());
        model.materials.push(material);
    };
    for (name, fields) in objects(root, "Material") {
        let material = Material {
            id: EntityId(next),
            name: name.to_string(),
            roughness: roughness(fields),
            thickness_m: number_or(fields, "thickness", 0.0),
            conductivity_w_m_k: number_or(fields, "conductivity", 0.0),
            density_kg_m3: number_or(fields, "density", 0.0),
            specific_heat_j_kg_k: number_or(fields, "specific_heat", 0.0),
            thermal_absorptance: number_or(fields, "thermal_absorptance", 0.9),
            solar_absorptance: number_or(fields, "solar_absorptance", 0.7),
            visible_absorptance: number_or(fields, "visible_absorptance", 0.7),
        };
        next += 1;
        push(model, &mut names, material);
    }
    for (name, fields) in objects(root, "Material:NoMass") {
        let resistance = number_or(fields, "thermal_resistance", 0.001);
        let material = Material {
            id: EntityId(next),
            name: name.to_string(),
            roughness: roughness(fields),
            thickness_m: resistance * NO_MASS_CONDUCTIVITY_W_M_K,
            conductivity_w_m_k: NO_MASS_CONDUCTIVITY_W_M_K,
            density_kg_m3: 0.0,
            specific_heat_j_kg_k: 0.0,
            thermal_absorptance: number_or(fields, "thermal_absorptance", 0.9),
            solar_absorptance: number_or(fields, "solar_absorptance", 0.7),
            visible_absorptance: number_or(fields, "visible_absorptance", 0.7),
        };
        next += 1;
        push(model, &mut names, material);
    }
    for (name, fields) in objects(root, "WindowMaterial:Glazing") {
        model.glazing_materials.push(GlazingMaterial {
            id: EntityId(next),
            name: name.to_string(),
            thickness_m: number_or(fields, "thickness", 0.003),
            conductivity_w_m_k: number_or(fields, "conductivity", 0.9),
            solar_transmittance: number_or(fields, "solar_transmittance_at_normal_incidence", 0.0),
            solar_reflectance_front: number_or(fields, "front_side_solar_reflectance_at_normal_incidence", 0.0),
            solar_reflectance_back: number_or(fields, "back_side_solar_reflectance_at_normal_incidence", 0.0),
            visible_transmittance: number_or(fields, "visible_transmittance_at_normal_incidence", 0.0),
            visible_reflectance_front: number_or(fields, "front_side_visible_reflectance_at_normal_incidence", 0.0),
            visible_reflectance_back: number_or(fields, "back_side_visible_reflectance_at_normal_incidence", 0.0),
            infrared_transmittance: number_or(fields, "infrared_transmittance_at_normal_incidence", 0.0),
            infrared_emissivity_front: number_or(fields, "front_side_infrared_hemispherical_emissivity", 0.84),
            infrared_emissivity_back: number_or(fields, "back_side_infrared_hemispherical_emissivity", 0.84),
        });
        names.push(name.to_string());
        next += 1;
    }
    for (name, fields) in objects(root, "WindowMaterial:Gas") {
        let gas = match text(fields, "gas_type") {
            Some("Argon") => GasKind::Argon,
            Some("Krypton") => GasKind::Krypton,
            Some("Xenon") => GasKind::Xenon,
            Some("Air") => GasKind::Air,
            other => {
                diagnostics.push(notice("epjson.material.gas-approximated", "WindowMaterial:Gas", name, format!("gas type \"{}\" reads as air", other.unwrap_or_default()), format!("die Gasart \"{}\" wird als Luft gelesen", other.unwrap_or_default())));
                GasKind::Air
            }
        };
        model.gas_materials.push(GasMaterial { id: EntityId(next), name: name.to_string(), thickness_m: number_or(fields, "thickness", 0.012), gas });
        names.push(name.to_string());
        next += 1;
    }
    names
}

/// 🪟️ Returns `(construction name, u, shgc, vlt)` for every simple-glazing construction, which the
/// aperture pass consumes instead of storing as a [`Construction`] — a semio [`Fenestration`]
/// carries those three numbers directly and the export leaf regenerates the construction.
fn decode_constructions(root: &Object, model: &mut Model, material_names: &[String], diagnostics: &mut Vec<Notice>) -> Vec<(String, f64, f64, f64)> {
    const LAYER_KEYS: [&str; 10] = ["outside_layer", "layer_2", "layer_3", "layer_4", "layer_5", "layer_6", "layer_7", "layer_8", "layer_9", "layer_10"];
    let glazing_materials: Vec<(String, f64, f64, f64)> = objects(root, "WindowMaterial:SimpleGlazingSystem")
        .into_iter()
        .map(|(name, fields)| (name.to_string(), number_or(fields, "u_factor", 0.0), number_or(fields, "solar_heat_gain_coefficient", 0.0), number_or(fields, "visible_transmittance", 0.0)))
        .collect();
    let materials = doors::first_named(material_names, String::as_str);
    let glazing_names = doors::first_named(&glazing_materials, |(name, _, _, _)| name);
    let mut glazing_constructions = Vec::new();
    let mut next = CONSTRUCTION_BASE;
    for (name, fields) in objects(root, "Construction") {
        let layers: Vec<&str> = LAYER_KEYS.iter().filter_map(|key| text(fields, key)).collect();
        if let Some(single) = layers.first().filter(|_| layers.len() == 1).and_then(|layer| doors::named(&glazing_names, Some(layer))).map(|index| &glazing_materials[index]) {
            glazing_constructions.push((name.to_string(), single.1, single.2, single.3));
            continue;
        }
        let mut ids = Vec::new();
        for (index, layer) in layers.iter().enumerate() {
            match doors::named(&materials, Some(layer)) {
                Some(position) => ids.push(EntityId(MATERIAL_BASE + position as u32)),
                None => {
                    diagnostics.push(notice("epjson.construction.unknown-layer", "Construction", name, format!("layer {index} \"{layer}\" is not an imported material and is left out"), format!("die Schicht {index} \"{layer}\" ist kein übernommenes Material und fehlt")));
                }
            }
        }
        model.constructions.push(Construction { id: EntityId(next), name: name.to_string(), layer_material_ids: ids });
        next += 1;
    }
    glazing_constructions
}

fn decode_zones(root: &Object, model: &mut Model) -> Vec<String> {
    let mut names = Vec::new();
    for (index, (name, fields)) in objects(root, "Zone").into_iter().enumerate() {
        model.zones.push(Zone {
            id: EntityId(ZONE_BASE + index as u32),
            name: name.to_string(),
            volume_m3: number_or(fields, "volume", 0.0),
            multiplier: number_or(fields, "multiplier", 1.0) as u32,
            conditioned: false,
            part_of_total_floor_area: flag(fields, "part_of_total_floor_area", true),
        });
        names.push(name.to_string());
    }
    let zones = doors::first_named(&names, String::as_str);
    for (index, (name, fields)) in objects(root, "Space").into_iter().enumerate() {
        let Some(zone) = text(fields, "zone_name").and_then(|zone| names.iter().position(|candidate| candidate.eq_ignore_ascii_case(zone))) else { continue };
        model.spaces.push(Space { id: EntityId(SPACE_BASE + index as u32), name: name.to_string(), zone_id: EntityId(ZONE_BASE + zone as u32), floor_area_m2: number_or(fields, "floor_area", 0.0) });
    }
    names
}

fn decode_surfaces(root: &Object, model: &mut Model, zone_names: &[String], geometry: &Geometry, diagnostics: &mut Vec<Notice>) {
    const KIND: &str = "BuildingSurface:Detailed";
    let rows = objects(root, KIND);
    let surface_names = doors::first_named(&rows, |(name, _)| name);
    let zones = doors::first_named(zone_names, String::as_str);
    let constructions = doors::first_named(&model.constructions, |row| &row.name);
    for (index, (name, fields)) in rows.iter().enumerate() {
        let zone_name = text(fields, "zone_name").unwrap_or_default();
        let Some(zone) = doors::named(&zones, Some(zone_name)) else {
            diagnostics.push(notice("epjson.surface.unknown-zone", KIND, name, "skipped, its zone is not defined", "übersprungen, seine Zone ist nicht definiert"));
            continue;
        };
        let construction = doors::named(&constructions, text(fields, "construction_name")).map(|position| model.constructions[position].id);
        let Some(construction_id) = construction else {
            diagnostics.push(notice("epjson.surface.unknown-construction", KIND, name, "skipped, its construction is not imported", "übersprungen, sein Aufbau wurde nicht übernommen"));
            continue;
        };
        let boundary_text = text(fields, "outside_boundary_condition").unwrap_or("Outdoors");
        let mut approximate = |to_en: &str, to_de: &str| diagnostics.push(notice("epjson.surface.boundary-approximated", KIND, name, format!("boundary condition \"{boundary_text}\" is read as {to_en}"), format!("die Randbedingung \"{boundary_text}\" wird als {to_de} gelesen")));
        let outside = match boundary_text.to_lowercase().as_str() {
            "outdoors" => OutsideBoundary::OutdoorAir,
            "ground" => OutsideBoundary::Ground,
            "adiabatic" => OutsideBoundary::Adiabatic,
            "othersidecoefficients" => OutsideBoundary::OtherSideTemperature,
            "surface" => match doors::named(&surface_names, text(fields, "outside_boundary_condition_object")) {
                Some(position) if position != index => OutsideBoundary::Interzone(EntityId(SURFACE_BASE + position as u32)),
                _ => {
                    approximate("adiabatic, its partner surface is missing", "adiabat, die Partnerfläche fehlt");
                    OutsideBoundary::Adiabatic
                }
            },
            "zone" | "space" => {
                approximate("adiabatic", "adiabat");
                OutsideBoundary::Adiabatic
            }
            other if other.starts_with("ground") || other == "foundation" => {
                approximate("ground", "Erdreich");
                OutsideBoundary::Ground
            }
            _ => {
                approximate("outdoor air", "Außenluft");
                OutsideBoundary::OutdoorAir
            }
        };
        let class = match (text(fields, "surface_type").unwrap_or("Wall").to_ascii_lowercase().as_str(), &outside) {
            ("roof", _) => SurfaceClass::Roof,
            ("ceiling", _) => SurfaceClass::Ceiling,
            ("floor", _) => SurfaceClass::Floor,
            (_, OutsideBoundary::Interzone(_)) => SurfaceClass::Interzone,
            (_, OutsideBoundary::Adiabatic) => SurfaceClass::Adiabatic,
            _ => SurfaceClass::ExteriorWall,
        };
        model.surfaces.push(Surface {
            id: EntityId(SURFACE_BASE + index as u32),
            name: (*name).to_string(),
            zone_id: EntityId(ZONE_BASE + zone as u32),
            class,
            vertices_m: geometry.world(zone_name, vertices_of(fields)),
            construction_id,
            outside_boundary_condition: outside,
            sun_exposed: text(fields, "sun_exposure").unwrap_or("SunExposed").eq_ignore_ascii_case("SunExposed"),
            wind_exposed: text(fields, "wind_exposure").unwrap_or("WindExposed").eq_ignore_ascii_case("WindExposed"),
            multiplier: 1,
        });
    }
}

/// 📦️ Accumulates geometric volumes and floor areas once, in the authored surface order.
fn derive_zone_geometry(root: &Object, model: &mut Model, diagnostics: &mut Vec<Notice>) -> BTreeMap<u32, f64> {
    let mut six_volumes: BTreeMap<_, f64> = model.zones.iter().filter(|zone| zone.volume_m3 <= 0.0 || zone.volume_m3.is_nan())
        .map(|zone| (zone.id.0, -0.0)).collect();
    let mut floor_areas = BTreeMap::new();
    for surface in &model.surfaces {
        if let Some(six) = six_volumes.get_mut(&surface.zone_id.0) {
            for term in six_volume_terms(&surface.vertices_m) { *six += term; }
        }
        if surface.class == SurfaceClass::Floor {
            *floor_areas.entry(surface.zone_id.0).or_insert(-0.0) += crate::geometry::surface_area_m2(&surface.vertices_m);
        }
    }
    for zone in &mut model.zones {
        let Some(six) = six_volumes.get(&zone.id.0) else { continue; };
        let volume = (*six / 6.0).abs();
        diagnostics.push(notice("epjson.zone.volume-derived", "Zone", &zone.name, format!("states no volume; {volume:.3} m3 is computed from its surfaces"), format!("nennt kein Volumen; {volume:.3} m3 werden aus den Flächen berechnet")));
        zone.volume_m3 = volume;
    }
    if let Some(spaces) = root.get("Space").and_then(Value::as_object) {
        let mut counts = BTreeMap::new();
        for space in &model.spaces { *counts.entry(space.zone_id.0).or_insert(0) += 1; }
        for space in &mut model.spaces {
            let stated = spaces.get(&space.name).and_then(Value::as_object).and_then(|fields| number(fields, "floor_area"));
            if stated.is_none() && counts.get(&space.zone_id.0) == Some(&1) {
                space.floor_area_m2 = floor_areas.get(&space.zone_id.0).copied().unwrap_or(-0.0);
            }
        }
    }
    floor_areas
}

/// 🧊️ The volume a closed set of outward wound polygons encloses.
pub fn enclosed_volume<'a>(rings: impl Iterator<Item = &'a [[f64; 3]]>) -> f64 {
    let six: f64 = rings.flat_map(six_volume_terms).sum();
    (six / 6.0).abs()
}

fn six_volume_terms(ring: &[[f64; 3]]) -> impl Iterator<Item = f64> + '_ {
    (1..ring.len().saturating_sub(1)).map(move |index| {
        let (a, b, c) = (ring[0], ring[index], ring[index + 1]);
        a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])
    })
}

fn decode_shading(root: &Object, model: &mut Model, schedules: &ScheduleNames, geometry: &Geometry, diagnostics: &mut Vec<Notice>) {
    const KIND: &str = "Shading:Building:Detailed";
    for (index, (name, fields)) in objects(root, KIND).into_iter().enumerate() {
        let transmittance_schedule_id = if text(fields, "transmittance_schedule_name").is_some_and(|value| !value.is_empty()) {
            let Some(id) = schedules.reference(fields, "transmittance_schedule_name", KIND, name, diagnostics) else { continue };
            Some(id)
        } else { None };
        model.shading_surfaces.push(ShadingSurface { id: EntityId(SHADING_BASE + index as u32), name: name.to_string(), vertices_m: geometry.world("", vertices_of(fields)), transmittance_schedule_id });
    }
}

fn projections_by_window<'a>(rows: &[(&str, &'a Object)]) -> std::collections::BTreeMap<&'a str, &'a Object> {
    let mut index = std::collections::BTreeMap::new();
    for &(_, fields) in rows {
        if let Some(window) = text(fields, "window_or_door_name") {
            index.entry(window).or_insert(fields);
        }
    }
    index
}

/// 🪟️ Decodes every `FenestrationSurface:Detailed`. The glazing is either a single-layer simple-glazing
/// construction (no `glazing_construction_id`) or a layered construction the window is bound to, whose
/// fallback optics come from the window's own `WindowMaterial:SimpleGlazingSystem`. `sill` and height are
/// the aperture's offset and extent along the host's own "up" ([`surface_basis`]), so they hold whichever
/// corner the ring starts at; the original ring determines its area.
fn decode_apertures(root: &Object, model: &mut Model, glazing: &[(String, f64, f64, f64)], geometry: &Geometry, diagnostics: &mut Vec<Notice>) {
    const KIND: &str = "FenestrationSurface:Detailed";
    let overhangs = objects(root, "Shading:Overhang:Projection");
    let fins = objects(root, "Shading:Fin:Projection");
    let fallbacks: Vec<(&str, f64, f64, f64)> = objects(root, "WindowMaterial:SimpleGlazingSystem")
        .into_iter()
        .map(|(material, fields)| (material, number_or(fields, "u_factor", 0.0), number_or(fields, "solar_heat_gain_coefficient", 0.0), number_or(fields, "visible_transmittance", 0.0)))
        .collect();
    let overhang_by_window = projections_by_window(&overhangs);
    let fin_by_window = projections_by_window(&fins);
    let constructions = doors::first_named(&model.constructions, |row| &row.name);
    let glazing_names = doors::first_named(glazing, |(name, _, _, _)| name);
    let fallback_names = doors::first_named(&fallbacks, |(name, _, _, _)| name);
    let openings = objects(root, KIND);
    let hosts = doors::first_named(&model.surfaces, |surface| &surface.name);
    let mirrored = doors::mirrored_openings(&openings, &hosts, model, glazing, geometry, diagnostics);
    let zones: std::collections::BTreeMap<_, _> = model.zones.iter().enumerate().map(|(index, zone)| (zone.id.0, index)).collect();
    let mut occupied = std::collections::BTreeSet::new();
    for (index, (name, fields)) in openings.into_iter().enumerate() {
        let Some(host) = doors::named(&hosts, text(fields, "building_surface_name"))
            .map(|index| model.surfaces[index].clone()) else {
            diagnostics.push(notice("epjson.fenestration.unknown-host", KIND, name, "skipped, its building surface is not imported", "übersprungen, seine Gebäudefläche wurde nicht übernommen"));
            continue;
        };
        if doors::left_out(name, &mirrored, &host, &occupied, diagnostics) { continue; }
        let zone_name = zones.get(&host.zone_id.0).map_or("", |index| model.zones[*index].name.as_str());
        let corners = geometry.world(zone_name, aperture_corners(fields));
        let doors_before = model.doors.len();
        let construction = text(fields, "construction_name");
        let stack = doors::named(&constructions, construction);
        if doors::decode_door(name, fields, &host, &corners, stack, model, diagnostics) {
            if model.doors.len() > doors_before { occupied.insert(host.id.0); }
            continue;
        }
        let construction = construction.unwrap_or_default();
        let simple = doors::named(&glazing_names, Some(construction)).map(|index| {
            let (_, u, shgc, vlt) = &glazing[index];
            (None, *u, *shgc, *vlt)
        });
        let layered = || {
            let stack = model.constructions[stack?].id;
            let index = doors::named(&fallback_names, Some(&glazing_material_name(name)))?;
            let (_, u, shgc, vlt) = fallbacks[index];
            Some((Some(stack), u, shgc, vlt))
        };
        let Some((glazing_construction_id, u_value, shgc, vlt)) = simple.or_else(layered) else {
            diagnostics.push(notice("epjson.fenestration.unknown-glazing", KIND, name, format!("skipped, construction \"{construction}\" is neither a simple glazing system nor a layered glazing with the window's own simple values"), format!("übersprungen, der Aufbau \"{construction}\" ist weder eine einfache Verglasung noch ein Schichtaufbau mit eigenen einfachen Fensterwerten")));
            continue;
        };
        if corners.len() < 3 {
            diagnostics.push(notice("epjson.fenestration.degenerate", KIND, name, "skipped, it has fewer than three corners", "übersprungen, es hat weniger als drei Ecken"));
            continue;
        }
        let surface_type = text(fields, "surface_type").unwrap_or("Window");
        if surface_type.eq_ignore_ascii_case("GlassDoor") {
            diagnostics.push(notice("epjson.fenestration.door-as-window", KIND, name, "imported as a window using the stated glazing; the door type is not preserved", "als Fenster mit der angegebenen Verglasung importiert; der Türtyp bleibt nicht erhalten"));
        } else if !surface_type.eq_ignore_ascii_case("Window") {
            diagnostics.push(notice("epjson.fenestration.type-approximated", KIND, name, format!("\"{surface_type}\" is read as a window"), format!("\"{surface_type}\" wird als Fenster gelesen")));
        }
        let (sill, height, area) = doors::extent_on_host(&host, &corners);
        let overhang = overhang_by_window.get(name).copied();
        let fin = fin_by_window.get(name).copied();
        occupied.insert(host.id.0);
        model.fenestrations.push(Fenestration {
            id: EntityId(FENESTRATION_BASE + index as u32),
            name: name.to_string(),
            surface_id: host.id,
            u_value_w_m2k: u_value,
            shgc,
            vlt,
            area_m2: area,
            height_m: height,
            sill_height_m: sill,
            frame_conductance_w_k: 0.0,
            divider_conductance_w_k: 0.0,
            overhang_depth_m: overhang.map_or(0.0, |shade| number_or(shade, "depth_as_fraction_of_window_door_height", 0.0) * height),
            overhang_offset_m: overhang.map_or(0.0, |shade| number_or(shade, "height_above_window_or_door", 0.0)),
            fin_depth_m: fin.map_or(0.0, |shade| number_or(shade, "left_depth_as_fraction_of_window_door_width", 0.0) * height),
            fin_offset_m: fin.map_or(0.0, |shade| number_or(shade, "left_extension_from_window_door", 0.0)),
            glazing_construction_id,
            vertices_m: corners,
        });
    }
    let windows: std::collections::BTreeSet<_> = model.fenestrations.iter().map(|window| window.name.as_str()).collect();
    for (kind, projections) in [("Shading:Overhang:Projection", overhangs), ("Shading:Fin:Projection", fins)] {
        for (name, fields) in projections {
            if !text(fields, "window_or_door_name").is_some_and(|window| windows.contains(window)) {
                diagnostics.push(notice("epjson.shading.unknown-window", kind, name, "skipped, its window is not imported", "übersprungen, sein Fenster wurde nicht übernommen"));
            }
        }
    }
}

/// 🎯️ What a gain or control may name: zones, zone lists and spaces, resolved to the zones they cover.
struct Targets {
    zones: BTreeMap<String, EntityId>,
    lists: std::collections::BTreeMap<String, Vec<String>>,
    spaces: std::collections::BTreeMap<String, String>,
}

impl Targets {
    fn of(root: &Object, zones: &[String]) -> Self {
        let lists = objects(root, "ZoneList")
            .into_iter()
            .map(|(name, fields)| {
                let members = fields.get("zones").and_then(Value::as_array).map_or_else(Vec::new, |rows| rows.iter().filter_map(|row| row.as_object().and_then(|row| text(row, "zone_name")).map(str::to_string)).collect());
                (name.to_lowercase(), members)
            })
            .collect();
        let spaces = objects(root, "Space").into_iter().filter_map(|(name, fields)| Some((name.to_lowercase(), text(fields, "zone_name")?.to_string()))).collect();
        let mut names = BTreeMap::new();
        for (index, zone) in zones.iter().enumerate() {
            let zone = zone.to_ascii_lowercase();
            let id = EntityId(ZONE_BASE + index as u32);
            names.entry(format!("{zone}_space")).or_insert(id);
            names.entry(zone).or_insert(id);
        }
        Self { zones: names, lists, spaces }
    }

    fn zone(&self, name: &str) -> Option<EntityId> {
        self.zones.get(&name.to_ascii_lowercase()).copied()
    }

    /// 🔎️ The zones `fields[key]` covers, noticed when the document defines none of that name.
    fn resolve(&self, fields: &Object, key: &str, kind: &str, subject: &str, diagnostics: &mut Vec<Notice>) -> Vec<EntityId> {
        let named = text(fields, key).unwrap_or_default();
        let zones = if let Some(zone) = self.zone(named) {
            vec![zone]
        } else {
            let key = named.to_lowercase();
            match (self.lists.get(&key), self.spaces.get(&key)) {
                (Some(members), _) => members.iter().filter_map(|member| self.zone(member)).collect(),
                (None, Some(zone)) => self.zone(zone).into_iter().collect(),
                _ => Vec::new(),
            }
        };
        if zones.is_empty() {
            diagnostics.push(notice("epjson.target.unknown-zone", kind, subject, format!("skipped, it names \"{named}\", which is no zone, zone list or space of this document"), format!("übersprungen, \"{named}\" ist weder Zone noch Zonenliste noch Raum dieses Dokuments")));
        }
        zones
    }
}

/// 🔁️ The export leaf names a gain `"{zone} {marker} {id}"` (no semio gain carries a name of its
/// own). Reading that id back keeps the codec's OWN output round-tripping byte-identically; a
/// foreign document whose names do not follow the scheme gets a fresh `GAIN_BASE`-sequenced id.
fn codec_gain_id(name: &str, marker: &str, zones: usize, next: &mut u32) -> EntityId {
    let own = name.rsplit_once(' ').filter(|(head, _)| zones == 1 && (head.ends_with(&format!(" {marker}")) || *head == marker)).and_then(|(_, id)| id.parse::<u32>().ok());
    match own {
        Some(id) => EntityId(id),
        None => {
            let id = *next;
            *next += 1;
            EntityId(id)
        }
    }
}

/// 🧮️ A per-floor-area value from an object's calculation method: stated per area, or a zone total divided by the zone floor, or a per-person value times the people density.
#[allow(clippy::too_many_arguments)]
fn per_area(area: f64, people_density: f64, fields: &Object, kind: &str, subject: &str, method_key: &str, default_method: &str, per_area_key: &str, total: (&str, &str), per_person: (&str, &str), diagnostics: &mut Vec<Notice>) -> Option<f64> {
    let method = text(fields, method_key).filter(|method| !method.is_empty()).unwrap_or(default_method);
    if method.eq_ignore_ascii_case("Watts/Area") || method.eq_ignore_ascii_case("People/Area") {
        return Some(number_or(fields, per_area_key, 0.0));
    }
    let value = if method.eq_ignore_ascii_case(total.0) && area > 0.0 {
        Some(number_or(fields, total.1, 0.0) / area)
    } else if method.eq_ignore_ascii_case(per_person.0) {
        if method.eq_ignore_ascii_case("Area/Person") {
            number(fields, per_person.1).filter(|area| *area > 0.0).map(|area| 1.0 / area)
        } else {
            Some(number_or(fields, per_person.1, 0.0) * people_density)
        }
    } else {
        None
    };
    match value {
        Some(value) => diagnostics.push(notice("epjson.gain.converted-per-area", kind, subject, format!("\"{method}\" is converted to {value:.6} per m2 of zone floor"), format!("\"{method}\" wird in {value:.6} je m2 Zonenboden umgerechnet"))),
        None => diagnostics.push(notice("epjson.gain.method-unsupported", kind, subject, format!("skipped, \"{method}\" cannot be converted without a zone floor area"), format!("übersprungen, \"{method}\" lässt sich ohne Bodenfläche der Zone nicht umrechnen"))),
    }
    value
}

fn decode_gains(root: &Object, model: &mut Model, floor_areas: &BTreeMap<u32, f64>, targets: &Targets, schedules: &ScheduleNames, wall_exchange: Option<(&WallInfiltrationExchange, &BTreeMap<String, EntityId>)>, diagnostics: &mut Vec<Notice>) {
    const TARGET: &str = "zone_or_zonelist_or_space_or_spacelist_name";
    let area = |zone: &EntityId| floor_areas.get(&zone.0).copied().unwrap_or(-0.0);
    let mut next = GAIN_BASE;
    let infiltration = "ZoneInfiltration:DesignFlowRate";
    for (name, fields) in objects(root, infiltration) {
        let method_text = text(fields, "design_flow_rate_calculation_method").unwrap_or("Flow/Zone");
        let wall_basis = method_text.eq_ignore_ascii_case("Flow/ExteriorWallArea");
        let mut zones = if wall_basis { Vec::new() } else { targets.resolve(fields, TARGET, infiltration, name, diagnostics) };
        let Some(schedule_id) = schedules.reference(fields, "schedule_name", infiltration, name, diagnostics) else { continue };
        let method = match method_text {
            "AirChanges/Hour" => InfiltrationMethod::ScheduledAch,
            "Flow/ExteriorArea" => InfiltrationMethod::PerExteriorArea,
            _ if wall_basis => InfiltrationMethod::PerExteriorWallArea,
            other => {
                diagnostics.push(notice("epjson.infiltration.method-unsupported", infiltration, name, format!("skipped, the calculation method \"{other}\" has no counterpart"), format!("übersprungen, für die Berechnungsmethode \"{other}\" gibt es keine Entsprechung")));
                continue;
            }
        };
        let rate_key = if method == InfiltrationMethod::ScheduledAch { "air_changes_per_hour" } else { "flow_rate_per_exterior_surface_area" };
        if fields.get(rate_key).is_some_and(|value| value.as_f64().is_none_or(|rate| !rate.is_finite() || rate < 0.0)) {
            diagnostics.push(notice("epjson.infiltration.invalid-rate", infiltration, name, format!("skipped, \"{rate_key}\" must be a finite nonnegative number"), format!("übersprungen, \"{rate_key}\" muss eine endliche nichtnegative Zahl sein")));
            continue;
        }
        if wall_basis {
            let admitted = wall_exchange.and_then(|(exchange, model_zones)| {
                exchange.supports_conditions(fields, CONSTANT_DESIGN_FLOW_COEFFICIENTS).then(|| exchange.resolve(text(fields, TARGET).unwrap_or_default(), model_zones)).flatten()
            });
            let Some(admitted) = admitted else {
                diagnostics.push(notice("epjson.infiltration.method-unsupported", infiltration, name, "skipped, the calculation method \"Flow/ExteriorWallArea\" requires exact outdoor wall geometry for a zone or complete zone list, a constant fraction schedule, outdoor density and constant airflow coefficients", "übersprungen, die Berechnungsmethode \"Flow/ExteriorWallArea\" erfordert exakte Außenwandgeometrie einer Zone oder vollständigen Zonenliste, einen konstanten Anteilszeitplan, Außenluftdichte und konstante Luftstromkoeffizienten"));
                continue;
            };
            zones = admitted;
        }
        let coefficients = [
            number_or(fields, "constant_term_coefficient", 1.0),
            number_or(fields, "temperature_term_coefficient", 0.0),
            number_or(fields, "velocity_term_coefficient", 0.0),
            number_or(fields, "velocity_squared_term_coefficient", 0.0),
        ];
        if coefficients != CONSTANT_DESIGN_FLOW_COEFFICIENTS {
            diagnostics.push(notice("epjson.infiltration.coefficients-dropped", infiltration, name, format!("the flow is simulated as constant; the coefficients {coefficients:?} are not applied"), format!("der Volumenstrom wird als konstant simuliert; die Koeffizienten {coefficients:?} werden nicht angewendet")));
        }
        for zone_id in &zones {
            model.infiltrations.push(Infiltration {
                id: codec_gain_id(name, "Infiltration", zones.len(), &mut next),
                zone_id: *zone_id,
                schedule_id,
                method,
                design_flow_ach: number_or(fields, "air_changes_per_hour", 0.0),
                flow_per_exterior_area_m3_s_m2: number_or(fields, "flow_rate_per_exterior_surface_area", 0.0),
                effective_leakage_area_m2: 0.0,
                discharge_coefficient: 1.0,
                stack_height_m: 0.0,
                constant_term_coefficient: coefficients[0],
                temperature_term_coefficient: coefficients[1],
                velocity_term_coefficient: coefficients[2],
                velocity_squared_term_coefficient: coefficients[3],
            });
        }
    }
    for (name, fields) in objects(root, "People") {
        let zones = targets.resolve(fields, TARGET, "People", name, diagnostics);
        let schedule_id = schedules.reference(fields, "number_of_people_schedule_name", "People", name, diagnostics);
        let activity_schedule_id = schedules.reference(fields, "activity_level_schedule_name", "People", name, diagnostics);
        let (Some(schedule_id), Some(activity_schedule_id)) = (schedule_id, activity_schedule_id) else { continue };
        for zone_id in &zones {
            let Some(people_per_area) = per_area(area(zone_id), 0.0, fields, "People", name, "number_of_people_calculation_method", "People", "people_per_floor_area", ("People", "number_of_people"), ("Area/Person", "floor_area_per_person"), diagnostics) else { continue };
            let sensible_fraction = number(fields, "sensible_heat_fraction").unwrap_or_else(|| {
                diagnostics.push(notice("epjson.people.sensible-fraction-assumed", "People", name, "states no sensible heat fraction; 0.6 is assumed", "nennt keinen sensiblen Wärmeanteil; 0,6 wird angenommen"));
                0.6
            });
            model.people.push(PeopleGain {
                id: codec_gain_id(name, "People", zones.len(), &mut next),
                zone_id: *zone_id,
                schedule_id,
                activity_schedule_id,
                people_per_area,
                sensible_fraction,
                latent_fraction: 1.0 - sensible_fraction,
                radiant_fraction: number_or(fields, "fraction_radiant", 0.3),
            });
        }
    }
    let mut people_density = BTreeMap::new();
    for people in &model.people { *people_density.entry(people.zone_id.0).or_insert(-0.0) += people.people_per_area; }
    let density = |zone: &EntityId| people_density.get(&zone.0).copied().unwrap_or(-0.0);
    for (name, fields) in objects(root, "Lights") {
        let zones = targets.resolve(fields, TARGET, "Lights", name, diagnostics);
        let Some(schedule_id) = schedules.reference(fields, "schedule_name", "Lights", name, diagnostics) else { continue };
        for zone_id in &zones {
            let Some(watts_per_area) = per_area(area(zone_id), density(zone_id), fields, "Lights", name, "design_level_calculation_method", "LightingLevel", "watts_per_floor_area", ("LightingLevel", "lighting_level"), ("Watts/Person", "watts_per_person"), diagnostics) else { continue };
            model.lighting.push(LightingGain {
                id: codec_gain_id(name, "Lights", zones.len(), &mut next),
                zone_id: *zone_id,
                schedule_id,
                watts_per_area,
                radiant_fraction: number_or(fields, "fraction_radiant", 0.0),
                visible_fraction: number_or(fields, "fraction_visible", 0.0),
                return_air_fraction: number_or(fields, "return_air_fraction", 0.0),
            });
        }
    }
    for (name, fields) in objects(root, "ElectricEquipment") {
        let zones = targets.resolve(fields, TARGET, "ElectricEquipment", name, diagnostics);
        let Some(schedule_id) = schedules.reference(fields, "schedule_name", "ElectricEquipment", name, diagnostics) else { continue };
        for zone_id in &zones {
            let Some(watts_per_area) = per_area(area(zone_id), density(zone_id), fields, "ElectricEquipment", name, "design_level_calculation_method", "EquipmentLevel", "watts_per_floor_area", ("EquipmentLevel", "design_level"), ("Watts/Person", "watts_per_person"), diagnostics) else { continue };
            model.equipment.push(EquipmentGain {
                id: codec_gain_id(name, "Equipment", zones.len(), &mut next),
                zone_id: *zone_id,
                schedule_id,
                watts_per_area,
                radiant_fraction: number_or(fields, "fraction_radiant", 0.0),
                latent_fraction: number_or(fields, "fraction_latent", 0.0),
            });
        }
    }
}

fn decode_hvac(root: &Object, model: &mut Model, targets: &Targets, schedules: &ScheduleNames, diagnostics: &mut Vec<Notice>) {
    let dual = objects(root, "ThermostatSetpoint:DualSetpoint");
    let setpoints = doors::first_named(&dual, |(name, _)| name);
    let mut next = HVAC_BASE;
    let control = "ZoneControl:Thermostat";
    let mut resolved_setpoints = std::collections::BTreeMap::new();
    for (name, fields) in objects(root, control) {
        let zones = targets.resolve(fields, "zone_or_zonelist_name", control, name, diagnostics);
        let Some((setpoint_name, setpoint)) = doors::named(&setpoints, text(fields, "control_1_name")).map(|index| dual[index]) else {
            diagnostics.push(notice("epjson.thermostat.unsupported-control", control, name, "skipped, only a dual setpoint control is supported", "übersprungen, nur eine Regelung mit zwei Sollwerten wird unterstützt"));
            continue;
        };
        let (heating_setpoint_schedule_id, cooling_setpoint_schedule_id) = *resolved_setpoints.entry(setpoint_name.to_lowercase()).or_insert_with(|| {
            let heating = schedules.reference(setpoint, "heating_setpoint_temperature_schedule_name", "ThermostatSetpoint:DualSetpoint", setpoint_name, diagnostics);
            let cooling = schedules.reference(setpoint, "cooling_setpoint_temperature_schedule_name", "ThermostatSetpoint:DualSetpoint", setpoint_name, diagnostics);
            (heating, cooling)
        });
        let (Some(heating_setpoint_schedule_id), Some(cooling_setpoint_schedule_id)) = (heating_setpoint_schedule_id, cooling_setpoint_schedule_id) else { continue };
        for zone_id in zones {
            model.thermostats.push(Thermostat {
                id: EntityId(next),
                zone_id,
                heating_setpoint_schedule_id,
                cooling_setpoint_schedule_id,
                heating_throttle_range_k: 0.0,
                cooling_throttle_range_k: 0.0,
            });
            next += 1;
        }
    }

    let systems = objects(root, "ZoneHVAC:IdealLoadsAirSystem");
    let lists = objects(root, "ZoneHVAC:EquipmentList");
    let connections = "ZoneHVAC:EquipmentConnections";
    let system_names = doors::first_named(&systems, |(name, _)| name);
    let list_names = doors::first_named(&lists, |(name, _)| name);
    let zones_by_id: BTreeMap<_, _> = model.zones.iter().enumerate().map(|(index, zone)| (zone.id.0, index)).collect();
    let mut connected = BTreeSet::new();
    for (name, fields) in objects(root, connections) {
        let Some(zone_id) = text(fields, "zone_name").and_then(|zone| targets.zone(zone)) else {
            diagnostics.push(notice("epjson.equipment-connections.unknown-zone", connections, name, "skipped, its zone is not defined", "übersprungen, seine Zone ist nicht definiert"));
            continue;
        };
        let equipment = doors::named(&list_names, text(fields, "zone_conditioning_equipment_list_name"))
            .and_then(|index| lists[index].1.get("equipment").and_then(Value::as_array));
        for (index, item) in equipment.into_iter().flatten().filter_map(Value::as_object).enumerate() {
            let kind = text(item, "zone_equipment_object_type").unwrap_or("?");
            let item_name = text(item, "zone_equipment_name").unwrap_or("?");
            if index > 0 || !kind.eq_ignore_ascii_case("ZoneHVAC:IdealLoadsAirSystem") {
                diagnostics.push(notice("epjson.zone-equipment.unsupported-type", kind, item_name, "skipped, a zone is conditioned by one ideal loads system only", "übersprungen, eine Zone wird nur von einem idealen Lastsystem konditioniert"));
                continue;
            }
            let Some((system_name, system)) = doors::named(&system_names, Some(item_name)).map(|index| systems[index]) else {
                diagnostics.push(notice("epjson.zone-equipment.missing", kind, item_name, "skipped, the equipment is not defined", "übersprungen, das Gerät ist nicht definiert"));
                continue;
            };
            connected.insert(system_name);
            let mut capacity = |limit: &str, value: &str| match text(system, limit).unwrap_or("NoLimit") {
                "NoLimit" => None,
                "LimitCapacity" if number(system, value).is_some() => number(system, value),
                other => {
                    diagnostics.push(notice("epjson.ideal-loads.limit-dropped", kind, system_name, format!("{limit} \"{other}\" without a number is read as no limit"), format!("{limit} \"{other}\" ohne Zahlenwert wird als unbegrenzt gelesen")));
                    None
                }
            };
            let max_heating_capacity_w = capacity("heating_limit", "maximum_sensible_heating_capacity");
            let max_cooling_capacity_w = capacity("cooling_limit", "maximum_total_cooling_capacity");
            model.ideal_loads.push(IdealLoadsSystem {
                id: EntityId(next),
                zone_id,
                max_heating_supply_air_temp_c: number_or(system, "maximum_heating_supply_air_temperature", 50.0),
                min_cooling_supply_air_temp_c: number_or(system, "minimum_cooling_supply_air_temperature", 13.0),
                max_heating_capacity_w,
                max_cooling_capacity_w,
                outdoor_air_per_person_m3_s: 0.0,
                outdoor_air_per_area_m3_s_m2: 0.0,
            });
            next += 1;
            if let Some(index) = zones_by_id.get(&zone_id.0) {
                model.zones[*index].conditioned = true;
            }
        }
    }
    for (name, _) in systems.iter().filter(|(name, _)| !connected.contains(name)) {
        diagnostics.push(notice("epjson.ideal-loads.unconnected", "ZoneHVAC:IdealLoadsAirSystem", name, "skipped, no zone equipment list uses it", "übersprungen, keine Geräteliste einer Zone verwendet es"));
    }
}

fn decode_outputs(root: &Object, model: &mut Model, diagnostics: &mut Vec<Notice>) {
    for (name, fields) in objects(root, "Output:Meter") {
        let meter = text(fields, "key_name").unwrap_or_default();
        if !CONTRACT_OUTPUT_METERS.iter().any(|candidate| candidate.eq_ignore_ascii_case(meter)) {
            diagnostics.push(notice("epjson.output.meter-dropped", "Output:Meter", name, format!("the meter \"{meter}\" is not requested by the model"), format!("der Zähler \"{meter}\" wird vom Modell nicht angefordert")));
        }
    }
    for (object, fields) in objects(root, "Output:Variable") {
        if fields.get("schedule_name").is_some_and(|value| !matches!(value, Value::Null) && value.as_str().is_none_or(|text| !text.trim().is_empty())) {
            diagnostics.push(notice("epjson.output.schedule-unsupported", "Output:Variable", object, "skipped: scheduled output reporting is not supported", "übersprungen: zeitplangesteuerte Ausgabe wird nicht unterstützt"));
            continue;
        }
        let Some(name) = text(fields, "variable_name") else { continue };
        let raw_frequency = fields.get("reporting_frequency").map_or(Some(""), Value::as_str);
        let Some(frequency) = raw_frequency.and_then(parse_output_cadence) else {
            diagnostics.push(notice("epjson.output.frequency-unsupported", "Output:Variable", object,
                format!("skipped {name}: the reporting frequency is unsupported"), format!("{name} übersprungen: Die Ausgabehäufigkeit wird nicht unterstützt")));
            continue;
        };
        let key = text(fields, "key_value").unwrap_or("*");
        if is_contract_output(name, key, frequency) {
            continue;
        }
        model.output_variables.push(OutputVariableSpec { name: name.to_string(), key: if key == "*" { String::new() } else { key.to_string() }, reporting_frequency: frequency });
    }
}
//#endregion 🔖️Decoder

//#region 🔖️Leaf
// 🚫️async: E1 pure codec registration hook, no io — see R9.
pub fn register() {}

/// 📥️ The io-leaf entry point: an epJSON document tree as this artifact's snapshot with every object it skipped or approximated.
pub fn deserialize(document: &Value) -> Result<Noticed<EnergyModelSnapshot>, semio_framework_diagnostic::TextError> {
    let import = decode_model(document).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error, semio_framework_diagnostic::TextSpan::at(1, 1)))?;
    let value = EnergyModelSnapshot::from_model(&import.model).map_err(|error| semio_framework_diagnostic::TextError::new(error.kind, error.to_string(), semio_framework_diagnostic::TextSpan::at(1, 1)))?;
    Ok(Noticed { value, notices: import.diagnostics })
}

/// 📥️ The io-leaf byte entry point: [`deserialize`] of epJSON text.
pub fn deserialize_bytes(bytes: &[u8]) -> Result<Noticed<EnergyModelSnapshot>, semio_framework_diagnostic::TextError> {
    let document = semio_framework_pack_json::parse_bytes(bytes, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_framework_diagnostic::TextError::from_value_error(error.into_value_error(), semio_framework_diagnostic::TextSpan::at(1, 1)))?;
    deserialize(&document)
}

/// 📥️ Byte entry point that yields the engine model itself.
pub fn import_bytes(bytes: &[u8]) -> Result<EpJsonImport, String> {
    decode_model(&semio_framework_pack_json::parse_bytes(bytes, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?)
}

/// 🔎️ Whether a JSON document is an epJSON file rather than another JSON format: an object with a `Building` object group.
pub fn is_epjson(document: &Value) -> bool {
    document.as_object().and_then(|root| root.get("Building")).and_then(Value::as_object).is_some()
}
//#endregion 🔖️Leaf

//#region 🌉️Bridge
/// 🌉️ Text in, text out — the import half of the export leaf's own bridge, for the out-of-crate
/// test adapter that cannot name [`Model`]. Returns `(model json, notices json)` so a scenario
/// can assert both what came back and what could not be represented.
pub fn model_json_from_epjson(epjson: &str) -> Result<(String, String), String> {
    let import = decode_model(&semio_framework_pack_json::parse(epjson, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?)?;
    let diagnostics = Value::Array(import.diagnostics.iter().map(crate::export::report::to_json).collect());
    Ok((semio_framework_pack_json::to_json_string(&import.model), semio_framework_pack_json::to_string(&diagnostics)))
}
//#endregion 🌉️Bridge

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/📐️aperture/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[cfg(test)]
#[path = "🧪️tests/schedule-identity/🦀️.rs"]
mod schedule_identity_tests;
