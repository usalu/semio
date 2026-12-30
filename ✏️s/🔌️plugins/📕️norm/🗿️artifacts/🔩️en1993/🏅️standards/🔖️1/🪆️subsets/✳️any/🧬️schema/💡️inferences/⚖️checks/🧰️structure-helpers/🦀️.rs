//! 🧰️ EN 1993 structure helpers: section and material lookup, member kinds, the design points of tower legs, and the referential-integrity checks.

use super::*;
use crate::clauses::misc;
use semio_s_artifact_norm_en1993_checks_frame_context::{case_actions, combine_rows, combine_scalar_forces, member_effect_rows, peak_scalar, uls_rows, ActionClass, CaseAction};

//#region 🔥️FireTemperatures
/// 🧱️ The steel of the exposed member, stainless or carbon steel.
pub fn fire_steel(document: &En1993Snapshot, fire: &semio_s_artifact_norm_en1993_model::FireExposure) -> clauses::fatigue_fire::HeatedSteel {
    let material = document.members.iter().find(|m| m.id == fire.member_id).and_then(|m| find_material(document, &m.material_id));
    if material.is_some_and(|m| m.kind == semio_s_artifact_norm_en1993_model::MaterialKind::Stainless) { clauses::fatigue_fire::HeatedSteel::Stainless } else { clauses::fatigue_fire::HeatedSteel::Carbon }
}

/// 📈️ The heating [s, °C] of a fire exposure up to `minutes` of ISO 834, with its protection.
pub fn fire_heating(document: &En1993Snapshot, fire: &semio_s_artifact_norm_en1993_model::FireExposure, minutes: f64) -> Vec<(f64, f64)> {
    part_1_2::steel_temperature_history(fire_steel(document, fire), minutes, fire.section_factor, fire.protection_thickness, fire.protection_conductivity, fire.protection_density, fire.protection_specific_heat)
}

/// 🌡️ The steel temperature θ_a [°C] every check and every drawing of a fire exposure uses: the entered design temperature, or the calculated heating at the rating where that is higher.
pub fn fire_steel_temperature(document: &En1993Snapshot, fire: &semio_s_artifact_norm_en1993_model::FireExposure) -> f64 {
    let heated = fire_heating(document, fire, part_1_2::rating_minutes(part_1_2::parse_rating(fire.rating.as_str())));
    heated.last().map_or(fire.design_temperature, |(_, theta)| fire.design_temperature.max(*theta))
}

/// 🧯️ The heat ratio φ of an entered protection where it is too heavy for the increments of 4.2.5.2 (see [`part_1_2::HEAVY_PROTECTION`]).
pub fn heavy_protection(document: &En1993Snapshot, fire: &semio_s_artifact_norm_en1993_model::FireExposure) -> Option<f64> {
    let phi = part_1_2::protection_heat_per_metre(fire_steel(document, fire), fire.section_factor, fire.protection_density, fire.protection_specific_heat) * fire.protection_thickness;
    (phi > part_1_2::HEAVY_PROTECTION).then_some(phi)
}

/// 🔥️ The least section factor (1/m) of the exposed section, a box around it with fire on three sides, with the entered one where that is clearly smaller; an unprotected section keeps the shadow factor 0.9.
pub fn low_section_factor(document: &En1993Snapshot, fire: &semio_s_artifact_norm_en1993_model::FireExposure) -> Option<(f64, f64)> {
    let section = document.members.iter().find(|m| m.id == fire.member_id).and_then(|m| find_section(document, &m.section_id)).filter(|s| s.area > 0.0)?;
    let shadow = if fire.protection_thickness > 0.0 { 1.0 } else { 0.9 };
    let least = shadow * (2.0 * section.h + section.b) / section.area;
    (fire.section_factor > 0.0 && fire.section_factor < least / (1.0 + input_bounds::AREA_DEVIATION)).then_some((least, fire.section_factor))
}

/// 🧯️ The thickest protection (m) offered for a fire exposure: at most 80 mm and not too heavy for the increments, but never less than the entered one.
pub fn thickest_protection(document: &En1993Snapshot, fire: &semio_s_artifact_norm_en1993_model::FireExposure) -> f64 {
    let per_metre = part_1_2::protection_heat_per_metre(fire_steel(document, fire), fire.section_factor, fire.protection_density, fire.protection_specific_heat);
    let light = if per_metre > 0.0 { part_1_2::HEAVY_PROTECTION / per_metre } else { f64::INFINITY };
    part_1_2::THICKEST_PROTECTION.min(light).max(fire.protection_thickness)
}

/// 🧱️ Whether the exposed member has a class 4 section, whose critical temperature does not depend on μ0.
pub fn fire_class4(document: &En1993Snapshot, fire: &semio_s_artifact_norm_en1993_model::FireExposure) -> bool {
    let member = document.members.iter().find(|m| m.id == fire.member_id);
    member.and_then(|m| find_section(document, &m.section_id).zip(find_material(document, &m.material_id))).is_some_and(|(section, material)| part_1_1::section_class_fire(section, material.fy) == 4)
}

/// 🌡️ The critical temperature θ_a,cr [°C] of a fire exposure (4.2.4; 4.2.3.6 for class 4).
pub fn fire_critical_temperature(document: &En1993Snapshot, fire: &semio_s_artifact_norm_en1993_model::FireExposure) -> f64 {
    if fire_class4(document, fire) { part_1_2::critical_temperature_class4_c() } else { part_1_2::critical_temperature_c(fire.mu0) }
}
//#endregion 🔥️FireTemperatures

//#region 🔖️ComplianceHelpers
pub fn next_section_options(current: &SteelSection, need_area: f64, need_wpl: f64) -> Vec<String> {
    let mut opts: Vec<String> = rolled_heb_catalogue()
        .into_iter()
        .filter(|s| s.area + 1e-12 >= need_area && s.w_pl_y + 1e-12 >= need_wpl && s.id != current.id)
        .map(|s| s.id)
        .collect();
    if opts.is_empty() {
        opts = rolled_heb_catalogue()
            .into_iter()
            .filter(|s| (s.area > current.area + 1e-12 || s.w_pl_y > current.w_pl_y + 1e-12) && s.id != current.id)
            .map(|s| s.id)
            .collect();
    }
    if opts.is_empty() {
        if let Some(best) = rolled_heb_catalogue().into_iter().max_by(|a, b| a.area.partial_cmp(&b.area).unwrap_or(std::cmp::Ordering::Equal)) {
            if best.id != current.id {
                opts.push(best.id);
            }
        }
    }
    opts
}

pub fn find_material<'a>(doc: &'a En1993Snapshot, id: &str) -> Option<&'a SteelMaterial> {
    doc.materials.iter().find(|m| m.id == id)
}

pub fn find_section<'a>(doc: &'a En1993Snapshot, id: &str) -> Option<&'a SteelSection> {
    doc.sections.iter().find(|s| s.id == id)
}

/// 📋️ Full hierarchical EN 1993 evaluation with remedies.

/// 🧩 Normalize memberType (beam / column / beamColumn / brace / tie) for check gating.
pub fn member_kind(raw: &str) -> String {
    raw.to_ascii_lowercase().replace(['_', '-'], "")
}

/// 🧱️ Whether the member is fixed at one end and free at the other.
pub fn is_cantilever(member: &SteelMember) -> bool {
    member.warping_support == semio_s_artifact_norm_en1993_model::WarpingSupport::Cantilever
}

/// 🌀️ M_cr (N·m) of a member over the unrestrained `length`: the closed form between forks, and for a cantilever without a lateral restraint at its tip the finite-element solution of a beam fixed at one end and free at the other, with the load at the entered height (a linear diagram is the one of a load at the tip).
pub fn member_m_cr(member: &SteelMember, section: &SteelSection, material: &SteelMaterial, length: f64) -> f64 {
    let between_forks = || part_1_1::m_cr_rolled_nm(section, material, length, member.end_moment_ratio_psi, member.load_application.as_str(), member.moment_diagram.as_str());
    if !is_cantilever(member) || part_1_1::ltb_not_applicable(section) || !(length > 0.0 && length >= 0.999 * member.length) {
        return between_forks();
    }
    cantilever_m_cr(member, section, material, length).unwrap_or_else(between_forks)
}

fn cantilever_m_cr(member: &SteelMember, section: &SteelSection, material: &SteelMaterial, length: f64) -> Option<f64> {
    use crate::clauses::mcr_fe::{mcr_fe, BeamProps, Load, Restraints, Support, SOLVED};
    use semio_s_artifact_norm_en1993_model::{LoadApplication, MomentDiagram};
    const ELEMENTS: usize = 24;
    let l = length * 1e3;
    let props = BeamProps { l, e: material.e_modulus / 1e6, g: material.g_modulus / 1e6, iz: section.iz * 1e12, it: section.it * 1e12, iw: section.iw * 1e18 };
    let zg = match member.load_application {
        LoadApplication::TopFlange => section.h * 500.0,
        LoadApplication::BottomFlange => -section.h * 500.0,
        _ => 0.0,
    };
    let (diagram, psi) = (member.moment_diagram, member.end_moment_ratio_psi);
    let (shape, line) = match diagram {
        MomentDiagram::Uniform => (0.0, 0.0),
        MomentDiagram::Parabolic => (1.0, 2.0 / (l * l)),
        _ => (2.0, (1.0 - psi) / l),
    };
    let last = l * (1.0 - 1.0 / ELEMENTS as f64);
    let moment = |x: f64| match diagram {
        MomentDiagram::Uniform => -1.0,
        MomentDiagram::Parabolic => -(1.0 - x / l).powi(2),
        _ => -(1.0 + (psi - 1.0) * x / l) / psi.abs().max(1.0),
    };
    let load = |x: f64| match diagram {
        MomentDiagram::Uniform => 0.0,
        MomentDiagram::Parabolic => line,
        _ if x > last => line / psi.abs().max(1.0) / (l - last),
        _ => 0.0,
    };
    let key = [l, props.e, props.g, props.iz, props.it, props.iw, zg, shape, psi, -1.0, ELEMENTS as f64, 0.0, 0.0, 0.0, 0.0].map(f64::to_bits);
    let restraints = Restraints { supports: vec![Support::fixed(0.0)], torsional_spring_per_length: 0.0, lateral_springs: Vec::new() };
    let solved = SOLVED.shared(key, || mcr_fe(&props, &Load { moment: &moment, line_load: &load, zg }, &restraints, ELEMENTS));
    solved.as_ref().as_ref().map(|found| found.lambda / 1e3)
}

/// 🏗️ Equivalent uniform moment factors C_my, C_mz of Annex B: the factor of the moment diagram, and 0.9 about an axis in which the member buckles with sway, i.e. with a buckling length above its own length (Table B.3).
pub fn sway_moment_factors(member: &SteelMember, length: f64, from_diagram: f64) -> (f64, f64) {
    let factor = |buckling: f64| if length > 0.0 && buckling > 1.001 * length { from_diagram.max(0.9) } else { from_diagram };
    (factor(member.buckling_length_y), factor(member.buckling_length_z))
}

pub fn kind_allows_flexural_buckling(kind: &str) -> bool {
    !matches!(kind, "beam" | "tie")
}

pub fn kind_allows_ltb(kind: &str) -> bool {
    !matches!(kind, "column" | "brace" | "tie")
}

pub fn kind_allows_bending(kind: &str) -> bool {
    !matches!(kind, "brace" | "tie")
}

pub fn kind_allows_compression(kind: &str) -> bool {
    kind != "tie"
}

pub fn kind_allows_member_interaction(kind: &str) -> bool {
    matches!(kind, "beamcolumn" | "column") || kind.is_empty()
}

/// 🗼 The ultimate design point of a tower leg: axial force and bending moments of ONE combination, the one with the largest section utilisation. The axial force comes from the rows of the leg, the moments from the member rows of the same load cases; for a `FrameDerived` member the moments are design values of the frame and meet the largest axial force.
#[derive(Clone, Debug)]
pub struct TowerDesignPoint {
    pub n: f64,
    pub my: f64,
    pub mz: f64,
    pub axial_combination: String,
    pub moment_combination: String,
    pub ndps: Vec<&'static str>,
}

/// 🌡️ Governing thickness t (mm) and reference temperature T_Ed (°C) of EN 1993-1-10 2.1 for a member, shared by the toughness check and its diagram.
pub fn toughness_point(member: &SteelMember, section: &SteelSection) -> (f64, f64) {
    let t = section.tf.max(section.tw) * 1e3;
    let dt_cf = if member.cold_forming_radius > 0.0 { misc::cold_forming_shift(t, member.cold_forming_radius * 1e3) } else { 0.0 };
    (t, misc::reference_temperature(member.design_temperature, member.radiation_shift, member.stress_shift, member.margin_shift, member.strain_rate_shift, dt_cf))
}

/// 🌡️ Stress level σ_Ed/f_y(t) of the toughness check: the larger of the entered level and the largest elastic tension at a section corner under G + ψ₁ Q₁ + Σ ψ₂ Q (EN 1993-1-10 2.2, unverified), relieving variable actions left out, with the registry ids of ψ when the computed level governs.
pub fn toughness_stress_ratio(document: &En1993Snapshot, member: &SteelMember, section: &SteelSection, material: &SteelMaterial) -> (f64, Vec<&'static str>) {
    let entered = (member.toughness_stress_ratio, Vec::new());
    if !(section.area > 0.0 && section.w_el_y > 0.0 && section.w_el_z > 0.0 && material.fy > 0.0) {
        return entered;
    }
    let actions = case_actions(document, &member_effect_rows(document, &member.id));
    let mut worst = entered;
    for (side_y, side_z) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let tension = |a: &CaseAction| -a.effects[0] / section.area + side_y * a.effects[3] / section.w_el_y + side_z * a.effects[4] / section.w_el_z;
        let permanent: f64 = actions.iter().filter(|a| a.class == ActionClass::Permanent).map(tension).sum();
        let adverse: Vec<&CaseAction> = actions.iter().filter(|a| a.class == ActionClass::Variable && tension(a) > 0.0).collect();
        for lead in adverse.iter().map(|a| Some(&a.source)).chain([None]) {
            let factor = |a: &CaseAction| a.psi[if lead == Some(&a.source) { 1 } else { 2 }].clone();
            let level = (permanent + adverse.iter().map(|a| factor(a).0 * tension(a)).sum::<f64>()) / material.fy;
            if level > worst.0 {
                worst = (level, adverse.iter().flat_map(|a| factor(a).1).collect());
            }
        }
    }
    worst
}

/// 🗼 The design points of a tower leg, one per ultimate combination.
pub fn tower_design_points(document: &En1993Snapshot, tower: &TowerLeg) -> Vec<TowerDesignPoint> {
    let axial: Vec<(String, Vec<f64>)> = tower.actions.iter().map(|a| (a.load_case_id.clone(), vec![a.force, 0.0, 0.0])).collect();
    if let Some(frame) = frame_derived_effects(document, &tower.member_id) {
        let forces: Vec<(String, f64)> = tower.actions.iter().map(|a| (a.load_case_id.clone(), a.force)).collect();
        let peak = peak_scalar(&combine_scalar_forces(document, &forces), f64::abs);
        return uls_rows(&frame)
            .into_iter()
            .map(|r| TowerDesignPoint { n: peak.value, my: r.action.my.abs(), mz: r.action.mz.abs(), axial_combination: peak.combination_id.clone(), moment_combination: r.combination_id.clone(), ndps: [peak.ndps.as_slice(), r.ndps.as_slice()].concat() })
            .collect();
    }
    let moments = member_effect_rows(document, &tower.member_id).into_iter().map(|(case, e)| (case, vec![0.0, e[3], e[4]]));
    combine_rows(document, &axial.into_iter().chain(moments).collect::<Vec<_>>())
        .into_iter()
        .filter(|r| r.situation == "uls")
        .map(|r| TowerDesignPoint { n: r.values[0].abs(), my: r.values[1].abs(), mz: r.values[2].abs(), axial_combination: r.combination_id.clone(), moment_combination: r.combination_id, ndps: r.ndps })
        .collect()
}

/// 🗼 The governing design point of a tower leg by the utilisation of its section (EN 1993-1-1 6.2.9).
pub fn tower_design_point(document: &En1993Snapshot, tower: &TowerLeg) -> TowerDesignPoint {
    let params = AnnexParams::for_choice(document.annex);
    let member = document.members.iter().find(|m| m.id == tower.member_id);
    let resolved = member.and_then(|m| Some((find_section(document, &m.section_id)?, find_material(document, &m.material_id)?)));
    let demand = |p: &TowerDesignPoint| resolved.map_or(p.n, |(section, material)| tower_section_eta(section, material, params, p));
    tower_design_points(document, tower)
        .into_iter()
        .fold(None, |best: Option<TowerDesignPoint>, p| if best.as_ref().is_none_or(|b| demand(&p) > demand(b)) { Some(p) } else { best })
        .unwrap_or_else(|| TowerDesignPoint { n: 0.0, my: 0.0, mz: 0.0, axial_combination: "—".into(), moment_combination: "—".into(), ndps: Vec::new() })
}

/// 🗼 The section utilisation of a tower leg at a design point (EN 1993-1-1 6.2.9).
pub fn tower_section_eta(section: &SteelSection, material: &SteelMaterial, params: AnnexParams, point: &TowerDesignPoint) -> f64 {
    let class = part_1_1::section_class_rolled_i(section, material.fy);
    let area = if class == 4 { part_1_1::effective_area_class4(section, material.fy) } else { section.area };
    let m_y = part_1_1::bending_resistance_nm(part_1_1::bending_modulus_y(section, class, material.fy), material.fy, class, params);
    let m_z = part_1_1::bending_resistance_nm(part_1_1::bending_modulus_z(section, class, material.fy), material.fy, class, params);
    part_1_1::section_mn_eta(section, point.n, point.my, point.mz, part_1_1::axial_resistance_n(area, material.fy, params), m_y, m_z, class)
}

/// 📇️ The tables of a document as the editor names them, in English and German; a test of the editor compares them with its field labels.
pub const COLLECTION_NAMES: &[(&str, &str, &str)] = &[
    ("materials", "Materials", "Werkstoffe"),
    ("sections", "Sections", "Querschnitte"),
    ("members", "Members", "Bauteile"),
    ("loadCases", "Load cases", "Lastfälle"),
    ("memberActions", "Member actions", "Bauteilbeanspruchungen"),
    ("joints", "Joints", "Anschlüsse"),
    ("fatigueDetails", "Fatigue details", "Ermüdungsdetails"),
    ("fireExposures", "Fire exposures", "Brandbeanspruchungen"),
    ("coldFormedMembers", "Cold-formed members", "Kaltprofile"),
    ("platedPanels", "Plated panels", "Beulpanels"),
    ("siloShells", "Silo shells", "Siloschalen"),
    ("tensionComponents", "Tension components", "Zugkomponenten"),
    ("bridgeFatigue", "Bridge fatigue", "Brückenermüdung"),
    ("towerLegs", "Tower legs", "Turmstäbe"),
    ("piles", "Piles", "Pfähle"),
    ("craneRunways", "Crane runways", "Kranbahnen"),
    ("storeys", "Storeys", "Geschosse"),
    ("restraints", "Restraints", "Halterungen"),
    ("builtUpMembers", "Built-up members", "Mehrteilige Stäbe"),
    ("weldGroups", "Weld groups", "Schweißnahtgruppen"),
    ("parametricSections", "Parametric sections", "Parametrische Querschnitte"),
    ("hollowJoints", "Hollow section joints", "Hohlprofilknoten"),
    ("jointRows", "Joint bolt rows", "Anschluss-Schraubenreihen"),
    ("frameNodes", "Frame nodes", "Rahmenknoten"),
    ("frameBars", "Frame bars", "Rahmenstäbe"),
    ("placements", "Placements", "Platzierungen"),
    ("jointPlates", "Joint plates", "Anschlussbleche"),
    ("foundationBlocks", "Foundation blocks", "Fundamentblöcke"),
    ("materialDuctility", "Material ductility", "Werkstoffduktilität"),
    ("formingGains", "Forming gains", "Kaltverfestigungen"),
    ("bucklingLengths", "Buckling lengths", "Knicklängen"),
    ("fatigueStresses", "Stress ranges", "Spannungsschwingbreiten"),
    ("frameMemberBases", "Member force bases", "Kraftgrundlagen der Bauteile"),
    ("fastenedJoints", "Fastened joints", "Befestigungsverbindungen"),
    ("frameActions", "Frame actions", "Rahmeneinwirkungen"),
];

/// 📇️ The English and German name of a table.
pub fn collection_name(collection: &str) -> (&'static str, &'static str) {
    COLLECTION_NAMES.iter().find(|(known, ..)| *known == collection).map_or(("Entries", "Einträge"), |(_, en, de)| (*en, *de))
}

fn push_duplicate_ids(report: &mut CheckReport, annex: AnnexChoice, table: &str, ids: &[String], path_for: &dyn Fn(&str) -> String) {
    let (table_en, table_de) = collection_name(table);
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for id in ids {
        *counts.entry(id.clone()).or_insert(0) += 1;
    }
    for (id, count) in counts {
        if count < 2 {
            continue;
        }
        let path = path_for(&id);
        let subject = SubjectRef::new(id.clone(), &path, loc(&format!("Duplicate id: {table_en}"), &format!("Doppelte Id: {table_de}")));
        let options: Vec<String> = ids.iter().filter(|x| x.as_str() != id).cloned().collect();
        let mut builder = CheckResult::assess(
            format!("en1993.integrity.duplicate.{table}.{id}"),
            "EN 1993 integrity",
            ClauseId::new("EN 1993", "§1", "id"),
            subject.clone(),
            loc(&format!("Unique ids: {table_en}"), &format!("Eindeutige Ids: {table_de}")),
        )
        .annex(annex)
        .explanation(loc(
            &format!("The id '{id}' appears {count} times ({table_en}); each entry needs an id of its own."),
            &format!("Die Id '{id}' kommt {count}-mal vor ({table_de}); jeder Eintrag braucht eine eigene Id."),
        ))
        .status(CheckStatus::Fail);
        builder = builder.remedy(Remedy::one_of(
            subject,
            if options.is_empty() { vec![format!("{id}-unique")] } else { options },
            loc(
                &format!("Rename the duplicated '{id}' entry to a free id."),
                &format!("Den doppelten '{id}'-Eintrag auf eine freie Id umbenennen."),
            ),
        ));
        report.push(builder.build());
    }
}

pub(crate) fn push_dangling_ref(report: &mut CheckReport, annex: AnnexChoice, check_id: String, path: String, subject_id: &str, label_en: &str, label_de: &str, current: &str, options: Vec<String>) {
    let subject = SubjectRef::new(subject_id, &path, loc(label_en, label_de));
    let opts = if options.is_empty() { vec![format!("{current}-missing")] } else { options };
    report.push(
        CheckResult::assess(
            check_id,
            "EN 1993 integrity",
            ClauseId::new("EN 1993", "§1", "reference"),
            subject.clone(),
            loc(&format!("Referential integrity — {label_en}"), &format!("Referenzintegrität — {label_de}")),
        )
        .annex(annex)
        .explanation(loc(
            &format!("'{current}' does not reference an existing target; dependent checks for this row must not Pass."),
            &format!("'{current}' verweist auf kein vorhandenes Ziel; abhängige Nachweise für diese Zeile dürfen nicht bestehen."),
        ))
        .status(CheckStatus::Fail)
        .remedy(Remedy::one_of(
            subject,
            opts,
            loc(
                &format!("{label_en}: choose one of the existing entries."),
                &format!("{label_de}: einen der vorhandenen Einträge wählen."),
            ),
        ))
        .build(),
    );
}

pub fn push_referential_integrity(report: &mut CheckReport, document: &En1993Snapshot) {
    let annex = document.annex;
    let material_ids: Vec<String> = document.materials.iter().map(|m| m.id.clone()).collect();
    let section_ids: Vec<String> = document.sections.iter().map(|s| s.id.clone()).collect();
    let member_ids: Vec<String> = document.members.iter().map(|m| m.id.clone()).collect();
    let load_case_ids: Vec<String> = document.load_cases.iter().map(|l| l.id.clone()).collect();
    let action_ids: Vec<String> = document.member_actions.iter().map(|a| a.id.clone()).collect();

    push_duplicate_ids(report, annex, "materials", &material_ids, &|id| format!("materials[id={id}].id"));
    push_duplicate_ids(report, annex, "sections", &section_ids, &|id| format!("sections[id={id}].id"));
    push_duplicate_ids(report, annex, "members", &member_ids, &|id| format!("members[id={id}].id"));
    push_duplicate_ids(report, annex, "loadCases", &load_case_ids, &|id| format!("loadCases[id={id}].id"));
    push_duplicate_ids(report, annex, "memberActions", &action_ids, &|id| format!("memberActions[id={id}].id"));
    push_duplicate_ids(report, annex, "joints", &document.joints.iter().map(|j| j.id.clone()).collect::<Vec<_>>(), &|id| format!("joints[id={id}].id"));
    push_duplicate_ids(report, annex, "fatigueDetails", &document.fatigue_details.iter().map(|f| f.id.clone()).collect::<Vec<_>>(), &|id| format!("fatigueDetails[id={id}].id"));
    push_duplicate_ids(report, annex, "fireExposures", &document.fire_exposures.iter().map(|f| f.id.clone()).collect::<Vec<_>>(), &|id| format!("fireExposures[id={id}].id"));
    push_duplicate_ids(report, annex, "coldFormedMembers", &document.cold_formed_members.iter().map(|c| c.id.clone()).collect::<Vec<_>>(), &|id| format!("coldFormedMembers[id={id}].id"));
    push_duplicate_ids(report, annex, "platedPanels", &document.plated_panels.iter().map(|p| p.id.clone()).collect::<Vec<_>>(), &|id| format!("platedPanels[id={id}].id"));
    push_duplicate_ids(report, annex, "siloShells", &document.silo_shells.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("siloShells[id={id}].id"));
    push_duplicate_ids(report, annex, "tensionComponents", &document.tension_components.iter().map(|t| t.id.clone()).collect::<Vec<_>>(), &|id| format!("tensionComponents[id={id}].id"));
    push_duplicate_ids(report, annex, "bridgeFatigue", &document.bridge_fatigue.iter().map(|b| b.id.clone()).collect::<Vec<_>>(), &|id| format!("bridgeFatigue[id={id}].id"));
    push_duplicate_ids(report, annex, "towerLegs", &document.tower_legs.iter().map(|t| t.id.clone()).collect::<Vec<_>>(), &|id| format!("towerLegs[id={id}].id"));
    push_duplicate_ids(report, annex, "piles", &document.piles.iter().map(|p| p.id.clone()).collect::<Vec<_>>(), &|id| format!("piles[id={id}].id"));
    push_duplicate_ids(report, annex, "craneRunways", &document.crane_runways.iter().map(|c| c.id.clone()).collect::<Vec<_>>(), &|id| format!("craneRunways[id={id}].id"));
    push_duplicate_ids(report, annex, "storeys", &document.storeys.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("storeys[id={id}].id"));
    push_duplicate_ids(report, annex, "restraints", &document.restraints.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("restraints[id={id}].id"));
    push_duplicate_ids(report, annex, "builtUpMembers", &document.built_up_members.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("builtUpMembers[id={id}].id"));
    push_duplicate_ids(report, annex, "weldGroups", &document.weld_groups.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("weldGroups[id={id}].id"));
    push_duplicate_ids(report, annex, "parametricSections", &document.parametric_sections.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("parametricSections[id={id}].id"));
    push_duplicate_ids(report, annex, "hollowJoints", &document.hollow_joints.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("hollowJoints[id={id}].id"));
    push_duplicate_ids(report, annex, "jointRows", &document.joint_rows.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("jointRows[id={id}].id"));
    push_duplicate_ids(report, annex, "frameNodes", &document.frame_nodes.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("frameNodes[id={id}].id"));
    push_duplicate_ids(report, annex, "frameBars", &document.frame_bars.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("frameBars[id={id}].id"));
    push_duplicate_ids(report, annex, "jointPlates", &document.joint_plates.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("jointPlates[id={id}].id"));
    push_duplicate_ids(report, annex, "foundationBlocks", &document.foundation_blocks.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("foundationBlocks[id={id}].id"));
    push_duplicate_ids(report, annex, "materialDuctility", &document.material_ductility.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("materialDuctility[id={id}].id"));
    push_duplicate_ids(report, annex, "formingGains", &document.forming_gains.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("formingGains[id={id}].id"));
    push_duplicate_ids(report, annex, "bucklingLengths", &document.buckling_lengths.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("bucklingLengths[id={id}].id"));
    push_duplicate_ids(report, annex, "fatigueStresses", &document.fatigue_stresses.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("fatigueStresses[id={id}].id"));
    push_duplicate_ids(report, annex, "frameMemberBases", &document.frame_member_bases.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("frameMemberBases[id={id}].id"));
    push_duplicate_ids(report, annex, "fastenedJoints", &document.fastened_joints.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("fastenedJoints[id={id}].id"));
    push_duplicate_ids(report, annex, "frameActions", &document.frame_actions.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("frameActions[id={id}].id"));
    push_duplicate_ids(report, annex, "placements", &document.placements.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("placements[id={id}].id"));

    let designations: Vec<String> = rolled_heb_catalogue().into_iter().map(|s| s.designation).collect();
    for section in &document.sections {
        if !designations.iter().any(|d| d == &section.designation) {
            push_dangling_ref(
                report,
                annex,
                format!("en1993.integrity.sections.{}.designation", section.id),
                format!("sections[id={}].designation", section.id),
                &section.id,
                "Designation of the section",
                "Bezeichnung des Querschnitts",
                &section.designation,
                designations.clone(),
            );
        }
    }

    for member in &document.members {
        if !section_ids.iter().any(|id| id == &member.section_id) {
            push_dangling_ref(report, annex, format!("en1993.integrity.members.{}.sectionId", member.id), format!("members[id={}].sectionId", member.id), &member.id, "Section of the member", "Querschnitt des Bauteils", &member.section_id, section_ids.clone());
        }
        if !material_ids.iter().any(|id| id == &member.material_id) {
            push_dangling_ref(report, annex, format!("en1993.integrity.members.{}.materialId", member.id), format!("members[id={}].materialId", member.id), &member.id, "Material of the member", "Werkstoff des Bauteils", &member.material_id, material_ids.clone());
        }
    }
    let joint_ids: Vec<String> = document.joints.iter().map(|j| j.id.clone()).collect();
    for row in &document.joint_rows {
        if !joint_ids.iter().any(|id| id == &row.joint_id) {
            push_dangling_ref(report, annex, format!("en1993.integrity.jointRows.{}.jointId", row.id), format!("jointRows[id={}].jointId", row.id), &row.id, "Joint of the bolt row", "Anschluss der Schraubenreihe", &row.joint_id, joint_ids.clone());
        }
    }
    for action in &document.member_actions {
        if !member_ids.iter().any(|id| id == &action.member_id) {
            push_dangling_ref(report, annex, format!("en1993.integrity.memberActions.{}.memberId", action.id), format!("memberActions[id={}].memberId", action.id), &action.id, "Member of the action", "Bauteil der Einwirkung", &action.member_id, member_ids.clone());
        }
        if !load_case_ids.iter().any(|id| id == &action.load_case_id) {
            push_dangling_ref(report, annex, format!("en1993.integrity.memberActions.{}.loadCaseId", action.id), format!("memberActions[id={}].loadCaseId", action.id), &action.id, "Load case of the action", "Lastfall der Einwirkung", &action.load_case_id, load_case_ids.clone());
        }
    }
    for joint in &document.joints {
        if !member_ids.iter().any(|id| id == &joint.member_id) {
            push_dangling_ref(report, annex, format!("en1993.integrity.joints.{}.memberId", joint.id), format!("joints[id={}].memberId", joint.id), &joint.id, "Member of the joint", "Bauteil des Anschlusses", &joint.member_id, member_ids.clone());
        }
        for ja in &joint.actions {
            if !load_case_ids.iter().any(|id| id == &ja.load_case_id) {
                push_dangling_ref(report, annex, format!("en1993.integrity.joints.{}.actions.{}.loadCaseId", joint.id, ja.id), format!("joints[id={}].actions[id={}].loadCaseId", joint.id, ja.id), &joint.id, "Load case of the joint action", "Lastfall der Anschlusseinwirkung", &ja.load_case_id, load_case_ids.clone());
            }
        }
    }
    for fat in &document.fatigue_details {
        if !member_ids.iter().any(|id| id == &fat.member_id) {
            push_dangling_ref(report, annex, format!("en1993.integrity.fatigueDetails.{}.memberId", fat.id), format!("fatigueDetails[id={}].memberId", fat.id), &fat.id, "Member of the fatigue detail", "Bauteil des Ermüdungsdetails", &fat.member_id, member_ids.clone());
        }
    }
    for fire in &document.fire_exposures {
        if !member_ids.iter().any(|id| id == &fire.member_id) {
            push_dangling_ref(report, annex, format!("en1993.integrity.fireExposures.{}.memberId", fire.id), format!("fireExposures[id={}].memberId", fire.id), &fire.id, "Member of the fire exposure", "Bauteil der Brandbeanspruchung", &fire.member_id, member_ids.clone());
        }
    }
    for br in &document.bridge_fatigue {
        if !member_ids.iter().any(|id| id == &br.member_id) {
            push_dangling_ref(report, annex, format!("en1993.integrity.bridgeFatigue.{}.memberId", br.id), format!("bridgeFatigue[id={}].memberId", br.id), &br.id, "Member of the bridge fatigue entry", "Bauteil der Brückenermüdung", &br.member_id, member_ids.clone());
        }
    }
    for tower in &document.tower_legs {
        if !member_ids.iter().any(|id| id == &tower.member_id) {
            push_dangling_ref(report, annex, format!("en1993.integrity.towerLegs.{}.memberId", tower.id), format!("towerLegs[id={}].memberId", tower.id), &tower.id, "Member of the tower leg", "Bauteil des Turmstabs", &tower.member_id, member_ids.clone());
        }
        for fa in &tower.actions {
            if !load_case_ids.iter().any(|id| id == &fa.load_case_id) {
                push_dangling_ref(report, annex, format!("en1993.integrity.towerLegs.{}.actions.{}.loadCaseId", tower.id, fa.id), format!("towerLegs[id={}].actions[id={}].loadCaseId", tower.id, fa.id), &tower.id, "Load case of the action on the tower leg", "Lastfall der Einwirkung auf den Turmstab", &fa.load_case_id, load_case_ids.clone());
            }
        }
    }
    for pile in &document.piles {
        if !section_ids.iter().any(|id| id == &pile.section_id) {
            push_dangling_ref(report, annex, format!("en1993.integrity.piles.{}.sectionId", pile.id), format!("piles[id={}].sectionId", pile.id), &pile.id, "Section of the pile", "Querschnitt des Pfahls", &pile.section_id, section_ids.clone());
        }
        if !material_ids.iter().any(|id| id == &pile.material_id) {
            push_dangling_ref(report, annex, format!("en1993.integrity.piles.{}.materialId", pile.id), format!("piles[id={}].materialId", pile.id), &pile.id, "Material of the pile", "Werkstoff des Pfahls", &pile.material_id, material_ids.clone());
        }
        for fa in &pile.actions {
            if !load_case_ids.iter().any(|id| id == &fa.load_case_id) {
                push_dangling_ref(report, annex, format!("en1993.integrity.piles.{}.actions.{}.loadCaseId", pile.id, fa.id), format!("piles[id={}].actions[id={}].loadCaseId", pile.id, fa.id), &pile.id, "Load case of the action on the pile", "Lastfall der Einwirkung auf den Pfahl", &fa.load_case_id, load_case_ids.clone());
            }
        }
    }
    for crane in &document.crane_runways {
        if !member_ids.iter().any(|id| id == &crane.member_id) {
            push_dangling_ref(report, annex, format!("en1993.integrity.craneRunways.{}.memberId", crane.id), format!("craneRunways[id={}].memberId", crane.id), &crane.id, "Member of the crane runway", "Bauteil der Kranbahn", &crane.member_id, member_ids.clone());
        }
        for fa in &crane.actions {
            if !load_case_ids.iter().any(|id| id == &fa.load_case_id) {
                push_dangling_ref(report, annex, format!("en1993.integrity.craneRunways.{}.actions.{}.loadCaseId", crane.id, fa.id), format!("craneRunways[id={}].actions[id={}].loadCaseId", crane.id, fa.id), &crane.id, "Load case of the action on the crane runway", "Lastfall der Einwirkung auf die Kranbahn", &fa.load_case_id, load_case_ids.clone());
            }
        }
    }
    for storey in &document.storeys {
        if !member_ids.iter().any(|id| id == &storey.member_id) {
            push_dangling_ref(report, annex, format!("en1993.integrity.storeys.{}.memberId", storey.id), format!("storeys[id={}].memberId", storey.id), &storey.id, "Member of the storey", "Bauteil des Geschosses", &storey.member_id, member_ids.clone());
        }
    }
    for row in &document.restraints {
        if !member_ids.iter().any(|id| id == &row.member_id) {
            push_dangling_ref(report, annex, format!("en1993.integrity.restraints.{}.memberId", row.id), format!("restraints[id={}].memberId", row.id), &row.id, "Member of the restraint", "Bauteil der Halterung", &row.member_id, member_ids.clone());
        }
    }
    for row in &document.built_up_members {
        if !member_ids.iter().any(|id| id == &row.member_id) {
            push_dangling_ref(report, annex, format!("en1993.integrity.builtUpMembers.{}.memberId", row.id), format!("builtUpMembers[id={}].memberId", row.id), &row.id, "Member of the built-up member", "Bauteil des mehrteiligen Stabs", &row.member_id, member_ids.clone());
        }
    }
    for row in &document.weld_groups {
        if !member_ids.iter().any(|id| id == &row.member_id) {
            push_dangling_ref(report, annex, format!("en1993.integrity.weldGroups.{}.memberId", row.id), format!("weldGroups[id={}].memberId", row.id), &row.id, "Member of the weld group", "Bauteil der Schweißnahtgruppe", &row.member_id, member_ids.clone());
        }
    }
    for row in &document.hollow_joints {
        if !member_ids.iter().any(|id| id == &row.member_id) {
            push_dangling_ref(report, annex, format!("en1993.integrity.hollowJoints.{}.memberId", row.id), format!("hollowJoints[id={}].memberId", row.id), &row.id, "Member of the hollow section joint", "Bauteil des Hohlprofilknotens", &row.member_id, member_ids.clone());
        }
    }
    for row in &document.frame_bars {
        if !member_ids.iter().any(|id| id == &row.member_id) {
            push_dangling_ref(report, annex, format!("en1993.integrity.frameBars.{}.memberId", row.id), format!("frameBars[id={}].memberId", row.id), &row.id, "Member of the frame bar", "Bauteil des Rahmenstabs", &row.member_id, member_ids.clone());
        }
    }
    for cf in &document.cold_formed_members {
        for fa in &cf.actions {
            if !load_case_ids.iter().any(|id| id == &fa.load_case_id) {
                push_dangling_ref(report, annex, format!("en1993.integrity.coldFormedMembers.{}.actions.{}.loadCaseId", cf.id, fa.id), format!("coldFormedMembers[id={}].actions[id={}].loadCaseId", cf.id, fa.id), &cf.id, "Load case of the action on the cold-formed member", "Lastfall der Einwirkung auf das Kaltprofil", &fa.load_case_id, load_case_ids.clone());
            }
        }
    }
    for pp in &document.plated_panels {
        for fa in &pp.actions {
            if !load_case_ids.iter().any(|id| id == &fa.load_case_id) {
                push_dangling_ref(report, annex, format!("en1993.integrity.platedPanels.{}.actions.{}.loadCaseId", pp.id, fa.id), format!("platedPanels[id={}].actions[id={}].loadCaseId", pp.id, fa.id), &pp.id, "Load case of the action on the plated panel", "Lastfall der Einwirkung auf das Beulpanel", &fa.load_case_id, load_case_ids.clone());
            }
        }
    }
    for ten in &document.tension_components {
        for fa in &ten.actions {
            if !load_case_ids.iter().any(|id| id == &fa.load_case_id) {
                push_dangling_ref(report, annex, format!("en1993.integrity.tensionComponents.{}.actions.{}.loadCaseId", ten.id, fa.id), format!("tensionComponents[id={}].actions[id={}].loadCaseId", ten.id, fa.id), &ten.id, "Load case of the action on the tension component", "Lastfall der Einwirkung auf die Zugkomponente", &fa.load_case_id, load_case_ids.clone());
            }
        }
    }
}
//#endregion 🔖️ComplianceHelpers
