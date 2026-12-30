//! 🧱️ DIN 4108-2 of the compliance checks: the minimum thermal insulation, the mould criterion and the surface temperature checks. See [`super`].

//#region 🔖️ComplianceHelpers
// #region 🔖️Part2
use crate::*;
use semio_s_plugin_norm_compliance::{ndp_common, record_ndp_reads};

pub(crate) use semio_s_artifact_norm_din4108_room_scope as scope;

/// 🧱 Area-weighted surface mass m′ = Σ(ρ·d) [kg/m²] for Table 3 light/heavy columns.
pub fn surface_mass_kg_m2(layers: &[LayerDocument]) -> f64 {
    layers.iter().map(layer_surface_mass_kg_m2).sum()
}

/// ⚖️ Layer surface mass for the heavy or light column of DIN 4108-2 Table 3; when segments describe the layer, the lower of the area-weighted segment mass and the entered layer mass counts, so no density entry can hide a light construction.
pub fn layer_surface_mass_kg_m2(layer: &LayerDocument) -> f64 {
    if layer.segments.is_empty() {
        layer.density * layer.thickness_m
    } else {
        let seg: f64 = layer.segments.iter().map(|seg| seg.fraction * seg.density * layer.thickness_m).sum();
        if layer.density > 0.0 { seg.min(layer.density * layer.thickness_m) } else { seg }
    }
}

/// 🧱 Representative cells of DIN 4108-2 Table 3 (residential, room temperature of at least 19 °C) for the catalogue: element kind, adjacent space and mass column.
pub const TABLE3_R_MIN_ROWS: &[(&str, &str, &str)] = &[
    ("wall", "exterior", "heavy"),
    ("wall", "exterior", "light"),
    ("wall", "unheated", "heavy"),
    ("roof", "exterior", "heavy"),
    ("roof", "exterior", "light"),
    ("floor", "ground", "heavy"),
    ("floor", "ground", "light"),
    ("floor", "cellar", "heavy"),
    ("floor", "garage", "heavy"),
    ("frameOpaque", "exterior", "heavy"),
    ("rollerShutterBox", "exterior", "heavy"),
];

/// ⚖️ Largest areal mass [kg/m²] of the light column of Table 3.
pub fn table3_light_mass() -> f64 {
    ndp_common("ndp.din4108-2.table3.light-mass")
}

/// 🧱 R_min [m²K/W] of one cell listed in [`TABLE3_R_MIN_ROWS`].
pub fn table3_cell(kind: &str, adjacent: &str, column: &str) -> f64 {
    table3_r_min(kind, adjacent, "residential", 20.0, if column == "light" { 0.0 } else { f64::INFINITY })
}

/// 🧱 Minimum R [m²K/W] of DIN 4108-2:2013-02: Table 3 for an areal mass of at least 100 kg/m², one stricter value for lighter components (§5.1.2.2); rooms of low temperature lower it for heavy walls only (Table 3, note c), opaque infills (§5.1.4) and roller shutter boxes (§5.1.3) have their own value for every mass. A floor takes the lower value only over the ground, a cellar or a heated room; over a garage, over outside air and over a space that is not described further it takes the higher one.
/// See https://www.niedersachsen.de/download/93781/Nds._MBl._Nr._4_a_2015_vom_29.01.2015_Anlagenband.pdf (gazette pages 25 and 26)
pub fn table3_r_min(kind: &str, adjacent: &str, usage: &str, t_int_c: f64, surface_mass_kg_m2: f64) -> f64 {
    let light = || surface_mass_kg_m2 <= table3_light_mass();
    let low_temperature = || usage == "nonResidential" && t_int_c >= ndp_common("ndp.din4108-2.table3.low-temperature-from") && t_int_c < ndp_common("ndp.din4108-2.table3.low-temperature-below");
    ndp_common(match (kind, adjacent) {
        ("window" | "door", _) => return 0.0,
        ("rollerShutterBox", _) => "ndp.din4108-2.table3.roller-shutter-box.heavy",
        ("frameOpaque", _) => "ndp.din4108-2.table3.frame-opaque.heavy",
        ("wall", _) if light() => "ndp.din4108-2.table3.wall-exterior.light",
        ("wall", _) if low_temperature() => "ndp.din4108-2.table3.wall-exterior.low-temperature",
        ("wall", _) => "ndp.din4108-2.table3.wall-exterior.heavy",
        ("roof", _) if light() => "ndp.din4108-2.table3.roof.light",
        ("roof", _) => "ndp.din4108-2.table3.roof.heavy",
        ("floor", "ground" | "cellar" | "otherHeated") if light() => "ndp.din4108-2.table3.floor-other.light",
        ("floor", "ground" | "cellar" | "otherHeated") => "ndp.din4108-2.table3.floor-other.heavy",
        ("floor", _) if light() => "ndp.din4108-2.table3.floor-exterior.light",
        ("floor", _) => "ndp.din4108-2.table3.floor-exterior.heavy",
        _ if light() => "ndp.din4108-2.table3.other.light",
        _ => "ndp.din4108-2.table3.other.heavy",
    })
}

/// 🪵 Registry row of the smallest resistance in the infill of a frame (DIN 4108-2:2013-02 §5.1.3).
pub const INFILL_R_MIN: &str = "ndp.din4108-2.table3.infill";

/// ☀️ Summer climate region A, B or C of DIN 4108-2.
/// See https://www.baunetzwissen.de/sonnenschutz/fachwissen/bauphysik/klimaregionen-10157503
pub fn summer_region(climate: ClimateZoneDe) -> char {
    match climate {
        ClimateZoneDe::Zone1 => 'A',
        ClimateZoneDe::Zone2 => 'B',
        ClimateZoneDe::Zone3 => 'C',
    }
}

/// 🆔️ The ids of `elements` in quotation marks, as one list for a sentence.
fn quoted_ids<'a>(elements: impl Iterator<Item = &'a EnvelopeElement>) -> String {
    elements.map(|element| format!("'{}'", element.id)).collect::<Vec<_>>().join(", ")
}

/// 🏷️ The label of a summer climate region in both languages.
fn climate_name(climate: ClimateZoneDe) -> LocalizedCopy {
    choices::label(
        choices::CLIMATE,
        match climate {
            ClimateZoneDe::Zone1 => "Zone1",
            ClimateZoneDe::Zone2 => "Zone2",
            ClimateZoneDe::Zone3 => "Zone3",
        },
    )
}

/// ☀️ DIN 4108-2 Table 8 combined S_x for climate + construction + night ventilation; `None` where no value is recorded.
pub fn s_x_climate_construction_night(region: char, heaviness: &str, night_ventilation: &str) -> Option<f64> {
    let region = match region {
        'A' => "a",
        'B' => "b",
        'C' => "c",
        _ => return None,
    };
    let construction = ["heavy", "medium", "light"].into_iter().find(|known| *known == heaviness)?;
    let night = match night_ventilation {
        "none" => "no-night",
        "moderate" => "night",
        "high" => "high-night",
        _ => return None,
    };
    Some(ndp_common(&format!("ndp.din4108-2.summer.s-x.{region}.{construction}.{night}")))
}

/// ☀️ DIN 4108-2 §8 solar-control glazing partial S_x,Sonnenschutzglas.
pub fn s_x_solar_glazing(solar_control: bool) -> f64 {
    if solar_control { ndp_common("ndp.din4108-2.summer.s-x.solar-glazing") } else { 0.0 }
}

/// ☀️ S2 = a − b·f_WG of residential rooms, with the window area f_WG per net floor area: large windows lower the permissible value.
/// See https://www.niedersachsen.de/download/93781/Nds._MBl._Nr._4_a_2015_vom_29.01.2015_Anlagenband.pdf (gazette pages 36 and 37)
pub const S2_CONSTANT: &str = "ndp.din4108-2.summer.s-x.window-area.constant";
/// ☀️ The factor b of [`S2_CONSTANT`].
pub const S2_FACTOR: &str = "ndp.din4108-2.summer.s-x.window-area.factor";
/// ☀️ S4 for windows inclined by at most [`S4_INCLINATION_MAX_DEG`], for the full window area.
pub const S4_INCLINED: &str = "ndp.din4108-2.summer.s-x.inclined";
/// 🧭️ S5 for steeper windows to the north, for the full window area.
pub const S5_NORTH: &str = "ndp.din4108-2.summer.s-x.north";
/// 📐️ Largest inclination [°] to the horizontal of an inclined window in Table 8.
pub const S4_INCLINATION_MAX_DEG: f64 = 60.0;

/// 🪟️ The window shares of a room that Table 8 of DIN 4108-2 corrects the permissible value for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowShares {
    /// 🪟️ Window area per net floor area, f_WG.
    pub floor: f64,
    /// 📐️ Share of the window area that is inclined, f_neig.
    pub inclined: f64,
    /// 🧭️ Share of the window area that faces north, f_nord.
    pub north: f64,
}

impl WindowShares {
    /// 🧮️ The shares of the windows of `zone` and of its `openings`; an opening counts as inclined but never as facing north, because an azimuth of 0 may be a missing entry.
    pub fn of(zone: &ThermalZone, openings: &[&EnvelopeElement]) -> Self {
        let inclined = |inclination_deg: f64| inclination_deg <= S4_INCLINATION_MAX_DEG;
        let area = |counts: &dyn Fn(&semio_s_artifact_norm_din4108_model::ZoneWindow) -> bool| zone.windows.iter().filter(|window| counts(window)).map(|window| window.area_m2).sum::<f64>();
        let opening = |counts: &dyn Fn(&EnvelopeElement) -> bool| openings.iter().filter(|element| counts(element)).map(|element| element.area_m2).sum::<f64>();
        let total = area(&|_| true) + opening(&|_| true);
        let share = |part: f64| if total > 0.0 { part / total } else { 0.0 };
        Self {
            floor: total / zone.floor_area_m2,
            inclined: share(area(&|window| inclined(window.inclination_deg)) + opening(&|element| inclined(element.inclination_deg))),
            north: share(area(&|window| matches!(window.orientation.as_str(), "N" | "NE" | "NW") && !inclined(window.inclination_deg))),
        }
    }
}

/// ☀️ The part of S_zul that does not depend on the window area: S1 of climate, construction and night ventilation, the constant of S2, S3 of solar-control glazing, S4 and S5; `None` without a recorded S1.
pub fn s_zul_without_window_area(region: char, heaviness: &str, night_ventilation: &str, solar_control: bool, shares: &WindowShares) -> Option<f64> {
    let part = |row: &str, share: f64| if share > 0.0 { ndp_common(row) * share } else { 0.0 };
    Some(s_x_climate_construction_night(region, heaviness, night_ventilation)? + ndp_common(S2_CONSTANT) + s_x_solar_glazing(solar_control) + part(S4_INCLINED, shares.inclined) + part(S5_NORTH, shares.north))
}

/// ☀️ S_zul = Σ S_x of a residential room (DIN 4108-2:2013-02 equation 4 and Table 8); below 0 for very large windows, which no solar entry meets.
pub fn s_zul_residential(region: char, heaviness: &str, night_ventilation: &str, solar_control: bool, shares: &WindowShares) -> Option<f64> {
    Some(s_zul_without_window_area(region, heaviness, night_ventilation, solar_control, shares)? - ndp_common(S2_FACTOR) * shares.floor)
}

/// ☀️ Detect solar-control glazing for S_x,Sonnenschutzglas.
pub fn zone_has_solar_control_glazing(zone: &ThermalZone) -> bool {
    let g_max = ndp_common("ndp.din4108-2.summer.s-x.solar-glazing-g-max");
    !zone.windows.is_empty() && zone.windows.iter().all(|w| w.g_value <= g_max)
}

/// ☀️ S_vorh = Σ(A_w · g · F_c) / A_G of the windows of a zone (DIN 4108-2:2013-02 equations 2 and 3); orientation and inclination correct the permissible value, not this one.
pub fn s_vorhanden(zone: &ThermalZone) -> f64 {
    s_vorhanden_with_elements(zone, &[])
}

/// ✋️ Own assumption for the solar energy transmittance g of an opening that is recorded only as an envelope element.
pub const OPENING_G: &str = "ndp.din4108-2.summer.opening-g";
/// ✋️ Own assumption for the shading factor F_c of an opening that is recorded only as an envelope element.
pub const OPENING_FC: &str = "ndp.din4108-2.summer.opening-fc";
/// 🦠️ Registry entries behind the mould criterion.
pub const MOULD_ENTRIES: &[&str] = &["ndp.din4108-2.mould.f_rsi_min", "ndp.din4108-2.mould.r_si", "ndp.din4108-2.mould.surface-humidity", "ndp.din4108-2.mould.theta_e", "ndp.din4108-2.mould.theta_i"];

/// ☀️ [`s_vorhanden`] with the openings of the zone that are recorded only as envelope elements, at the assumed [`OPENING_G`] and [`OPENING_FC`].
pub fn s_vorhanden_with_elements(zone: &ThermalZone, elements: &[EnvelopeElement]) -> f64 {
    if zone.floor_area_m2 <= 0.0 {
        return f64::INFINITY;
    }
    let mut sum: f64 = zone.windows.iter().map(|window| window.area_m2 * window.g_value * window.shading_fc).sum();
    for element in elements.iter().filter(|element| element.zone_id == zone.id && admits_sun(element)) {
        sum += element.area_m2 * ndp_common(OPENING_G) * ndp_common(OPENING_FC);
    }
    sum / zone.floor_area_m2
}

/// 🌡 Zone transmission heat-loss coefficient H_T = Σ(A·U) [W/K] for opaque elements linked to the zone.
pub fn zone_transmission_ht_wk(zone_id: &str, elements: &[EnvelopeElement]) -> f64 {
    elements
        .iter()
        .filter(|e| e.zone_id == zone_id && e.kind != "window" && e.kind != "door" && !e.layers.is_empty())
        .map(|e| {
            let (r_si, r_se) = surface_resistances_inclined(&e.kind, &e.adjacent, e.inclination_deg);
            let u = u_value(total_resistance(&e.layers, r_si, r_se)) + e.delta_u_g + e.delta_u_f + e.delta_u_r;
            e.area_m2 * u
        })
        .sum()
}

/// 🌡 Zone Table 3 capacity H_T,max = Σ(A/(R_si + R_min + R_se)) [W/K] for the same opaque set.
pub fn zone_transmission_ht_max_wk(zone_id: &str, elements: &[EnvelopeElement], usage: &str, t_int_c: f64) -> f64 {
    elements
        .iter()
        .filter(|e| e.zone_id == zone_id && e.kind != "window" && e.kind != "door" && !e.layers.is_empty())
        .map(|e| {
            let mass = surface_mass_kg_m2(&e.layers);
            let r_min = table3_r_min(&e.kind, &e.adjacent, usage, t_int_c, mass);
            if r_min > 0.0 {
                let (r_si, r_se) = surface_resistances_inclined(&e.kind, &e.adjacent, e.inclination_deg);
                e.area_m2 * u_value(r_si + r_se + r_min)
            } else {
                0.0
            }
        })
        .sum()
}

/// ✅️ Zone transmission heat loss against the loss of the same areas at the Table 3 resistances: a derived comparison without a known clause, so its result is never a verdict; only an impossible entry fails.
pub fn check_zone_transmission_loss(zone: &ThermalZone, elements: &[EnvelopeElement], usage: &str, t_int_c: f64) -> CheckResult {
    let subject = SubjectRef::new(
        &zone.id,
        entity_path("zones", &zone.id),
        loc(&format!("Zone {}", zone.id), &format!("Zone {}", zone.id)),
    );
    if let Some(gap) = elements.iter().filter(|e| e.zone_id == zone.id && !is_window_or_door(e)).find_map(|e| resistance_gap(e).or_else(|| area_gap(e)).or_else(|| delta_u_gap(e))) {
        return gap.check(format!("din4108-2.zone-ht.{}", zone.id), "DIN 4108-2", no_clause(), loc("Zone transmission heat loss H_T in W/K", "Transmissionswärmeverlust der Zone H_T in W/K"));
    }
    let doors = quoted_ids(elements.iter().filter(|e| e.zone_id == zone.id && is_opaque_door(e)));
    let ht = zone_transmission_ht_wk(&zone.id, elements);
    let (ht_max, rows) = record_ndp_reads(|| zone_transmission_ht_max_wk(&zone.id, elements, usage, t_int_c));
    let mut builder = CheckResult::assess(
        format!("din4108-2.zone-ht.{}", zone.id),
        "DIN 4108-2",
        no_clause(),
        subject.clone(),
        loc("Zone transmission heat loss H_T in W/K", "Transmissionswärmeverlust der Zone H_T in W/K"),
    )
    .annex(AnnexChoice::De)
    .ndps(&rows);
    if !doors.is_empty() && ht <= ht_max {
        builder = builder
            .informative(Quantity::new(QuantityKind::Dimensionless, ht))
            .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
            .explanation(loc(
                &format!("H_T = {ht:.3} W/K vs Table 3 capacity {ht_max:.3} W/K for zone '{}', without the opaque doors {doors}. Their limit is missing here, because no source for it is recorded.", zone.id),
                &format!("H_T = {} W/K gegenüber Tab.3-Kapazität {} W/K für Zone '{}', ohne die opaken Türen {doors}. Ihr Grenzwert fehlt hier, weil keine Quelle dafür hinterlegt ist.", semio_s_plugin_norm_compliance::german_number(format_args!("{ht:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{ht_max:.3}")), zone.id),
            ));
    } else if ht_max <= 0.0 && ht <= 0.0 {
        builder = builder.not_applicable(loc(
            "No opaque elements assigned to this zone.",
            "Dieser Zone sind keine opaken Bauteile zugeordnet.",
        ));
    } else {
        let limit = ht_max.max(1e-9);
        let (note, note_de) = derived_comparison_note(ht > ht_max);
        builder = builder
            .utilization(Quantity::new(QuantityKind::Dimensionless, ht), Quantity::new(QuantityKind::Dimensionless, limit))
            .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
            .explanation(loc(
                &format!("H_T = Σ(A·U) = {ht:.3} W/K vs Table 3 capacity {ht_max:.3} W/K for zone '{}'.{note}", zone.id),
                &format!("H_T = Σ(A·U) = {} W/K gegenüber Tab.3-Kapazität {} W/K für Zone '{}'.{note_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{ht:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{ht_max:.3}")), zone.id),
            ));
        if ht > ht_max {
            let scale = (ht_max / ht).clamp(0.0, 1.0);
            for el in elements.iter().filter(|e| e.zone_id == zone.id && e.kind != "window" && e.kind != "door" && !e.layers.is_empty()) {
                let (r_si, r_se) = surface_resistances_inclined(&el.kind, &el.adjacent, el.inclination_deg);
                let mass = surface_mass_kg_m2(&el.layers);
                let r_min = table3_r_min(&el.kind, &el.adjacent, usage, t_int_c, mass);
                let delta = el.delta_u_g + el.delta_u_f + el.delta_u_r;
                let mut added_thickness = false;
                if r_min > 0.0 {
                    let r_need = u_value((u_value(r_si + r_se + r_min) - delta).max(1e-6)).max(r_si + r_se + r_min);
                    if let Some((idx, d_req)) = required_insulation_thickness(&el.layers, r_si, r_se, r_need) {
                        let layer = &el.layers[idx];
                        if d_req > layer.thickness_m + 1e-12 {
                            builder = builder.remedy(Remedy::at_least(
                                SubjectRef::new(
                                    &el.id,
                                    layer_field_path(&el.id, &layer.id, "thicknessM"),
                                    loc(&format!("Insulation {}", layer.id), &format!("Dämmung {}", layer.id)),
                                ),
                                Quantity::length_m(layer.thickness_m),
                                Quantity::length_m(d_req),
                                loc(
                                    &format!("Increase insulation on '{}' so zone '{}' H_T ≤ {ht_max:.3} W/K.", el.id, zone.id),
                                    &format!("Dämmung an '{}' erhöhen, damit H_T der Zone '{}' ≤ {} W/K.", el.id, zone.id, semio_s_plugin_norm_compliance::german_number(format_args!("{ht_max:.3}"))),
                                ),
                            ));
                            added_thickness = true;
                        }
                    }
                }
                if !added_thickness && el.area_m2 > 0.0 && scale + 1e-12 < 1.0 {
                    let area_req = el.area_m2 * scale;
                    builder = builder.remedy(Remedy::at_most(
                        SubjectRef::new(
                            &el.id,
                            entity_field_path("elements", &el.id, "areaM2"),
                            loc(&format!("Element {}", el.id), &format!("Bauteil {}", el.id)),
                        ),
                        Quantity::area_m2(el.area_m2),
                        Quantity::area_m2(area_req),
                        loc(
                            &format!("Reduce opaque area of '{}' from {:.1} m² to ≤ {:.1} m² so zone H_T ≤ {ht_max:.3} W/K.", el.id, el.area_m2, area_req),
                            &format!("Opake Fläche von '{}' von {} m² auf ≤ {} m² senken, damit H_T ≤ {} W/K.", el.id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", el.area_m2)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", area_req)), semio_s_plugin_norm_compliance::german_number(format_args!("{ht_max:.3}"))),
                        ),
                    ));
                }
            }
        }
    }
    builder.build()
}

/// ⚖️ DIN 4108-2 Table 3 areal mass m′ that selects the light or heavy column ; information only.
pub fn check_surface_mass(element: &EnvelopeElement) -> CheckResult {
    let subject = SubjectRef::new(
        &element.id,
        entity_path("elements", &element.id),
        loc(&format!("Element {}", element.id), &format!("Bauteil {}", element.id)),
    );
    if element.kind == "window" || element.kind == "door" || element.layers.is_empty() {
        return CheckResult::assess(
            format!("din4108-2.mass.{}", element.id),
            "DIN 4108-2",
            ClauseId::new("DIN 4108-2", "Table 3", "m′"),
            subject,
            loc("Areal mass m′ for Table 3", "Flächenbezogene Masse m′ für Tabelle 3"),
        )
        .not_applicable(no_comparison_reason(element, loc("No opaque stack for areal mass.", "Kein opaker Aufbau für flächenbezogene Masse.")))
        .annex(AnnexChoice::De)
        .build();
    }
    if let Some(gap) = mass_gap(element) {
        return gap.check(format!("din4108-2.mass.{}", element.id), "DIN 4108-2", ClauseId::new("DIN 4108-2", "Table 3", "m′"), loc("Areal mass m′ for Table 3", "Flächenbezogene Masse m′ für Tabelle 3"));
    }
    let mass = surface_mass_kg_m2(&element.layers);
    let (light_mass, rows) = record_ndp_reads(table3_light_mass);
    CheckResult::assess(
        format!("din4108-2.mass.{}", element.id),
        "DIN 4108-2",
        ClauseId::new("DIN 4108-2", "Table 3", "m′"),
        subject,
        loc("Areal mass m′ for Table 3", "Flächenbezogene Masse m′ für Tabelle 3"),
    )
    .informative(Quantity::new(QuantityKind::MassPerArea, mass))
    .annex(AnnexChoice::De)
    .ndps(&rows)
    .explanation(loc(
        &format!("m′ = Σ(ρ·d) = {mass:.1} kg/m² (Table 3 light column when m′ ≤ {light_mass}). This selects the column and is no requirement."),
        &format!("m′ = Σ(ρ·d) = {} kg/m² (Tabelle 3 leichte Bauweise bei m′ ≤ {light_mass}). Das wählt die Spalte und ist keine Anforderung.", semio_s_plugin_norm_compliance::german_number(format_args!("{mass:.1}")), light_mass = semio_s_plugin_norm_compliance::german_number(light_mass)),
    ))
    .build()
}

/// ✅️ Minimum R per DIN 4108-2 Table 3 for one opaque element, compared with the resistance of the layers without the surface resistances.
pub fn check_minimum_r(element: &EnvelopeElement, usage: &str, t_int_c: f64) -> CheckResult {
    let subject = SubjectRef::new(
        &element.id,
        entity_path("elements", &element.id),
        loc(&format!("Element {}", element.id), &format!("Bauteil {}", element.id)),
    );
    if is_opaque_door(element) {
        if let Some(gap) = resistance_gap(element) {
            return gap.check(format!("din4108-2.table3.{}", element.id), "DIN 4108-2", ClauseId::new("DIN 4108-2", "Table 3", "R_min"), loc("Minimum thermal resistance (Table 3)", "Mindestwärmedurchlasswiderstand (Tabelle 3)"));
        }
        let (r_si, r_se) = surface_resistances_inclined(&element.kind, &element.adjacent, element.inclination_deg);
        let r = component_resistance(&element.layers, r_si, r_se);
        return CheckResult::assess(
            format!("din4108-2.table3.{}", element.id),
            "DIN 4108-2",
            ClauseId::new("DIN 4108-2", "Table 3", "R_min"),
            subject,
            loc("Minimum thermal resistance (Table 3)", "Mindestwärmedurchlasswiderstand (Tabelle 3)"),
        )
        .informative(Quantity::thermal_resistance_m2k_w(r))
        .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
        .explanation(loc(
            &format!("R = {r:.3} m²K/W without the surface resistances. The minimum thermal resistance for opaque doors is missing here, because no source for it is recorded. This door is not verified."),
            &format!("R = {} m²K/W ohne die Wärmeübergangswiderstände. Der Mindestwärmedurchlasswiderstand für opake Türen fehlt hier, weil keine Quelle dafür hinterlegt ist. Diese Tür ist nicht nachgewiesen.", semio_s_plugin_norm_compliance::german_number(format_args!("{r:.3}"))),
        ))
        .annex(AnnexChoice::De)
        .build();
    }
    if is_window_or_door(element) {
        return CheckResult::assess(
            format!("din4108-2.table3.{}", element.id),
            "DIN 4108-2",
            ClauseId::new("DIN 4108-2", "Table 3", "R_min"),
            subject,
            loc("Minimum thermal resistance (Table 3)", "Mindestwärmedurchlasswiderstand (Tabelle 3)"),
        )
        .not_applicable(loc("Windows and doors are outside the R_min values of Table 3 for opaque elements.", "Fenster und Türen liegen außerhalb der Mindestwerte für opake Bauteile in Tabelle 3."))
        .annex(AnnexChoice::De)
        .build();
    }
    if let Some(gap) = resistance_gap(element).or_else(|| mass_gap(element)) {
        return gap.check(format!("din4108-2.table3.{}", element.id), "DIN 4108-2", ClauseId::new("DIN 4108-2", "Table 3", "R_min"), loc("Minimum thermal resistance (Table 3)", "Mindestwärmedurchlasswiderstand (Tabelle 3)"));
    }
    let (r_si, r_se) = surface_resistances_inclined(&element.kind, &element.adjacent, element.inclination_deg);
    let r = component_resistance(&element.layers, r_si, r_se);
    let mass = surface_mass_kg_m2(&element.layers);
    let (r_min, rows) = record_ndp_reads(|| table3_r_min(&element.kind, &element.adjacent, usage, t_int_c, mass));
    let (used, kind, adjacent) = (choices::label(choices::USAGE, usage), choices::label(choices::KIND, &element.kind), choices::label(choices::ADJACENT, &element.adjacent));
    let segmented = !matches!(element.kind.as_str(), "rollerShutterBox" | "frameOpaque") && element.layers.iter().any(|layer| !layer.segments.is_empty());
    let infill = section_through(&element.layers, |segment| segment.fraction);
    let (infill_r, (infill_min, infill_rows)) = (component_resistance(&infill, r_si, r_se), record_ndp_reads(|| ndp_common(INFILL_R_MIN)));
    let infill_governs = segmented && infill_min * r > r_min * infill_r;
    let (governing_r, governing_min) = if infill_governs { (infill_r, infill_min) } else { (r, r_min) };
    let warning = combined_method_warning(&element.layers, r_si, r_se);
    let (mut note, mut note_de) = if segmented {
        (
            format!(" Of the infill alone R_G = {infill_r:.3}, which needs at least {infill_min:.2}; the average above must be met as well."),
            format!(" Im Gefach allein R_G = {}, gefordert mindestens {}; auch der Mittelwert oben ist einzuhalten.", semio_s_plugin_norm_compliance::german_number(format_args!("{infill_r:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{infill_min:.2}"))),
        )
    } else {
        Default::default()
    };
    if element.kind == "floor" && element.adjacent == "unheated" {
        note.push_str(" What lies below is not described, so the higher value for a garage applies. Select the unheated cellar when it is one.");
        note_de.push_str(" Was darunter liegt, ist nicht beschrieben, daher gilt der höhere Wert für eine Garage. Den unbeheizten Keller wählen, wenn es einer ist.");
    }
    if element.kind == "roof" || element.adjacent == "ground" {
        note.push_str(" Layers outside the waterproofing count only as an inverted roof or perimeter insulation; leave all others out.");
        note_de.push_str(" Schichten außerhalb der Abdichtung zählen nur als Umkehrdach oder Perimeterdämmung; alle anderen weglassen.");
    }
    if let Some(warning) = &warning {
        note.push_str(&warning.en);
        note_de.push_str(&warning.de);
    }
    let mut builder = CheckResult::assess(
        format!("din4108-2.table3.{}", element.id),
        "DIN 4108-2",
        ClauseId::new("DIN 4108-2", "Table 3", "R_min"),
        subject.clone(),
        loc("Minimum thermal resistance (Table 3)", "Mindestwärmedurchlasswiderstand (Tabelle 3)"),
    )
    .minimum(Quantity::thermal_resistance_m2k_w(governing_r), Quantity::thermal_resistance_m2k_w(governing_min))
    .annex(AnnexChoice::De)
    .ndps(&rows)
    .ndps(if segmented { &infill_rows } else { &[] })
    .explanation(loc(
        &format!(
            "R = {r:.3} without the surface resistances vs R_min = {r_min:.2} (mass: {:.0} kg/m², usage: {}, zone: '{}', orientation: {:.0}°, inclination: {:.0}°, element kind: {}, adjacent space: {}).{note}",
            surface_mass_kg_m2(&element.layers), used.en, element.zone_id, element.orientation_deg, element.inclination_deg, kind.en, adjacent.en
        ),
        &format!(
            "R = {} ohne die Wärmeübergangswiderstände gegenüber R_min = {} (Masse: {:.0} kg/m², Nutzung: {}, Zone: '{}', Orientierung: {:.0}°, Neigung: {:.0}°, Bauteilart: {}, angrenzender Bereich: {}).{note_de}",
            semio_s_plugin_norm_compliance::german_number(format_args!("{r:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{r_min:.2}")), surface_mass_kg_m2(&element.layers), used.de, element.zone_id, element.orientation_deg, element.inclination_deg, kind.de, adjacent.de
        ),
    ));
    if governing_r >= governing_min && warning.is_some() {
        builder = builder.status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis);
    }
    if governing_r < governing_min {
        let section = if infill_governs { &infill } else { &element.layers };
        if let Some((idx, d_req)) = required_insulation_thickness(section, 0.0, 0.0, governing_min) {
            let layer = &element.layers[idx];
            let target = SubjectRef::new(
                &element.id,
                layer_field_path(&element.id, &layer.id, "thicknessM"),
                loc(&format!("Insulation {}", layer.id), &format!("Dämmung {}", layer.id)),
            );
            builder = builder.remedy(Remedy::at_least(
                target,
                Quantity::length_m(layer.thickness_m),
                Quantity::length_m(d_req),
                loc(
                    &format!(
                        "Increase insulation layer '{}' from {:.0} mm to at least {:.0} mm so R ≥ {:.2} m²K/W.",
                        layer.id,
                        layer.thickness_m * 1000.0,
                        d_req * 1000.0,
                        governing_min
                    ),
                    &format!("Dämmstärke der Schicht '{}' von {:.0} mm auf mindestens {:.0} mm erhöhen, damit R ≥ {} m²K/W.", layer.id, layer.thickness_m * 1000.0, d_req * 1000.0, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", governing_min))),
                ),
            ));
        }
    }
    builder.build()
}

/// ✅️ Interior surface temperature factor f_Rsi = 1 − R_si/R_T of the weakest section through the segments, because the criterion holds at the most unfavourable point ≥ the larger of [`F_RSI_MINIMUM`] and [`f_rsi_minimum`] of the document's room climate (`t_int_c`, `rh_int`) with R_si = 0.25 m²K/W and θ_e = −5 °C (DIN 4108-2 §6.2 mould criterion).
pub fn check_f_rsi(element: &EnvelopeElement, t_int_c: f64, rh_int: f64) -> CheckResult {
    let subject = SubjectRef::new(
        &element.id,
        entity_path("elements", &element.id),
        loc(&format!("Element {}", element.id), &format!("Bauteil {}", element.id)),
    );
    if is_opaque_door(element) {
        return CheckResult::assess(
            format!("din4108-2.frsi.{}", element.id),
            "DIN 4108-2",
            ClauseId::new("DIN 4108-2", "§6", "6.2"),
            subject,
            loc("Mould criterion f_Rsi", "Schimmelpilzkriterium f_Rsi"),
        )
        .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
        .explanation(loc(
            "The f_Rsi limit for opaque doors is missing here, because no source for it is recorded. This door is not verified.",
            "Der Grenzwert f_Rsi für opake Türen fehlt hier, weil keine Quelle dafür hinterlegt ist. Diese Tür ist nicht nachgewiesen.",
        ))
        .annex(AnnexChoice::De)
        .build();
    }
    if element.kind == "window" || element.kind == "door" || element.layers.is_empty() {
        return CheckResult::assess(
            format!("din4108-2.frsi.{}", element.id),
            "DIN 4108-2",
            ClauseId::new("DIN 4108-2", "§6", "6.2"),
            subject,
            loc("Mould criterion f_Rsi", "Schimmelpilzkriterium f_Rsi"),
        )
        .not_applicable(loc("No opaque layer stack to evaluate f_Rsi.", "Kein opaker Schichtaufbau für f_Rsi."))
        .annex(AnnexChoice::De)
        .build();
    }
    if let Some(gap) = resistance_gap(element).or_else(|| room_climate_gap(t_int_c, rh_int)) {
        return gap.check(format!("din4108-2.frsi.{}", element.id), "DIN 4108-2", ClauseId::new("DIN 4108-2", "§6", "6.2"), loc("Mould criterion f_Rsi", "Schimmelpilzkriterium f_Rsi"));
    }
    let (_, r_se) = surface_resistances_inclined(&element.kind, &element.adjacent, element.inclination_deg);
    let r_si = R_SI_MOULD;
    let t_ext_c = MOULD_T_EXT_C;
    let without_temperature = t_int_c == 0.0;
    let f_climate = if without_temperature { F_RSI_MINIMUM } else { f_rsi_minimum(t_int_c, rh_int) };
    let f_min = f_climate.max(F_RSI_MINIMUM);
    let (governs, governs_de) = if f_climate < F_RSI_MINIMUM {
        (
            format!(" The limit {F_RSI_MINIMUM:.2} of the standard climate governs; the entered room climate alone would give {f_climate:.2}."),
            format!(" Maßgebend ist der Grenzwert {} des Normklimas; das eingegebene Raumklima allein ergäbe {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{F_RSI_MINIMUM:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{f_climate:.2}"))),
        )
    } else if f_climate > F_RSI_MINIMUM {
        (
            format!(" The entered room climate governs and raises the limit from {F_RSI_MINIMUM:.2} to {f_climate:.2}."),
            format!(" Maßgebend ist das eingegebene Raumklima; es erhöht den Grenzwert von {} auf {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{F_RSI_MINIMUM:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{f_climate:.2}"))),
        )
    } else {
        (String::new(), String::new())
    };
    let average = 1.0 - r_si / total_resistance(&element.layers, r_si, r_se);
    let f_rsi = average.min(1.0 - r_si / total_resistance(&section_through(&element.layers, |segment| segment.lambda), r_si, r_se));
    let only_the_section_is_too_cold = f_rsi < f_min && average >= f_min;
    let (section, section_de) = if element.layers.iter().all(|layer| layer.segments.is_empty()) {
        Default::default()
    } else {
        (
            format!(" The weakest section through the segments governs; the average is {average:.3}. This one-dimensional path is on the safe side: it leaves out the heat that flows in from the side, so a two-dimensional calculation (EN ISO 10211) would give a milder value."),
            format!(" Maßgebend ist der schwächste Schnitt durch die Abschnitte; der Mittelwert beträgt {}. Dieser eindimensionale Weg liegt auf der sicheren Seite: Er lässt seitlich zufließende Wärme weg, eine zweidimensionale Berechnung (EN ISO 10211) ergäbe daher einen milderen Wert.", semio_s_plugin_norm_compliance::german_number(format_args!("{average:.3}"))),
        )
    };
    let theta_si = t_ext_c + f_rsi * (t_int_c - t_ext_c);
    let zero_entries = if without_temperature && f_rsi >= f_min {
        vec![SubjectRef::new("", "tIntC", loc("Interior temperature θ_i in °C", "Raumlufttemperatur θ_i in °C"))]
    } else {
        Vec::new()
    };
    let assessment = CheckResult::assess(
        format!("din4108-2.frsi.{}", element.id),
        "DIN 4108-2",
        ClauseId::new("DIN 4108-2", "§6", "6.2"),
        subject,
        loc("Mould criterion f_Rsi", "Schimmelpilzkriterium f_Rsi"),
    )
    .minimum(Quantity::new(QuantityKind::Dimensionless, f_rsi), Quantity::new(QuantityKind::Dimensionless, f_min))
    .annex(AnnexChoice::De)
    .ndps(MOULD_ENTRIES);
    let explanation = loc(
        &format!("f_Rsi = 1 − R_si/R_T = {f_rsi:.3} with R_si = {r_si:.2} m²K/W (θ_i={t_int_c:.1} °C, θ_e={t_ext_c:.1} °C, θ_si={theta_si:.1} °C).{governs}{section} Edges and corners of elements that meet Table 3 with continuous insulation need no own proof; every other thermal bridge does."),
        &format!("f_Rsi = 1 − R_si/R_T = {} mit R_si = {} m²K/W (θ_i={} °C, θ_e={} °C, θ_si={} °C).{governs_de}{section_de} Kanten und Ecken aus Bauteilen, die Tabelle 3 mit durchgehender Dämmebene einhalten, brauchen keinen eigenen Nachweis; jede andere Wärmebrücke schon.", semio_s_plugin_norm_compliance::german_number(format_args!("{f_rsi:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{r_si:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{t_int_c:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{t_ext_c:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{theta_si:.1}"))),
    );
    let mut builder = keep_open(assessment, explanation, &zero_entries, ZeroMeaning::MeantOrForgotten);
    if only_the_section_is_too_cold {
        builder = builder.status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis).remedy(Remedy::advisory(
            SubjectRef::new(&element.id, entity_field_path("elements", &element.id, "layers"), loc(&format!("Layers of element '{}'", element.id), &format!("Schichten des Bauteils '{}'", element.id))),
            loc("Insulate the weakest section or verify its surface temperature with a numerical calculation (EN ISO 10211).", "Den schwächsten Schnitt dämmen oder seine Oberflächentemperatur numerisch nachweisen (EN ISO 10211)."),
        ));
    }
    if average < f_min {
        let r_needed = r_si / (1.0 - f_min);
        if let Some((idx, d_req)) = required_insulation_thickness(&element.layers, r_si, r_se, r_needed) {
            let layer = &element.layers[idx];
            builder = builder.remedy(Remedy::at_least(
                SubjectRef::new(
                    &element.id,
                    layer_field_path(&element.id, &layer.id, "thicknessM"),
                    loc(&format!("Insulation {}", layer.id), &format!("Dämmung {}", layer.id)),
                ),
                Quantity::length_m(layer.thickness_m),
                Quantity::length_m(d_req),
                loc(
                    &format!(
                        "Increase insulation '{}' from {:.0} mm to ≥ {:.0} mm so f_Rsi ≥ {f_min:.2}.",
                        layer.id,
                        layer.thickness_m * 1000.0,
                        d_req * 1000.0
                    ),
                    &format!("Dämmstärke '{}' von {:.0} mm auf ≥ {:.0} mm erhöhen, damit f_Rsi ≥ {}.", layer.id, layer.thickness_m * 1000.0, d_req * 1000.0, semio_s_plugin_norm_compliance::german_number(format_args!("{f_min:.2}"))),
                ),
            ));
        }
    }
    builder.build()
}

/// ✅️ Summer heat protection S_vorh ≤ S_zul (DIN 4108-2 §8).
pub fn check_summer_heat(zone: &ThermalZone, climate: ClimateZoneDe, elements: &[EnvelopeElement], usage: &str) -> CheckResult {
    let subject = SubjectRef::new(
        &zone.id,
        entity_field_path("zones", &zone.id, "windows"),
        loc(&format!("Zone {}", zone.id), &format!("Zone {}", zone.id)),
    );
    let openings: Vec<&EnvelopeElement> = elements.iter().filter(|e| e.zone_id == zone.id && admits_sun(e)).collect();
    if zone.windows.is_empty() && openings.is_empty() {
        return CheckResult::assess(
            format!("din4108-2.summer.{}", zone.id),
            "DIN 4108-2",
            ClauseId::new("DIN 4108-2", "§8", "8.3"),
            subject,
            loc("Summer heat protection S_vorh", "Sommerlicher Wärmeschutz S_vorh"),
        )
        .not_applicable(match quoted_ids(elements.iter().filter(|e| e.zone_id == zone.id && is_opaque_door(e))) {
            doors if doors.is_empty() => loc("The zone has no windows.", "Die Zone hat keine Fenster."),
            doors => loc(&format!("The zone has no windows. Recorded as opaque doors: {doors}."), &format!("Die Zone hat keine Fenster. Als opake Türen erfasst: {doors}.")),
        })
        .annex(AnnexChoice::De)
        .build();
    }
    let assumed: &[&str] = if openings.is_empty() { &[] } else { &[OPENING_G, OPENING_FC] };
    if let Some(gap) = solar_gain_gap(zone, &openings) {
        return gap.check(format!("din4108-2.summer.{}", zone.id), "DIN 4108-2", ClauseId::new("DIN 4108-2", "§8", "8.3"), loc("Summer heat protection S_vorh", "Sommerlicher Wärmeschutz S_vorh"));
    }
    let (s_v, factor_rows) = record_ndp_reads(|| s_vorhanden_with_elements(zone, elements));
    if usage != "residential" {
        return CheckResult::assess(
            format!("din4108-2.summer.{}", zone.id),
            "DIN 4108-2",
            ClauseId::new("DIN 4108-2", "§8", "8.3"),
            subject,
            loc("Summer heat protection S_vorh", "Sommerlicher Wärmeschutz S_vorh"),
        )
        .informative(Quantity::new(QuantityKind::Dimensionless, s_v))
        .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
        .ndps(assumed)
        .ndps(&factor_rows)
        .explanation(loc(
            &format!("S_vorh = {s_v:.4}. The permissible values recorded here are for residential use only, so this zone is not verified. Provide a separate proof of summer heat protection."),
            &format!("S_vorh = {}. Die hinterlegten zulässigen Werte gelten nur für Wohnnutzung, daher ist diese Zone nicht nachgewiesen. Den sommerlichen Wärmeschutz gesondert nachweisen.", semio_s_plugin_norm_compliance::german_number(format_args!("{s_v:.4}"))),
        ))
        .annex(AnnexChoice::De)
        .build();
    }
    let region = summer_region(climate);
    let shares = WindowShares::of(zone, &openings);
    let (permissible, limit_rows) = record_ndp_reads(|| {
        let solar = openings.is_empty() && zone_has_solar_control_glazing(zone);
        s_zul_without_window_area(region, &zone.heaviness, &zone.night_ventilation, solar, &shares).map(|value| (value, ndp_common(S2_FACTOR)))
    });
    let Some((without_window_area, window_area_factor)) = permissible else {
        let check = CheckResult::assess(
            format!("din4108-2.summer.{}", zone.id),
            "DIN 4108-2",
            ClauseId::new("DIN 4108-2", "§8", "8.3"),
            subject,
            loc("Summer heat protection S_vorh", "Sommerlicher Wärmeschutz S_vorh"),
        )
        .informative(Quantity::new(QuantityKind::Dimensionless, s_v))
        .annex(AnnexChoice::De)
        .ndps(assumed)
        .ndps(&factor_rows);
        return summer_limit_gap(zone).open(check).build();
    };
    let s_z = without_window_area - window_area_factor * shares.floor;
    let shown_limit = s_z.max(0.0);
    let assessment = CheckResult::assess(
        format!("din4108-2.summer.{}", zone.id),
        "DIN 4108-2",
        ClauseId::new("DIN 4108-2", "§8", "8.3"),
        subject,
        loc("Summer heat protection S_vorh", "Sommerlicher Wärmeschutz S_vorh"),
    )
    .utilization(Quantity::new(QuantityKind::Dimensionless, s_v), Quantity::new(QuantityKind::Dimensionless, shown_limit))
    .annex(AnnexChoice::De)
    .ndps(assumed)
    .ndps(&factor_rows)
    .ndps(&limit_rows);
    let (summer, construction, night) = (climate_name(climate), choices::label(choices::HEAVINESS, &zone.heaviness), choices::label(choices::NIGHT, &zone.night_ventilation));
    let (floor, inclined, north) = (shares.floor * 100.0, shares.inclined * 100.0, shares.north * 100.0);
    let inclinations = zone.windows.iter().map(|window| window.inclination_deg.to_string()).collect::<Vec<_>>().join("; ");
    let mut explanation = loc(
        &format!("S_vorh = {s_v:.4}, S_zul = {s_z:.4}. {}, {}, {}. Window inclination in °: {inclinations}. The window area is {floor:.1}% of the floor area, {inclined:.0}% of it inclined and {north:.0}% facing north; all three change S_zul. Passive cooling cannot be recorded and is not counted.", summer.en, construction.en, night.en),
        &format!("S_vorh = {}, S_zul = {}. {}, {}, {}. Fensterneigung in °: {}. Die Fensterfläche beträgt {} % der Grundfläche, davon {inclined:.0} % geneigt und {north:.0} % nach Norden; alle drei ändern S_zul. Passive Kühlung lässt sich nicht erfassen und zählt nicht mit.", semio_s_plugin_norm_compliance::german_number(format_args!("{s_v:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{s_z:.4}")), summer.de, construction.de, night.de, semio_s_plugin_norm_compliance::german_number(&inclinations), semio_s_plugin_norm_compliance::german_number(format_args!("{floor:.1}"))),
    );
    if !openings.is_empty() {
        let ids = quoted_ids(openings.iter().copied());
        explanation = loc(
            &format!("S_vorh = {s_v:.4}, S_zul = {s_z:.4}. The total solar energy transmittance g and the shading reduction factor F_c of the envelope openings {ids} are not recorded. Record these openings as windows of the zone with both values."),
            &format!("S_vorh = {}, S_zul = {}. Für die Hüllflächenöffnungen {ids} sind der Gesamtenergiedurchlassgrad g und der Abminderungsfaktor F_c nicht erfasst. Diese Öffnungen als Fenster der Zone mit beiden Werten erfassen.", semio_s_plugin_norm_compliance::german_number(format_args!("{s_v:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{s_z:.4}"))),
        );
    }
    let mut builder = assessment.explanation(explanation);
    if s_v > s_z {
        let scale = (without_window_area / (s_v + window_area_factor * shares.floor)).clamp(0.0, 1.0);
        let shading_scale = (s_z / s_v).clamp(0.0, 1.0);
        let floor_req = zone.floor_area_m2 / scale;
        if floor_req.is_finite() && floor_req > zone.floor_area_m2 + 1e-12 {
            builder = builder.remedy(Remedy::at_least(
                SubjectRef::new(
                    &zone.id,
                    entity_field_path("zones", &zone.id, "floorAreaM2"),
                    loc(&format!("Zone {}", zone.id), &format!("Zone {}", zone.id)),
                ),
                Quantity::area_m2(zone.floor_area_m2),
                Quantity::area_m2(floor_req),
                loc(
                    &format!("Increase floor area of '{}' from {:.1} m² to ≥ {:.1} m² so S_vorh ≤ S_zul.", zone.id, zone.floor_area_m2, floor_req),
                    &format!("Nutzfläche von '{}' von {} m² auf ≥ {} m² erhöhen, damit S_vorh ≤ S_zul.", zone.id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", zone.floor_area_m2)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", floor_req))),
                ),
            ));
        }
        for win in &zone.windows {
            let fc_req = win.shading_fc * shading_scale;
            if fc_req > 0.0 && fc_req + 1e-12 < win.shading_fc {
                builder = builder.remedy(Remedy::at_most(
                    SubjectRef::new(
                        &win.id,
                        window_field_path(&zone.id, &win.id, "shadingFc"),
                        loc(&format!("Window {}", win.id), &format!("Fenster {}", win.id)),
                    ),
                    Quantity::new(QuantityKind::Dimensionless, win.shading_fc),
                    Quantity::new(QuantityKind::Dimensionless, fc_req),
                    loc(
                        &format!("Reduce shading factor F_c of '{}' from {:.2} to ≤ {:.2} (or reduce the g-value or the window area).", win.id, win.shading_fc, fc_req),
                        &format!("Abminderungsfaktor F_c von '{}' von {} auf ≤ {} senken (oder den g-Wert oder die Fensterfläche reduzieren).", win.id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", win.shading_fc)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", fc_req))),
                    ),
                ));
            }
            let area_req = win.area_m2 * scale;
            if area_req + 1e-12 < win.area_m2 {
                builder = builder.remedy(Remedy::at_most(
                    SubjectRef::new(
                        &win.id,
                        window_field_path(&zone.id, &win.id, "areaM2"),
                        loc(&format!("Window {}", win.id), &format!("Fenster {}", win.id)),
                    ),
                    Quantity::area_m2(win.area_m2),
                    Quantity::area_m2(area_req),
                    loc(
                        &format!("Reduce window area of '{}' from {:.1} m² to ≤ {:.1} m².", win.id, win.area_m2, area_req),
                        &format!("Fensterfläche von '{}' von {} m² auf ≤ {} m² reduzieren.", win.id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", win.area_m2)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", area_req))),
                    ),
                ));
            }
        }
        for el in elements.iter().filter(|e| e.zone_id == zone.id && admits_sun(e) && e.area_m2 > 0.0) {
            let area_req = el.area_m2 * scale;
            if area_req + 1e-12 < el.area_m2 {
                builder = builder.remedy(Remedy::at_most(
                    SubjectRef::new(
                        &el.id,
                        entity_field_path("elements", &el.id, "areaM2"),
                        loc(&format!("Element {}", el.id), &format!("Bauteil {}", el.id)),
                    ),
                    Quantity::area_m2(el.area_m2),
                    Quantity::area_m2(area_req),
                    loc(
                        &format!("Reduce transparent envelope area of '{}' from {:.1} m² to ≤ {:.1} m².", el.id, el.area_m2, area_req),
                        &format!("Transparente Hüllfläche von '{}' von {} m² auf ≤ {} m² reduzieren.", el.id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", el.area_m2)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", area_req))),
                    ),
                ));
            }
        }
    }
    builder.build()
}
// #endregion 🔖️Part2
//#endregion 🔖️ComplianceHelpers
