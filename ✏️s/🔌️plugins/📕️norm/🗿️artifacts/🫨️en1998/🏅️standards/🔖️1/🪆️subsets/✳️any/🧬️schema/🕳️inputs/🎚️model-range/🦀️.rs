//! 🎚️ The range of numbers and counts the EN 1998 model covers: mutations and readers accept every value, so one that means nothing or lies beyond the model is reported under its field and never reaches a formula.

use super::names;
use crate::bridge::MOST_SUPPORTS;
use crate::part_1::MOST_STOREYS;
use crate::part_2::bridge_class;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Remedy, SubjectRef};

/// 🔝️ The largest magnitude of any entered number, in its own unit: a bound of this model, not of the standard.
pub const LARGEST: f64 = 1.0e18;

/// 🔢️ One number of a document row: the schema definition, the row, the field in the spelling of the code and whether a negative value has a meaning.
pub struct Number<'a> {
    pub definition: &'static str,
    pub row: &'a dyn Fn() -> String,
    pub field: &'static str,
    pub signed: bool,
    pub value: &'a mut f64,
}

macro_rules! row {
    ($visit:ident, $definition:literal, $path:expr, $row:expr, [$($unsigned:ident)*], [$($signed:ident)*]) => {{
        let path = $path;
        $($visit(Number { definition: $definition, row: &path, field: stringify!($unsigned), signed: false, value: &mut $row.$unsigned });)*
        $($visit(Number { definition: $definition, row: &path, field: stringify!($signed), signed: true, value: &mut $row.$signed });)*
    }};
}

/// 🔢️ Visits every number of the document whose range the schema leaves open.
pub fn numbers(document: &mut En1998Snapshot, visit: &mut dyn FnMut(Number<'_>)) {
    row!(visit, "En1998Site", || "site".to_owned(), document.site, [s_ap_r a_gr v_s30_m_s n_spt c_u_kpa soft_clay_thickness_m soft_clay_pi alluvium_thickness_m alluvium_v_s_m_s below_alluvium_v_s_m_s], []);
    for r in &mut document.buildings {
        row!(visit, "En1998Building", || format!("buildings[id={}]", r.id), r, [plan_width_m plan_length_m t1_given_s ct nu masonry_wall_area_ratio accidental_eccentricity_ratio setback_ratio plan_envelope_gap_ratio joint_gap_m nonstructural_weight_n nonstructural_height_m nonstructural_period_s nonstructural_q nonstructural_resistance_n column_moment_sum_nm beam_moment_sum_nm tie_down_moment_nm storey_stiffness_ratio nonstructural_gamma_a], [overturning_base_x_m overturning_base_y_m]);
        for s in &mut r.systems {
            row!(visit, "En1998System", || format!("buildings[id={}].systems[id={}]", r.id, s.id), s, [q0 alpha_u_over_alpha_1 k_w base_shear_resistance_n], []);
        }
        for s in &mut r.members {
            row!(visit, "En1998Member", || format!("buildings[id={}].members[id={}]", r.id, s.id), s, [min_dimension_m rho rho_prime omega_wd fastener_diameter_mm timber_thickness_mm wall_thickness_m wall_effective_height_m wall_length_m wall_poisson_ratio effective_stiffness_ratio], [wall_direction_rad wall_start_x_m wall_start_y_m]);
        }
        for s in &mut r.storeys {
            row!(visit, "En1998Storey", || format!("buildings[id={}].storeys[id={}]", r.id, s.id), s, [height_m permanent_gk_n stiffness_x stiffness_y shear_resistance_n], [centre_of_mass_x_m centre_of_mass_y_m centre_of_stiffness_x_m centre_of_stiffness_y_m drift_x_m drift_y_m]);
            for v in &mut s.variables {
                row!(visit, "En1998VariableAction", || format!("buildings[id={}].storeys[id={}].variables[id={}]", r.id, s.id, v.id), v, [qk_n], []);
            }
        }
    }
    for r in &mut document.bridges {
        row!(visit, "En1998Bridge", || format!("bridges[id={}]", r.id), r, [period_ratio fundamental_period_s v_rd_n bearing_d_rd_m permanent_gk_n pier_height_m pier_moment_rd_nm pier_shear_rd_n deck_length_m deck_ei_nm2 vertical_period_s pier_cracked_inertia_ratio], [bearing_offset_displacement_m]);
        for v in &mut r.variables {
            row!(visit, "En1998VariableAction", || format!("bridges[id={}].variables[id={}]", r.id, v.id), v, [qk_n], []);
        }
    }
    for r in &mut document.assessments {
        row!(visit, "En1998Assessment", || format!("assessments[id={}]", r.id), r, [r_k_n gamma_el chord_rotation_yield_rad chord_rotation_ultimate_rad retrofit_chord_rotation_yield_rad retrofit_chord_rotation_ultimate_rad section_depth_m section_width_m effective_depth_m shear_span_m tension_steel_area_m2 compression_steel_area_m2 bar_diameter_mm steel_yield_mpa concrete_strength_mpa stirrup_leg_area_m2 stirrup_spacing_m stirrup_yield_mpa core_width_m core_depth_m restrained_bar_count restrained_bar_spacing_m diagonal_reinforcement_ratio shear_cracking_before_yield intermediate_steel_area_m2], [chord_rotation_demand_rad axial_force_n shear_force_demand_n]);
    }
    for r in &mut document.silos {
        row!(visit, "En1998Silo", || format!("silos[id={}]", r.id), r, [height_m radius_m permanent_gk_n content_qk_n filling_ratio n_rd_n v_rd_n q_nominal], []);
    }
    for r in &mut document.tanks {
        row!(visit, "En1998Tank", || format!("tanks[id={}]", r.id), r, [height_m radius_m permanent_gk_n content_qk_n filling_ratio v_rd_n shell_strength_mpa shell_thickness_m], []);
    }
    for r in &mut document.foundations {
        row!(visit, "En1998Foundation", || format!("foundations[id={}]", r.id), r, [area_m2 p_rd_pa passive_resistance_n k_foundation k_soil liq_n1_60 liq_fines_percent liq_depth_m liq_unit_weight_n_m3 liq_magnitude liq_layer_thickness_m footing_width_m bearing_n_max_n soil_friction_angle_deg pile_diameter_m pile_length_m pile_modulus_pa pile_subgrade_modulus_n_m3 pile_head_fixed pile_interface_depth_m pile_upper_vs_m_s pile_lower_vs_m_s pile_moment_rd_nm base_friction_angle_deg base_pore_pressure_pa], [liq_water_depth_m bearing_axial_n bearing_shear_n bearing_moment_nm pile_head_shear_n]);
    }
    for r in &mut document.retaining_walls {
        row!(visit, "En1998RetainingWall", || format!("retainingWalls[id={}]", r.id), r, [height_m phi_deg soil_gamma r h_rd_n_per_m water_height_m saturated_gamma permeability_m_s], []);
    }
    for r in &mut document.towers {
        row!(visit, "En1998Tower", || format!("towers[id={}]", r.id), r, [height_m m_rd_nm q_nominal permanent_gk_n ei_nm2 base_rotational_stiffness_nm], []);
        for v in &mut r.variables {
            row!(visit, "En1998VariableAction", || format!("towers[id={}].variables[id={}]", r.id, v.id), v, [qk_n], []);
        }
    }
    for r in &mut document.soil_layers {
        row!(visit, "En1998SoilLayer", || format!("soilLayers[id={}]", r.id), r, [thickness_m unit_weight_n_m3 shear_wave_velocity_m_s n1_60 fines_percent], []);
    }
    for r in &mut document.diaphragms {
        row!(visit, "En1998Diaphragm", || format!("diaphragms[id={}]", r.id), r, [thickness_m span_m depth_m opening_width_m shear_strength_mpa chord_area_m2 chord_strength_mpa gamma_d], []);
    }
    for r in &mut document.accelerograms {
        row!(visit, "En1998Accelerogram", || format!("accelerograms[id={}]", r.id), r, [dt_s], [scale_factor]);
    }
    for r in &mut document.piers {
        row!(visit, "En1998Pier", || format!("piers[id={}]", r.id), r, [height_m section_b_m section_h_m modulus_mpa moment_rd_nm shear_rd_n reinforcement_ratio cover_m concrete_fck_mpa steel_fyk_mpa], [x_m axial_load_n]);
    }
    for r in &mut document.bearings {
        row!(visit, "En1998Bearing", || format!("bearings[id={}]", r.id), r, [stiffness_n_per_m d_rd_m seat_length_m min_support_length_m], [x_m offset_displacement_m]);
    }
    for r in &mut document.joints {
        row!(visit, "En1998Joint", || format!("joints[id={}]", r.id), r, [column_moment_rd_nm beam_moment_rd_nm], [x_m y_m]);
    }
    for r in &mut document.placements {
        row!(visit, "En1998Placement", || format!("placements[id={}]", r.id), r, [], [x y z yaw]);
    }
    for r in &mut document.tie_beams {
        row!(visit, "En1998TieBeam", || format!("tieBeams[id={}]", r.id), r, [span width depth steel_area steel_design_strength displacement_limit], [relative_displacement]);
    }
    for r in &mut document.slopes {
        row!(visit, "En1998Slope", || format!("slopes[id={}]", r.id), r, [height angle friction_angle cohesion topographic_amplification circle_radius], [circle_centre_x circle_centre_z]);
    }
    for r in &mut document.isolation_systems {
        row!(visit, "En1998IsolationSystem", || format!("isolationSystems[id={}]", r.id), r, [strength_n stiffness_n_per_m yield_displacement_m capacity_m], [offset_displacement_m]);
    }
    for r in &mut document.pier_bases {
        row!(visit, "En1998PierBase", || format!("pierBases[id={}]", r.id), r, [radius_m soil_vs_m_s soil_unit_weight_n_m3 poisson_ratio], []);
    }
    for r in &mut document.critical_regions {
        row!(visit, "En1998CriticalRegion", || format!("criticalRegions[id={}]", r.id), r, [section_width_m section_depth_m clear_length_m hooped_length_m core_width_m core_depth_m concrete_design_strength_mpa steel_design_yield_mpa hoop_design_yield_mpa longitudinal_steel_area_m2 longitudinal_bar_diameter_m longitudinal_bar_max_diameter_m hoop_diameter_m hoop_spacing_m hoop_legs_x hoop_legs_y restrained_bar_count restrained_bar_spacing_m], [axial_force_n]);
    }
}

/// 🔤️ The spelling of a field in the document.
pub fn camel(field: &str) -> String {
    let mut upper = false;
    field.chars().filter_map(|c| if c == '_' { upper = true; None } else if std::mem::take(&mut upper) { Some(c.to_ascii_uppercase()) } else { Some(c) }).collect()
}

/// 🚫️ An entry the evaluation does not use: its row and field, whether it is an input error or only beyond the model, and the reason and the instruction in English and German.
#[derive(Clone, Debug, PartialEq)]
pub struct Refused {
    pub row: String,
    pub field: String,
    pub status: CheckStatus,
    pub reason: LocalizedCopy,
    pub instruction: LocalizedCopy,
}

fn beyond(row: String, field: String, value: String, limit_en: &str, limit_de: &str) -> Refused {
    let LocalizedCopy { en, de } = names::field(&format!("{row}.{field}"));
    Refused {
        status: CheckStatus::UnverifiedBasis,
        reason: LocalizedCopy::new(format!("{en} = {value} is outside the range of our model ({limit_en}), a limit of the model and not of the standard."), format!("{de} = {value} liegt außerhalb des Bereichs unseres Modells ({limit_de}), einer Grenze des Modells und nicht der Norm.", value = semio_s_plugin_norm_compliance::german_number(value))),
        instruction: LocalizedCopy::new(format!("Correct the entry {en} to stay within the range: {limit_en}."), format!("Eintrag {de} so berichtigen, dass er im Bereich bleibt: {limit_de}.")),
        row,
        field,
    }
}

fn error(row: String, field: String, value: String, rule_en: &str, rule_de: &str) -> Refused {
    let LocalizedCopy { en, de } = names::field(&format!("{row}.{field}"));
    Refused {
        status: CheckStatus::Fail,
        reason: LocalizedCopy::new(format!("{en} = {value} is not allowed: it must be {rule_en}."), format!("{de} = {value} ist nicht zulässig: der Wert muss {rule_de} sein.", value = semio_s_plugin_norm_compliance::german_number(value))),
        instruction: LocalizedCopy::new(format!("Correct the entry {en}: it must be {rule_en}."), format!("Eintrag {de} berichtigen: der Wert muss {rule_de} sein.")),
        row,
        field,
    }
}

fn judge(number: &Number<'_>) -> Option<Refused> {
    let value = *number.value;
    let (row, field) = (|| (number.row)(), || camel(number.field));
    if value.is_nan() {
        Some(error(row(), field(), "NaN".into(), "a number", "eine Zahl"))
    } else if value < 0.0 && !number.signed {
        Some(error(row(), field(), value.to_string(), "at least 0", "mindestens 0"))
    } else if value.abs() > LARGEST {
        Some(beyond(row(), field(), format!("{value:e}"), "at most 1e18 in magnitude", "Betrag höchstens 1e18"))
    } else {
        None
    }
}

/// 🧹️ The document as the evaluation uses it, every refused number standing at 0 (not entered), with the refused entries.
pub fn usable(document: &En1998Snapshot) -> (En1998Snapshot, Vec<Refused>) {
    let (mut used, mut refused) = (document.clone(), Vec::new());
    numbers(&mut used, &mut |number| {
        if let Some(entry) = judge(&number) {
            refused.push(entry);
            *number.value = 0.0;
        }
    });
    for bridge in used.bridges.iter_mut().filter(|b| b.importance_class != 0.0 && bridge_class(b.importance_class).is_none()) {
        refused.push(error(format!("bridges[id={}]", bridge.id), "importanceClass".into(), if bridge.importance_class.abs() > LARGEST { format!("{:e}", bridge.importance_class) } else { bridge.importance_class.to_string() }, "1, 2 or 3", "1, 2 oder 3"));
        bridge.importance_class = 0.0;
    }
    let count = |row: String, field: &str, count: usize, most: usize| (count > most).then(|| beyond(row, field.to_owned(), count.to_string(), &format!("at most {most} rows"), &format!("höchstens {most} Zeilen")));
    refused.extend(document.buildings.iter().filter_map(|b| count(format!("buildings[id={}]", b.id), "storeys", b.storeys.len(), MOST_STOREYS)));
    for bridge in &used.bridges {
        let piers: Vec<_> = used.piers.iter().filter(|p| p.bridge_id == bridge.id).collect();
        let abutments = used.bearings.iter().filter(|b| b.bridge_id == bridge.id && !piers.iter().any(|p| p.id == b.pier_id));
        let lines: Vec<_> = piers.iter().map(|p| ("piers", &p.id, p.x_m)).chain(abutments.map(|b| ("bearings", &b.id, b.x_m))).collect();
        refused.extend(count(format!("bridges[id={}]", bridge.id), "supports", lines.len(), MOST_SUPPORTS));
        let length = bridge.deck_length_m;
        refused.extend(lines.into_iter().filter(|(_, _, x)| length > 0.0 && !crate::bridge::on_deck(*x, length)).map(|(collection, id, x)| {
            error(format!("{collection}[id={id}]"), "xM".into(), x.to_string(), &format!("between 0 and the deck length {length}"), &format!("zwischen 0 und der Überbaulänge {length}", length = semio_s_plugin_norm_compliance::german_number(length)))
        }));
    }
    (used, refused)
}

/// 🚫️ One check per refused entry: failing for an input error, open beyond the range of the model.
pub fn checks(refused: Vec<Refused>, annex: AnnexChoice) -> Vec<CheckResult> {
    refused
        .into_iter()
        .map(|Refused { row, field, status, reason, instruction }| {
            let path = format!("{row}.{field}");
            let subject = SubjectRef::new(&row, &path, names::field(&path));
            CheckResult::assess(format!("en1998.integrity.range.{path}"), "EN 1998 integrity", ClauseId::new("EN 1998", "§2", "bound"), subject.clone(), LocalizedCopy::new("Input within the range of the model", "Eingabe im Bereich des Modells"))
                .annex(annex)
                .evidence_only(status)
                .explanation(reason)
                .remedy(Remedy::advisory(subject, instruction))
                .build()
        })
        .collect()
}
