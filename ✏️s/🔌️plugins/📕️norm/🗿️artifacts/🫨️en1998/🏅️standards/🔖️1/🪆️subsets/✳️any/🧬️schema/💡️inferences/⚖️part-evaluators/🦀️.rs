//! ⚖️ Part evaluators of the EN 1998 inference: the integrity checks and the bridge, assessment, silo, foundation and tower evaluations. See [`super`].

use super::*;
use semio_s_artifact_norm_en1998_model::{En1998Foundation, En1998RetainingWall, En1998Slope, En1998System, En1998TieBeam, EnSpectrumType};
use semio_s_artifact_norm_en1998_schema::building_effects::{self, GroundMotion};
use semio_s_artifact_norm_en1998_schema::lateral_effects::LateralEffects;
use semio_s_plugin_norm_compliance::{record_ndp_reads, CheckStatus};
use semio_s_artifact_norm_en1998_schema::inputs::names;
use semio_s_plugin_norm_mechanics::geotechnics::earth_pressure::{thrust, Acceleration, Interface, Side, Water, WESTERGAARD_ARM};

fn push_duplicate_ids(report: &mut CheckReport, annex: AnnexChoice, table: &str, ids: &[String], path_for: &dyn Fn(&str) -> String) {
    let LocalizedCopy { en, de } = names::row(table);
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for id in ids {
        *counts.entry(id.clone()).or_insert(0) += 1;
    }
    for (id, count) in counts {
        if count < 2 {
            continue;
        }
        let path = path_for(&id);
        let subject = SubjectRef::new(id.clone(), &path, lc(&format!("Duplicate {en} id"), &format!("Doppelte Id ({de})")));
        let options: Vec<String> = ids.iter().filter(|x| x.as_str() != id).cloned().collect();
        let free = if options.is_empty() { vec![format!("{id}-unique")] } else { options };
        report.push(
            CheckResult::assess(
                format!("en1998.integrity.duplicate.{table}.{id}"),
                "EN 1998 integrity",
                ClauseId::new("EN 1998", "§2", "id"),
                subject.clone(),
                lc(&format!("Unique {en} id"), &format!("Eindeutige Id ({de})")),
            )
            .annex(annex)
            .explanation(lc(
                &format!("The {en} id '{id}' appears {count} times; each id must be unique."),
                &format!("Die Id '{id}' ({de}) kommt {count}-mal vor; jede Id muss eindeutig sein."),
            ))
            .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
            .remedy(Remedy::one_of(
                subject,
                free,
                lc(
                    &format!("Rename the duplicated '{id}' entry to a free id."),
                    &format!("Den doppelten '{id}'-Eintrag auf eine freie Id umbenennen."),
                ),
            ))
            .build(),
        );
    }
}

fn push_dangling_reference(report: &mut CheckReport, annex: AnnexChoice, table: &str, id: &str, field: &str, target: &str, options: Vec<String>) {
    let path = format!("{table}[id={id}].{field}");
    let (name, row, target) = (names::field(&path), names::row(table), names::row(target));
    let subject = SubjectRef::new(id.to_owned(), &path, lc(&format!("{} {id}", row.en), &format!("{} {id}", row.de)));
    report.push(
        CheckResult::assess(format!("en1998.integrity.reference.{table}.{id}.{field}"), "EN 1998 integrity", ClauseId::new("EN 1998", "§2", "reference"), subject.clone(), lc(&format!("Existing {}", target.en), &format!("Vorhandenes Ziel ({})", target.de)))
            .annex(annex)
            .explanation(lc(&format!("{} names no existing {}.", name.en, target.en), &format!("{} nennt kein vorhandenes Ziel ({}).", name.de, target.de)))
            .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
            .remedy(Remedy::one_of(subject, options, lc(&format!("Choose an existing {} for the entry {}.", target.en, name.en), &format!("Für den Eintrag {} ein vorhandenes Ziel ({}) wählen.", name.de, target.de))))
            .build(),
    );
}

fn push_bridge_references(report: &mut CheckReport, document: &En1998Snapshot, annex: AnnexChoice) {
    let bridges: Vec<String> = document.bridges.iter().map(|b| b.id.clone()).collect();
    for p in document.piers.iter().filter(|p| !bridges.contains(&p.bridge_id)) {
        push_dangling_reference(report, annex, "piers", &p.id, "bridgeId", "bridges", bridges.clone());
    }
    for k in &document.bearings {
        if !bridges.contains(&k.bridge_id) {
            push_dangling_reference(report, annex, "bearings", &k.id, "bridgeId", "bridges", bridges.clone());
        } else if !k.pier_id.is_empty() && !document.piers.iter().any(|p| p.id == k.pier_id && p.bridge_id == k.bridge_id) {
            let options = document.piers.iter().filter(|p| p.bridge_id == k.bridge_id).map(|p| p.id.clone()).chain([String::new()]).collect();
            push_dangling_reference(report, annex, "bearings", &k.id, "pierId", "piers", options);
        }
    }
}

fn push_isolation_references(report: &mut CheckReport, document: &En1998Snapshot, annex: AnnexChoice) {
    let bridges: Vec<String> = document.bridges.iter().map(|b| b.id.clone()).collect();
    let buildings: Vec<String> = document.buildings.iter().map(|b| b.id.clone()).collect();
    let or_missing = |options: Vec<String>, id: &str| if options.is_empty() { vec![format!("{id}-missing")] } else { options };
    for system in &document.isolation_systems {
        let (bridge_named, building_named) = (!system.bridge_id.is_empty(), !system.building_id.is_empty());
        if bridge_named && building_named {
            push_dangling_reference(report, annex, "isolationSystems", &system.id, "buildingId", "empty building (a system isolates a bridge or a building, not both)", vec![String::new()]);
        } else if bridge_named && !bridges.contains(&system.bridge_id) {
            push_dangling_reference(report, annex, "isolationSystems", &system.id, "bridgeId", "bridges", or_missing(bridges.clone(), &system.bridge_id));
        } else if building_named && !buildings.contains(&system.building_id) {
            push_dangling_reference(report, annex, "isolationSystems", &system.id, "buildingId", "buildings", or_missing(buildings.clone(), &system.building_id));
        } else if !bridge_named && !building_named {
            push_dangling_reference(report, annex, "isolationSystems", &system.id, "bridgeId", "bridge or building", or_missing(bridges.iter().chain(&buildings).cloned().collect(), &system.id));
        }
    }
    for base in &document.pier_bases {
        if !bridges.contains(&base.bridge_id) {
            push_dangling_reference(report, annex, "pierBases", &base.id, "bridgeId", "bridges", or_missing(bridges.clone(), &base.bridge_id));
        }
    }
}

fn push_horizontal_references(report: &mut CheckReport, document: &En1998Snapshot, annex: AnnexChoice) {
    let buildings: Vec<String> = document.buildings.iter().map(|b| b.id.clone()).collect();
    for d in &document.diaphragms {
        match document.buildings.iter().find(|b| b.id == d.building_id) {
            None => push_dangling_reference(report, annex, "diaphragms", &d.id, "buildingId", "buildings", buildings.clone()),
            Some(b) if !b.storeys.iter().any(|s| s.id == d.storey_id) => push_dangling_reference(report, annex, "diaphragms", &d.id, "storeyId", "storeys", b.storeys.iter().map(|s| s.id.clone()).collect()),
            Some(_) => {}
        }
    }
    for a in document.accelerograms.iter().filter(|a| !buildings.contains(&a.building_id)) {
        push_dangling_reference(report, annex, "accelerograms", &a.id, "buildingId", "buildings", buildings.clone());
    }
}

fn push_joint_references(report: &mut CheckReport, document: &En1998Snapshot, annex: AnnexChoice) {
    let buildings: Vec<String> = document.buildings.iter().map(|b| b.id.clone()).collect();
    for j in &document.joints {
        let Some(b) = document.buildings.iter().find(|b| b.id == j.building_id) else {
            push_dangling_reference(report, annex, "joints", &j.id, "buildingId", "buildings", buildings.clone());
            continue;
        };
        if !b.storeys.iter().any(|s| s.id == j.storey_id) {
            push_dangling_reference(report, annex, "joints", &j.id, "storeyId", "storeys", b.storeys.iter().map(|s| s.id.clone()).collect());
        }
        for (field, id, role) in [("columnId", &j.column_id, semio_s_artifact_norm_en1998_model::MemberKind::Column), ("beamId", &j.beam_id, semio_s_artifact_norm_en1998_model::MemberKind::Beam)] {
            if !b.members.iter().any(|m| &m.id == id && m.role == role) {
                push_dangling_reference(report, annex, "joints", &j.id, field, "members", b.members.iter().filter(|m| m.role == role).map(|m| m.id.clone()).collect());
            }
        }
    }
}

/// 🔗 Reports every critical region of an unknown building or member and every soil layer of an unknown foundation: such a row would drop out of all checks without a word.
fn push_owned_references(report: &mut CheckReport, document: &En1998Snapshot, annex: AnnexChoice) {
    let buildings: Vec<String> = document.buildings.iter().map(|b| b.id.clone()).collect();
    for r in &document.critical_regions {
        match document.buildings.iter().find(|b| b.id == r.building_id) {
            None => push_dangling_reference(report, annex, "criticalRegions", &r.id, "buildingId", "buildings", buildings.clone()),
            Some(b) if !b.members.iter().any(|m| m.id == r.member_id) => push_dangling_reference(report, annex, "criticalRegions", &r.id, "memberId", "members", b.members.iter().map(|m| m.id.clone()).collect()),
            Some(_) => {}
        }
    }
    let foundations: Vec<String> = document.foundations.iter().map(|f| f.id.clone()).collect();
    for l in document.soil_layers.iter().filter(|l| !l.foundation_id.is_empty() && !foundations.contains(&l.foundation_id)) {
        push_dangling_reference(report, annex, "soilLayers", &l.id, "foundationId", "foundations", foundations.clone());
    }
}

/// 🚦 Reports every variable action whose category does not belong to its structure: ψ₂ of buildings (EN 1990 Table A1.1) and ψ₂,₁ of bridge traffic (EN 1998-2 4.1.2) are different tables.
fn push_load_categories(report: &mut CheckReport, document: &En1998Snapshot, annex: AnnexChoice) {
    use semio_s_artifact_norm_en1998_model::ImposedCategory;
    let storeys = document.buildings.iter().flat_map(|b| b.storeys.iter().flat_map(move |s| s.variables.iter().map(move |v| (format!("{}.storeys[id={}].variables[id={}].category", id_sel("buildings", &b.id), s.id, v.id), v.id.as_str(), v.category, false))));
    let bridges = document.bridges.iter().flat_map(|b| b.variables.iter().map(move |v| (format!("{}.variables[id={}].category", id_sel("bridges", &b.id), v.id), v.id.as_str(), v.category, true)));
    let towers = document.towers.iter().flat_map(|t| t.variables.iter().map(move |v| (format!("{}.variables[id={}].category", id_sel("towers", &t.id), v.id), v.id.as_str(), v.category, false)));
    let silos = document.silos.iter().map(|s| (format!("{}.contentCategory", id_sel("silos", &s.id)), s.id.as_str(), s.content_category, false));
    let rows: Vec<(String, &str, ImposedCategory, bool)> = storeys.chain(bridges).chain(towers).chain(silos).filter(|(_, _, category, is_bridge)| part_1::is_bridge_traffic(*category) != *is_bridge).collect();
    let contents = document.silos.iter().filter(|s| !part_1::is_bridge_traffic(s.content_category) && s.content_category != semio_s_artifact_norm_en1998_model::ImposedCategory::E).map(|s| (format!("{}.contentCategory", id_sel("silos", &s.id)), s.id.as_str()));
    for (path, id) in contents {
        let subject = SubjectRef::new(id.to_owned(), &path, lc(id, id));
        let instruction = lc("Choose category E (storage): the content of a silo is stored goods, and every other category takes too small a share of its mass.", "Kategorie E (Lager) wählen: der Inhalt eines Silos ist Lagergut, jede andere Kategorie setzt einen zu kleinen Anteil seiner Masse an.");
        report.push(
            CheckResult::assess(format!("en1998.integrity.category.{path}"), "EN 1998 integrity", ClauseId::new("EN 1998-1", "1", "3.2.4"), subject.clone(), lc("Category of the variable action fits the structure", "Kategorie der veränderlichen Einwirkung passt zum Bauwerk"))
                .annex(annex)
                .explanation(instruction.clone())
                .status(CheckStatus::Fail)
                .remedy(Remedy::one_of(subject, vec!["e".to_owned()], instruction))
                .build(),
        );
    }
    for (path, id, _, is_bridge) in rows {
        let (options, instruction) = if is_bridge {
            (["trafficNormal", "trafficRoadSevere", "trafficRail"].as_slice(), lc("Choose the traffic category of the bridge: the building categories give no ψ₂,₁.", "Verkehrskategorie der Brücke wählen: die Gebäudekategorien liefern kein ψ₂,₁."))
        } else {
            (["a", "b", "c", "d", "e", "f", "g", "h", "snow", "wind"].as_slice(), lc("Choose a category of EN 1990 Table A1.1: the traffic categories apply to bridges only.", "Kategorie nach EN 1990 Tabelle A1.1 wählen: die Verkehrskategorien gelten nur für Brücken."))
        };
        let subject = SubjectRef::new(id.to_owned(), &path, lc(id, id));
        report.push(
            CheckResult::assess(format!("en1998.integrity.category.{path}"), "EN 1998 integrity", if is_bridge { ClauseId::new("EN 1998-2", "2", "4.1.2") } else { ClauseId::new("EN 1998-1", "1", "3.2.4") }, subject.clone(), lc("Category of the variable action fits the structure", "Kategorie der veränderlichen Einwirkung passt zum Bauwerk"))
                .annex(annex)
                .explanation(instruction.clone())
                .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
                .remedy(Remedy::one_of(subject, options.iter().map(|option| (*option).to_owned()).collect(), instruction))
                .build(),
        );
    }
}

pub(super) fn push_referential_integrity(report: &mut CheckReport, document: &En1998Snapshot, annex: AnnexChoice) {
    semio_s_artifact_norm_en1998_schema::inputs::bounds::out_of_bounds(document, annex).into_iter().for_each(|check| report.push(check));
    semio_s_artifact_norm_en1998_schema::inputs::bounds::contradictions(document, annex).into_iter().for_each(|check| report.push(check));
    push_duplicate_ids(report, annex, "buildings", &document.buildings.iter().map(|b| b.id.clone()).collect::<Vec<_>>(), &|id| format!("buildings[id={id}].id"));
    push_duplicate_ids(report, annex, "bridges", &document.bridges.iter().map(|b| b.id.clone()).collect::<Vec<_>>(), &|id| format!("bridges[id={id}].id"));
    push_duplicate_ids(report, annex, "assessments", &document.assessments.iter().map(|a| a.id.clone()).collect::<Vec<_>>(), &|id| format!("assessments[id={id}].id"));
    push_duplicate_ids(report, annex, "silos", &document.silos.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("silos[id={id}].id"));
    push_duplicate_ids(report, annex, "tanks", &document.tanks.iter().map(|t| t.id.clone()).collect::<Vec<_>>(), &|id| format!("tanks[id={id}].id"));
    push_duplicate_ids(report, annex, "tankShellAssessments", &document.tank_shell_assessments.iter().map(|a| a.id.clone()).collect::<Vec<_>>(), &|id| format!("tankShellAssessments[id={id}].id"));
    for assessment in &document.tank_shell_assessments { if !document.tanks.iter().any(|tank| tank.id == assessment.tank_id) { push_dangling_reference(report, annex, "tankShellAssessments", &assessment.id, "tankId", "tanks", document.tanks.iter().map(|tank| tank.id.clone()).collect()); } }
    push_duplicate_ids(report, annex, "foundations", &document.foundations.iter().map(|f| f.id.clone()).collect::<Vec<_>>(), &|id| format!("foundations[id={id}].id"));
    push_duplicate_ids(report, annex, "retainingWalls", &document.retaining_walls.iter().map(|w| w.id.clone()).collect::<Vec<_>>(), &|id| format!("retainingWalls[id={id}].id"));
    push_duplicate_ids(report, annex, "towers", &document.towers.iter().map(|t| t.id.clone()).collect::<Vec<_>>(), &|id| format!("towers[id={id}].id"));
    push_duplicate_ids(report, annex, "soilLayers", &document.soil_layers.iter().map(|l| l.id.clone()).collect::<Vec<_>>(), &|id| format!("soilLayers[id={id}].id"));
    push_duplicate_ids(report, annex, "diaphragms", &document.diaphragms.iter().map(|l| l.id.clone()).collect::<Vec<_>>(), &|id| format!("diaphragms[id={id}].id"));
    push_duplicate_ids(report, annex, "accelerograms", &document.accelerograms.iter().map(|l| l.id.clone()).collect::<Vec<_>>(), &|id| format!("accelerograms[id={id}].id"));
    push_duplicate_ids(report, annex, "piers", &document.piers.iter().map(|l| l.id.clone()).collect::<Vec<_>>(), &|id| format!("piers[id={id}].id"));
    push_duplicate_ids(report, annex, "bearings", &document.bearings.iter().map(|l| l.id.clone()).collect::<Vec<_>>(), &|id| format!("bearings[id={id}].id"));
    push_duplicate_ids(report, annex, "joints", &document.joints.iter().map(|l| l.id.clone()).collect::<Vec<_>>(), &|id| format!("joints[id={id}].id"));
    push_duplicate_ids(report, annex, "tieBeams", &document.tie_beams.iter().map(|l| l.id.clone()).collect::<Vec<_>>(), &|id| format!("tie_beams[id={id}].id"));
    push_duplicate_ids(report, annex, "slopes", &document.slopes.iter().map(|l| l.id.clone()).collect::<Vec<_>>(), &|id| format!("slopes[id={id}].id"));
    push_duplicate_ids(report, annex, "placements", &document.placements.iter().map(|t| t.id.clone()).collect::<Vec<_>>(), &|id| format!("placements[id={id}].id"));
    push_duplicate_ids(report, annex, "isolationSystems", &document.isolation_systems.iter().map(|l| l.id.clone()).collect::<Vec<_>>(), &|id| format!("isolationSystems[id={id}].id"));
    push_duplicate_ids(report, annex, "pierBases", &document.pier_bases.iter().map(|l| l.id.clone()).collect::<Vec<_>>(), &|id| format!("pierBases[id={id}].id"));
    push_isolation_references(report, document, annex);
    push_horizontal_references(report, document, annex);
    push_bridge_references(report, document, annex);
    push_joint_references(report, document, annex);
    push_load_categories(report, document, annex);
    push_owned_references(report, document, annex);

    for building in &document.buildings {
        let bid = &building.id;
        push_duplicate_ids(report, annex, "systems", &building.systems.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("buildings[id={bid}].systems[id={id}].id"));
        push_duplicate_ids(report, annex, "storeys", &building.storeys.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("buildings[id={bid}].storeys[id={id}].id"));
        push_duplicate_ids(report, annex, "members", &building.members.iter().map(|m| m.id.clone()).collect::<Vec<_>>(), &|id| format!("buildings[id={bid}].members[id={id}].id"));
        for member in building.members.iter().filter(|m| !m.wall_storey_id.is_empty() && !building.storeys.iter().any(|s| s.id == m.wall_storey_id)) {
            push_dangling_reference(report, annex, &format!("buildings[id={bid}].members"), &member.id, "wallStoreyId", "storeys", building.storeys.iter().map(|s| s.id.clone()).chain([String::new()]).collect());
        }
        for storey in &building.storeys {
            let sid = &storey.id;
            push_duplicate_ids(report, annex, "variables", &storey.variables.iter().map(|v| v.id.clone()).collect::<Vec<_>>(), &|id| format!("buildings[id={bid}].storeys[id={sid}].variables[id={id}].id"));
        }
    }
    for bridge in &document.bridges {
        let brid = &bridge.id;
        push_duplicate_ids(report, annex, "variables", &bridge.variables.iter().map(|v| v.id.clone()).collect::<Vec<_>>(), &|id| format!("bridges[id={brid}].variables[id={id}].id"));
    }
    for tower in &document.towers {
        let tid = &tower.id;
        push_duplicate_ids(report, annex, "variables", &tower.variables.iter().map(|v| v.id.clone()).collect::<Vec<_>>(), &|id| format!("towers[id={tid}].variables[id={id}].id"));
    }
}

/// 🧼️ Starts a row with an empty NDP read log: reads a previous row did not cite must not leak into the first check of this one, so a row yields the same checks alone (as a unit) and inside the whole report.
pub(super) fn isolate() {
    semio_s_plugin_norm_compliance::drain_ndp_reads();
}

pub(super) fn evaluate_bridges(report: &mut CheckReport, document: &En1998Snapshot, annex_params: &AnnexParams, gamma_i: f64, a_g: f64, s: f64, tb: f64, tc: f64, td: f64, scope: Scope<'_>) {
    let annex = annex_params.choice();
    if document.bridges.is_empty() && scope.part("bridges-na") {
        report.push(CheckResult::assess("en1998.2.na", "DIN EN 1998-2", ClauseId::new("EN 1998-2", "2", "5"), SubjectRef::whole(lc("Bridges", "Brücken")), lc("Bridge seismic checks", "Brücken-Erdbebennachweise")).not_applicable(lc("No bridges in the subject.", "Keine Brücken im Gegenstand.")).annex(annex).build());
        return;
    }
    for (_, bridge) in document.bridges.iter().enumerate().filter(|(index, _)| scope.admits("bridges", *index)).inspect(|_| isolate()) {
        let gamma_i = part_2::bridge_gamma_i(bridge.importance_class);
        let q_isol = part_2::design_behaviour_factor(bridge.period_ratio);
        let (mass, mass_ndps) = record_ndp_reads(|| part_2::seismic_mass_kg(bridge.permanent_gk_n, &bridge.variables));
        let mut ground = Ground { a_g, s, tb, tc, td, gamma_i, ndps: [action_ndps(annex_params, || part_2::bridge_gamma_i(bridge.importance_class)), mass_ndps].concat() };
        let (analysis, analysis_ndps) = record_ndp_reads(|| bridge_analysis(document, bridge, &ground, q_isol, mass, annex));
        ground.ndps.extend(analysis_ndps);
        check_bridge_action(report, annex, bridge, a_g);
        check_bridge_vertical(report, annex, bridge, a_g);
        let t1 = analysis.as_ref().and_then(|a| a.longitudinal.as_ref()).and_then(|r| r.periods_s.first().copied()).unwrap_or_else(|| bridge.fundamental_period_s.max(0.05));
        {
            let path = id_sel("bridges", &bridge.id);
            let pr = CheckResult::assess(
                format!("en1998.2.{}.periodRatio", bridge.id),
                "DIN EN 1998-2",
                ClauseId::new("EN 1998-2", "2", "7.1"),
                SubjectRef::new(&bridge.id, format!("{path}.periodRatio"), lc(&bridge.id, &bridge.id)),
                lc("Isolation period ratio T_isol/T_fixed", "Isolations-Periodenverhältnis T_isol/T_fixed"),
            )
            .informative(q_dim(bridge.period_ratio))
            .annex(annex)
            .explanation(lc(
                &format!("Period ratio {:.3}, from which the behaviour factor q_isol={q_isol:.3} follows", bridge.period_ratio),
                &format!("Periodenverhältnis {}, aus dem der Verhaltensbeiwert q_isol={} folgt", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", bridge.period_ratio)), semio_s_plugin_norm_compliance::german_number(format_args!("{q_isol:.3}"))),
            ));
            report.push(open(pr, &[Need::new(&bridge.id, &path, "periodRatio", "isolation period ratio", "Isolations-Periodenverhältnis", bridge.period_ratio)]).build());
        }
        let s_e = part_1::elastic_response_spectrum(a_g, s, tb, tc, td, t1);
        let s_d = part_1::design_spectrum_at(a_g, gamma_i, s, tb, tc, td, q_isol, t1);
        let v = part_1::base_shear_n(s_d, mass, 1.0);
        let (d_e, offset) = (part_2::bearing_displacement_m(s_e * gamma_i, t1), bridge.bearing_offset_displacement_m.abs());
        let d_ed = d_e + offset;
        let path = id_sel("bridges", &bridge.id);
        let mut c = CheckResult::assess(format!("en1998.2.{}.totalShear", bridge.id), "DIN EN 1998-2", ClauseId::new("EN 1998-2", "2", "5.3"), SubjectRef::new(&bridge.id, format!("{path}.vRdN"), lc(&bridge.id, &bridge.id)), lc("Bridge base shear", "Brücken-Querkraft")).utilization(q_force(v), floor_limit(q_force(bridge.v_rd_n))).annex(annex).ndps(&ground.ndps).explanation(with_soil_factor_note(lc(
                &format!("T={t1:.3}s, period ratio {:.2}, q_isol={q_isol:.2}, mass={mass:.0} kg, Ved={v:.0} N, Vrd={:.0} N", bridge.period_ratio, bridge.v_rd_n),
                &format!("T={}s, Periodenverhältnis {}, q_isol={}, Masse={mass:.0} kg, V_Ed={v:.0} N, V_Rd={:.0} N", semio_s_plugin_norm_compliance::german_number(format_args!("{t1:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", bridge.period_ratio)), semio_s_plugin_norm_compliance::german_number(format_args!("{q_isol:.2}")), bridge.v_rd_n),
            ), &ground.ndps));
        if v > bridge.v_rd_n {
            c = c.remedy(Remedy::at_least(SubjectRef::new(&bridge.id, format!("{path}.vRdN"), lc("V_Rd", "V_Rd")), q_force(bridge.v_rd_n), q_force(v), lc(&format!("Increase bridge V_Rd to at least {v:.0} N."), &format!("Brücken-V_Rd auf mindestens {v:.0} N erhöhen."))));
        }
        let mut needs = vec![Need::new(&bridge.id, &path, "permanentGkN", "permanent load of the bridge", "ständige Last der Brücke", bridge.permanent_gk_n)];
        if analysis.is_none() {
            needs.push(Need::new(&bridge.id, &path, "fundamentalPeriodS", "fundamental period of the bridge (or pier rows)", "Grundperiode der Brücke (oder Pfeilerzeilen)", bridge.fundamental_period_s));
        }
        report.push(require(c, &needs).build());
        if let Some(rows) = &analysis {
            check_bridge_rows(report, annex, document, bridge, rows, &ground);
            check_bridge_piers(report, annex, document, bridge, rows, &ground);
            continue;
        }
        let mut b = CheckResult::assess(format!("en1998.2.{}.bearing", bridge.id), "DIN EN 1998-2", ClauseId::new("EN 1998-2", "2", "7.5"), SubjectRef::new(&bridge.id, format!("{path}.bearingDRdM"), lc(&bridge.id, &bridge.id)), lc("Bearing displacement", "Lagerverschiebung")).utilization(q_len(d_ed), floor_limit(q_len(bridge.bearing_d_rd_m))).annex(annex).ndps(&ground.ndps).explanation(lc(&format!("d_Ed = d_E + d_G + 0.5 d_T = {d_e:.4} + {offset:.4} = {d_ed:.4} m, d_Rd = {:.4} m", bridge.bearing_d_rd_m), &format!("d_Ed = d_E + d_G + 0,5 d_T = {} + {} = {} m, d_Rd = {} m", semio_s_plugin_norm_compliance::german_number(format_args!("{d_e:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{offset:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{d_ed:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", bridge.bearing_d_rd_m)))));
        if d_ed > bridge.bearing_d_rd_m {
            b = b.remedy(Remedy::at_least(SubjectRef::new(&bridge.id, format!("{path}.bearingDRdM"), lc("d_Rd", "d_Rd")), q_len(bridge.bearing_d_rd_m), q_len(d_ed), lc("Increase bearing displacement capacity.", "Lagerverschiebungskapazität erhöhen.")));
        }
        report.push(b.build());
        check_pier(report, annex, bridge);
    }
}

/// ↕️ States the vertical seismic action on the deck, which no other check of the bridge takes into account: its share of the weight on the vertical spectrum at the entered period, or on the plateau without one. The row never passes, because the bearings, a prestressed deck and the links need a check of their own (EN 1998-2 4.1.7).
fn check_bridge_vertical(report: &mut CheckReport, annex: AnnexChoice, bridge: &semio_s_artifact_norm_en1998_model::En1998Bridge, a_g: f64) {
    if a_g <= 0.0 {
        return;
    }
    const PLATEAU_PERIOD_S: f64 = 0.10;
    const RATIO: &str = "ndp.en1998.en2.spectrum.vertical-ratio";
    let period = if bridge.vertical_period_s > 0.0 { bridge.vertical_period_s } else { PLATEAU_PERIOD_S };
    let share = part_2::bridge_vertical_spectrum(part_2::bridge_gamma_i(bridge.importance_class) * a_g, semio_s_plugin_norm_compliance::ndp_number(RATIO, annex), period) / 9.81;
    let subject = SubjectRef::new(&bridge.id, format!("{}.verticalPeriodS", id_sel("bridges", &bridge.id)), lc(&bridge.id, &bridge.id));
    let (basis_en, basis_de) = if bridge.vertical_period_s > 0.0 { (format!("at T_v = {period:.3} s"), format!("bei T_v = {} s", semio_s_plugin_norm_compliance::german_number(format_args!("{period:.3}")))) } else { ("on the plateau, because no vertical period is entered".to_owned(), "auf dem Plateau, weil keine vertikale Periode eingegeben ist".to_owned()) };
    report.push(
        CheckResult::assess(format!("en1998.2.{}.vertical", bridge.id), "DIN EN 1998-2", ClauseId::new("EN 1998-2", "2", "4.1.7"), subject.clone(), lc("Vertical seismic action on the deck (not checked)", "Vertikale Erdbebeneinwirkung auf den Überbau (nicht nachgewiesen)"))
            .informative(q_dim(share))
            .status(CheckStatus::UnverifiedBasis)
            .annex(annex)
            .ndp(RATIO)
            .explanation(lc(
                &format!("The vertical action relieves or loads the deck by {:.0} % of its weight {basis_en}. No other check of this bridge includes it: uplift and pressure of the bearings, a prestressed deck and the links have to be checked separately.", share * 100.0),
                &format!("Die vertikale Einwirkung entlastet oder belastet den Überbau um {:.0} % seines Gewichts {basis_de}. Kein anderer Nachweis dieser Brücke enthält sie: Abheben und Pressung der Lager, ein vorgespannter Überbau und die Kopplungen sind gesondert nachzuweisen.", share * 100.0),
            ))
            .remedy(Remedy::advisory(subject, lc("Check the bearings, the deck and the links for the vertical action, and enter the vertical period of the deck.", "Lager, Überbau und Kopplungen für die vertikale Einwirkung nachweisen und die vertikale Periode des Überbaus eingeben.")))
            .build(),
    );
}

/// 🛞 The isolation systems of bridges and buildings: the equivalent linear analysis of each system on the mass and the fixed-base period of the structure it names; a system that names no resolvable structure is reported by the integrity checks.
pub(super) fn evaluate_isolation_systems(report: &mut CheckReport, document: &En1998Snapshot, annex_params: &AnnexParams, gamma_i: f64, a_g: f64, s: f64, tb: f64, tc: f64, td: f64, scope: Scope<'_>) {
    let annex = annex_params.choice();
    for (_, system) in document.isolation_systems.iter().enumerate().filter(|(index, _)| scope.admits("isolationSystems", *index)).inspect(|_| isolate()) {
        let bridge = document.bridges.iter().find(|b| !system.bridge_id.is_empty() && system.building_id.is_empty() && b.id == system.bridge_id);
        let building = document.buildings.iter().find(|b| !system.building_id.is_empty() && system.bridge_id.is_empty() && b.id == system.building_id);
        let (supported, importance) = match (bridge, building) {
            (Some(b), _) => {
                let (mass_kg, mass_ndps) = record_ndp_reads(|| part_2::seismic_mass_kg(b.permanent_gk_n, &b.variables));
                let ndps = [action_ndps(annex_params, || part_2::bridge_gamma_i(b.importance_class)), mass_ndps].concat();
                (IsolationSupported { is_bridge: true, id: b.id.clone(), mass_kg, fixed_period_s: b.fundamental_period_s, shear_rd_n: b.v_rd_n, ndps }, part_2::bridge_gamma_i(b.importance_class))
            }
            (None, Some(b)) => {
                let n = b.storeys.len();
                let masses: Vec<f64> = b.storeys.iter().enumerate().map(|(i, st)| part_1::storey_seismic_mass_kg(st, i + 1 == n)).collect();
                let t1 = building_effects::periods(b, &masses).longest();
                let ndps = [action_ndps(annex_params, || part_1::gamma_i(document.site.importance_class)), building_ndps(b)].concat();
                (IsolationSupported { is_bridge: false, id: b.id.clone(), mass_kg: masses.iter().sum(), fixed_period_s: t1, shear_rd_n: 0.0, ndps }, gamma_i)
            }
            (None, None) => continue,
        };
        check_isolation_system(report, annex, system, &supported, &Spectrum { a_g: importance * a_g, s, tb, tc, td });
    }
}

/// 🪨 The foundation springs of the bridge piers: Gazetas springs with the degraded shear modulus, the period lengthening of the pier and the bearing displacement with it, on the fixed-base period of the bridge.
pub(super) fn evaluate_pier_bases(report: &mut CheckReport, document: &En1998Snapshot, annex_params: &AnnexParams, a_g: f64, s: f64, tb: f64, tc: f64, td: f64, scope: Scope<'_>) {
    let annex = annex_params.choice();
    for (_, base) in document.pier_bases.iter().enumerate().filter(|(index, _)| scope.admits("pierBases", *index)).inspect(|_| isolate()) {
        let Some(bridge) = document.bridges.iter().find(|b| b.id == base.bridge_id) else { continue };
        let (mass, mass_ndps) = record_ndp_reads(|| part_2::seismic_mass_kg(bridge.permanent_gk_n, &bridge.variables));
        let mut ground = Ground { a_g, s, tb, tc, td, gamma_i: part_2::bridge_gamma_i(bridge.importance_class), ndps: [action_ndps(annex_params, || part_2::bridge_gamma_i(bridge.importance_class)), mass_ndps].concat() };
        let (analysis, analysis_ndps) = record_ndp_reads(|| bridge_analysis(document, bridge, &ground, part_2::design_behaviour_factor(bridge.period_ratio), mass, annex));
        ground.ndps.extend(analysis_ndps);
        let t_fixed = analysis.as_ref().and_then(|a| a.longitudinal.as_ref()).and_then(|r| r.periods_s.first().copied()).unwrap_or_else(|| bridge.fundamental_period_s.max(0.05));
        check_pier_base(report, annex, document, bridge, base, &ground, t_fixed);
    }
}

pub(super) fn evaluate_assessments(report: &mut CheckReport, document: &En1998Snapshot, annex_params: &AnnexParams, gamma_i: f64, a_g: f64, s: f64, tb: f64, tc: f64, td: f64, scope: Scope<'_>) {
    let annex = annex_params.choice();
    let action = action_ndps(annex_params, || part_1::gamma_i(document.site.importance_class));
    if document.assessments.is_empty() && scope.part("assessments-na") {
        report.push(CheckResult::assess("en1998.3.na", "DIN EN 1998-3", ClauseId::new("EN 1998-3", "3", "2.3"), SubjectRef::whole(lc("Assessments", "Bestandsbewertung")), lc("Retrofit checks", "Ertüchtigungsnachweise")).not_applicable(lc("No retrofit assessments in the subject.", "Keine Bestandsbewertungen im Gegenstand.")).annex(annex).build());
        return;
    }
    for (_, a) in document.assessments.iter().enumerate().filter(|(index, _)| scope.admits("assessments", *index)).inspect(|_| isolate()) {
        let path = id_sel("assessments", &a.id);
        let building_ok = document.buildings.iter().any(|b| b.id == a.supported_building_id);
        {
            let mut href = CheckResult::assess(
                format!("en1998.3.{}.supportedBuilding", a.id),
                "DIN EN 1998-3",
                ClauseId::new("EN 1998-3", "3", "2"),
                SubjectRef::new(&a.id, format!("{path}.supportedBuildingId"), lc(&a.id, &a.id)),
                lc("Assessment supported building reference", "Bewertung — Bezug Gebäude"),
            )
            .status(if building_ok { semio_s_plugin_norm_compliance::CheckStatus::Pass } else { semio_s_plugin_norm_compliance::CheckStatus::Fail })
            .annex(annex)
            .explanation(lc(
                &format!("Supported building: {}{}", a.supported_building_id, if building_ok { "" } else { ", which does not exist" }),
                &format!("Getragenes Gebäude: {}{}", a.supported_building_id, if building_ok { "" } else { ", das nicht vorhanden ist" }),
            ));
            if !building_ok {
                let building_ids: Vec<String> = document.buildings.iter().map(|b| b.id.clone()).collect();
                let opts = if building_ids.is_empty() { vec![format!("{}-missing", a.supported_building_id)] } else { building_ids };
                href = href
                    .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
                    .remedy(Remedy::one_of(
                        SubjectRef::new(&a.id, format!("{path}.supportedBuildingId"), lc("Supported building id", "Gebäude-ID")),
                        opts,
                        lc("Choose one of the existing buildings.", "Eines der vorhandenen Gebäude wählen."),
                    ));
            }
            report.push(href.build());
        }

        let (basis, basis_ndps) = record_ndp_reads(|| part_3_state::basis(a, annex));
        let ls = a.limit_state.token();
        let ag_fac = part_3::limit_state_ag_factor(&ls, annex);
        let cf_raw = part_3::confidence_factor(a.knowledge_level);
        let cf = if part_3::limit_state_applies_cf(&ls) { cf_raw } else { 1.0 };
        let r_d = part_3::design_capacity_n(a.r_k_n, cf, a.gamma_el);
        let support_id = if a.supported_building_id.is_empty() {
            document.buildings.first().map(|b| b.id.clone()).unwrap_or_default()
        } else {
            a.supported_building_id.clone()
        };
        let (e_d, shear_ndps) = record_ndp_reads(|| building_base_effects(document, &support_id, gamma_i, a_g * ag_fac, s, tb, tc, td).iter().map(|effects| effects.shear_n).max_by(f64::total_cmp).unwrap_or(0.0));
        let path = id_sel("assessments", &a.id);
        let mut c = CheckResult::assess(format!("en1998.3.{}.capacity", a.id), "DIN EN 1998-3", ClauseId::new("EN 1998-3", "3", "2.1"), SubjectRef::new(&a.id, format!("{path}.rKN"), lc(&a.id, &a.id)), lc("Limit-state capacity check", "Grenzzustands-Tragfähigkeitsnachweis")).utilization(q_force(e_d), floor_limit(q_force(r_d))).annex(annex).ndps(&action).ndps(&basis_ndps).ndps(&shear_ndps).explanation(lc(&format!("Limit state {}, a_g × {ag_fac:.2}, CF={cf:.2}, Ed={e_d:.0} N from building {support_id}, Rd={r_d:.0} N", a.limit_state.token().to_uppercase()), &format!("Grenzzustand {}, a_g × {}, CF={}, Ed={e_d:.0} N aus Gebäude {support_id}, Rd={r_d:.0} N", a.limit_state.token().to_uppercase(), semio_s_plugin_norm_compliance::german_number(format_args!("{ag_fac:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{cf:.2}")))));
        if e_d > r_d {
            let req = e_d * cf * a.gamma_el;
            c = c.remedy(Remedy::at_least(SubjectRef::new(&a.id, format!("{path}.rKN"), lc("R_k", "R_k")), q_force(a.r_k_n), q_force(req), lc(&format!("Increase R_k to at least {req:.0} N (or lower limit-state demand)."), &format!("R_k auf mindestens {req:.0} N erhöhen (oder Grenzzustandslast senken)."))));
        }
        let ls_c = CheckResult::assess(format!("en1998.3.{}.limitState", a.id), "DIN EN 1998-3", ClauseId::new("EN 1998-3", "3", "2.1"), SubjectRef::new(&a.id, format!("{path}.limitState"), lc(&a.id, &a.id)), lc("EN 1998-3 limit state (NC/SD/DL)", "EN-1998-3-Grenzzustand (NC/SD/DL)")).status(semio_s_plugin_norm_compliance::CheckStatus::Pass).annex(annex).ndps(&basis_ndps).explanation(lc(
                &format!("Limit state {}, T_R = {:.0} yr (a_g factor {:.3}), CF {:.2}{}", a.limit_state.token().to_uppercase(), basis.return_period_yr, basis.ag_factor, basis.cf, na_return_period_note(annex, false)),
                &format!("Grenzzustand {}, T_R = {:.0} a (a_g-Faktor {}), CF {}{}", a.limit_state.token().to_uppercase(), basis.return_period_yr, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", basis.ag_factor)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", basis.cf)), na_return_period_note(annex, true)),
            ));
        report.push(ls_c.build());
        let weight = weight_need(document, &support_id, &a.id, &path);
        report.push(require(open(c, &supported_modal_needs(document, &support_id)), &[weight]).build());
        check_chord_rotation(report, annex, a);
        check_cyclic_shear(report, annex, a);
        check_frp_shear(report, document, annex, a);
        check_analysis_method(report, annex, document, a);
        check_n2_performance(report, annex, document, a, gamma_i, a_g, s, tb, tc, td, &action);
    }
}

/// 📏️ Thickens one shell course until its entered stress stays within the limit of the elastic or the plastic mode.
fn thicker_course(path: &str, course: &semio_s_artifact_norm_en1998_model::En1998TankShellSection, plastic: bool) -> Remedy {
    use semio_s_artifact_norm_en1998_schema::tank_shell::Shell;
    let target = SubjectRef::new(&course.id, format!("{path}.sections[id={}].thicknessM", course.id), lc("Wall thickness", "Wanddicke"));
    let least = Shell::least_thickness(course.radius_m, course.thickness_m, course.modulus_pa, course.yield_pa, |shell| {
        if plastic { shell.plastic_limit(course.max_pressure_pa).is_some_and(|limit| course.plastic_demand_pa <= limit) } else { shell.elastic_limit(course.min_pressure_pa, &course.quality).is_some_and(|limit| course.elastic_demand_pa <= limit) }
    });
    let Some(least) = least else {
        return Remedy::advisory(target, lc(&format!("No wall thickness carries the entered stress of course {}: reduce the stress or change the tank.", course.id), &format!("Keine Wanddicke trägt die eingegebene Spannung von Schuss {}: Spannung verringern oder den Tank ändern.", course.id)));
    };
    let shown = format!("{:.1}", (least * 1.0e4).ceil() / 10.0);
    Remedy::at_least(target, q_len(course.thickness_m), q_len(least), lc(
        &format!("Thicken course {} to at least {shown} mm for the entered stress and pressures, then calculate the stress again.", course.id),
        &format!("Schuss {} für die eingegebene Spannung und die Drücke auf mindestens {} mm verdicken, danach die Spannung neu berechnen.", course.id, shown.replace('.', ",")),
    ))
}

/// 🛢️ Reports documented steel shell sections and their independently aggregated failure modes.
fn check_tank_shell_assessments(report: &mut CheckReport, document: &En1998Snapshot, tank: &semio_s_artifact_norm_en1998_model::En1998Tank, annex: AnnexChoice) {
    use semio_s_artifact_norm_en1998_schema::tank_shell_coverage::Verdict;
    use semio_s_plugin_norm_compliance::CheckStatus;
    let status = |value| match value { Verdict::Pass => CheckStatus::Pass, Verdict::Fail => CheckStatus::Fail, Verdict::Unverified => CheckStatus::UnverifiedBasis };
    for assessment in document.tank_shell_assessments.iter().filter(|row| row.tank_id == tank.id) {
        let evaluated = semio_s_artifact_norm_en1998_schema::tank_shell_model::assess(tank, assessment);
        let mut section_ids = std::collections::BTreeSet::new();
        let unique = document.tanks.iter().filter(|row| row.id == tank.id).count() == 1 && document.tank_shell_assessments.iter().filter(|row| row.id == assessment.id).count() == 1 && assessment.sections.iter().all(|row| !row.id.trim().is_empty() && section_ids.insert(&row.id));
        let gate = |value| if unique { value } else { Verdict::Unverified };
        let path = id_sel("tankShellAssessments", &assessment.id);
        let thicker_courses = |plastic: bool| {
            let mut remedies: Vec<Remedy> = evaluated.sections.iter().zip(&assessment.sections).filter(|(row, _)| unique && Verdict::Fail == if plastic { row.plastic } else { row.elastic }).map(|(_, course)| thicker_course(&path, course, plastic)).collect();
            if (2..=semio_s_plugin_norm_compliance::MAX_REMEDY_WRITES).contains(&remedies.len()) && remedies.iter().all(|remedy| remedy.applicable) {
                let peers: Vec<String> = remedies.iter().map(|remedy| remedy.target.path.clone()).collect();
                remedies.iter_mut().for_each(|remedy| remedy.options = peers.clone());
            }
            remedies
        };
        for (suffix, clause, en, de, value, governing) in [
            ("elastic", "A.10.2", "Steel shell elastic buckling coverage", "Abdeckung elastisches Schalenbeulen", evaluated.elastic, evaluated.governing_assessed_elastic.as_deref()),
            ("plastic", "A.10.3", "Steel shell elastic-plastic coverage", "Abdeckung elastisch-plastisches Schalenversagen", evaluated.plastic, evaluated.governing_assessed_plastic.as_deref()),
        ] {
            let detail = format!("Roster complete: {}; governing assessed section: {}. Source: {}.", evaluated.complete && unique, governing.unwrap_or("—"), assessment.roster_source);
            let detail_de = format!("Schnittliste vollständig: {}; maßgebender bewerteter Schnitt: {}. Quelle: {}.", evaluated.complete && unique, governing.unwrap_or("—"), assessment.roster_source);
            let shell = CheckResult::assess(format!("en1998.4.{}.shell.{}.{suffix}", tank.id, assessment.id), "EN 1998-4", ClauseId::new("EN 1998-4", "4", clause), SubjectRef::new(&assessment.id, &path, lc(&assessment.id, &assessment.id)), lc(en, de)).annex(annex).status(status(gate(value))).explanation(lc(&detail, &detail_de));
            report.push(thicker_courses(suffix == "plastic").into_iter().fold(shell, |shell, remedy| shell.remedy(remedy)).build());
        }
        if !unique { continue; }
        for (row, course) in evaluated.sections.iter().zip(&assessment.sections) {
            for (suffix, clause, en, de, verdict, demand, limit) in [
                ("elastic", "A.10.2", "Elastic buckling at section", "Elastisches Beulen am Schnitt", row.elastic, row.elastic_demand_pa, row.elastic_limit_pa),
                ("plastic", "A.10.3", "Elastic-plastic collapse at section", "Elastisch-plastisches Versagen am Schnitt", row.plastic, row.plastic_demand_pa, row.plastic_limit_pa),
            ] {
                let detail = format!("Demand: {demand:.3} Pa; limit: {} Pa.", limit.map(|value| format!("{value:.3}")).unwrap_or_else(|| "—".into()));
                let detail_de = format!("Beanspruchung: {} Pa; Grenze: {} Pa.", semio_s_plugin_norm_compliance::german_number(format_args!("{demand:.3}")), limit.map(|value| semio_s_plugin_norm_compliance::german_number(format_args!("{value:.3}"))).unwrap_or_else(|| "—".into()));
                let mut section = CheckResult::assess(format!("en1998.4.{}.shell.{}.{}.{}", tank.id, assessment.id, row.id, suffix), "EN 1998-4", ClauseId::new("EN 1998-4", "4", clause), SubjectRef::new(&assessment.id, &path, lc(&row.id, &row.id)), lc(en, de)).annex(annex).status(status(gate(verdict))).explanation(lc(&detail, &detail_de));
                if gate(verdict) == Verdict::Fail {
                    section = section.remedy(thicker_course(&path, course, suffix == "plastic"));
                }
                report.push(section.build());
            }
        }
    }
}

pub(super) fn evaluate_silos_tanks(report: &mut CheckReport, document: &En1998Snapshot, annex_params: &AnnexParams, gamma_i: f64, a_g: f64, s: f64, tb: f64, tc: f64, td: f64, scope: Scope<'_>) {
    let annex = annex_params.choice();
    let action = action_ndps(annex_params, || part_1::gamma_i(document.site.importance_class));
    if document.silos.is_empty() && scope.part("silos-na") {
        report.push(CheckResult::assess("en1998.4.silo.na", "DIN EN 1998-4", ClauseId::new("EN 1998-4", "4", "3"), SubjectRef::whole(lc("Silos", "Silos")), lc("Silo checks", "Silo-Nachweise")).not_applicable(lc("No silos in the subject.", "Keine Silos im Gegenstand.")).annex(annex).build());
    }
    for (_, silo) in document.silos.iter().enumerate().filter(|(index, _)| scope.admits("silos", *index)).inspect(|_| isolate()) {
        let q = part_4::silo_behaviour_factor(silo.q_nominal);
        let s_e = part_1::elastic_response_spectrum(a_g, s, tb, tc, td, tc);
        let s_d = part_1::design_spectrum_at(a_g, gamma_i, s, tb, tc, td, q, tc);
        let (mass, mass_ndps) = record_ndp_reads(|| part_1::filled_content_seismic_mass_kg(silo.permanent_gk_n, silo.content_qk_n, silo.content_category, silo.filling_ratio));
        let v = part_1::base_shear_n(s_d, mass, 1.0);
        let m_ov = part_4::silo_overturning_moment_nm(v, silo.height_m);
        let n_ov = part_4::silo_overturning_axial_n(m_ov, silo.radius_m);
        let (n_ed, axial_ndps) = record_ndp_reads(|| part_4::silo_axial_demand_n(mass, part_1::gamma_i(document.site.importance_class) * a_g, n_ov));
        let full_mass = part_1::filled_content_seismic_mass_kg(silo.permanent_gk_n, silo.content_qk_n, silo.content_category, 1.0);
        let (v_full, n_full) = if mass > 0.0 { (v * full_mass / mass, n_ed * full_mass / mass) } else { (v, n_ed) };
        let path = id_sel("silos", &silo.id);
        let mut c = CheckResult::assess(format!("en1998.4.{}.wall", silo.id), "DIN EN 1998-4", ClauseId::new("EN 1998-4", "4", "3.4"), SubjectRef::new(&silo.id, format!("{path}.nRdN"), lc(&silo.id, &silo.id)), lc("Silo shell axial resistance", "Silowand-Normalkrafttragfähigkeit")).utilization(q_force(n_ed), floor_limit(q_force(silo.n_rd_n))).annex(annex).ndps(&action).ndps(&mass_ndps).ndps(&axial_ndps).explanation(lc(
                &format!("q={:.2}, N_Ed={n_ed:.0} N from m·g, E_V=0.9 γ_I a_gR·m and the overturning E_H=2M/R={n_ov:.0} N with M=V·H/2={m_ov:.0} N·m (silo standing on the ground; combined as E_H+0.3 E_V or 0.3 E_H+E_V), N_Rd={:.0} N, plateau S_d used (stiffness unknown). Covered is the entered filling ratio {:.2}; the full silo gives N_Ed={n_full:.0} N. The uneven wall pressure of eccentric filling or discharge (EN 1991-4) is not covered.", silo.q_nominal, silo.n_rd_n, silo.filling_ratio),
                &format!("q={}, N_Ed={n_ed:.0} N aus m·g, E_V=0,9 γ_I a_gR·m und dem Kippen E_H=2M/R={n_ov:.0} N mit M=V·H/2={m_ov:.0} N·m (Silo auf dem Boden stehend; überlagert als E_H+0,3 E_V oder 0,3 E_H+E_V), N_Rd={:.0} N, Plateau-S_d angesetzt (Steifigkeit unbekannt). Erfasst ist der eingegebene Füllgrad {}; das volle Silo ergibt N_Ed={n_full:.0} N. Der ungleichmäßige Wanddruck aus exzentrischem Füllen oder Entleeren (EN 1991-4) ist nicht erfasst.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", silo.q_nominal)), silo.n_rd_n, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", silo.filling_ratio))),
            ));
        if n_ed > silo.n_rd_n {
            c = c.remedy(Remedy::at_least(SubjectRef::new(&silo.id, format!("{path}.nRdN"), lc("N_Rd", "N_Rd")), q_force(silo.n_rd_n), q_force(n_ed), lc("Increase silo wall resistance.", "Silowandtragfähigkeit erhöhen.")));
        }
        if n_ed <= silo.n_rd_n && n_full > silo.n_rd_n {
            c = c.status(CheckStatus::UnverifiedBasis).remedy(Remedy::advisory(SubjectRef::new(&silo.id, format!("{path}.fillingRatio"), lc("Filling ratio", "Füllgrad")), lc("The full silo exceeds N_Rd: confirm that the filling is limited in operation, or check the full silo.", "Das volle Silo überschreitet N_Rd: bestätigen, dass die Füllung im Betrieb begrenzt ist, oder das volle Silo nachweisen.")));
        }
        let filling = [Need::new(&silo.id, &path, "fillingRatio", "filling ratio", "Füllgrad", silo.filling_ratio)];
        let mut needs = vec![Need::new(&silo.id, &path, "permanentGkN", "permanent load of the silo", "ständige Last des Silos", silo.permanent_gk_n)];
        if silo.filling_ratio > 0.0 {
            needs.push(Need::new(&silo.id, &path, "contentQkN", "weight of the content", "Gewicht des Inhalts", silo.content_qk_n));
        }
        let size = [Need::new(&silo.id, &path, "heightM", "height of the silo", "Höhe des Silos", silo.height_m), Need::new(&silo.id, &path, "radiusM", "radius of the silo", "Radius des Silos", silo.radius_m)];
        report.push(require(if n_ed > silo.n_rd_n && size.iter().all(Need::is_met) { c } else { open(confirm(c, &filling), &size) }, &needs).build());
        let mut a = CheckResult::assess(format!("en1998.4.{}.anchor", silo.id), "DIN EN 1998-4", ClauseId::new("EN 1998-4", "4", "3.5"), SubjectRef::new(&silo.id, format!("{path}.vRdN"), lc(&silo.id, &silo.id)), lc("Silo anchorage", "Silo-Verankerung")).utilization(q_force(v), floor_limit(q_force(silo.v_rd_n))).annex(annex).ndps(&action).ndps(&mass_ndps).explanation(with_soil_factor_note(lc(&format!("V_Ed={v:.0} N at the entered filling ratio, {v_full:.0} N for the full silo, V_Rd={:.0} N", silo.v_rd_n), &format!("V_Ed={v:.0} N beim eingegebenen Füllgrad, {v_full:.0} N für das volle Silo, V_Rd={:.0} N", silo.v_rd_n)), &action));
        if v > silo.v_rd_n {
            a = a.remedy(Remedy::at_least(SubjectRef::new(&silo.id, format!("{path}.vRdN"), lc("V_Rd", "V_Rd")), q_force(silo.v_rd_n), q_force(v), lc("Increase anchorage resistance.", "Verankerungstragfähigkeit erhöhen.")));
        }
        let dynamic = n_ed - mass * 9.81;
        let lifts = dynamic.is_finite() && dynamic > mass * 9.81;
        if v <= silo.v_rd_n && v_full > silo.v_rd_n {
            a = a.status(CheckStatus::UnverifiedBasis).remedy(Remedy::advisory(SubjectRef::new(&silo.id, format!("{path}.fillingRatio"), lc("Filling ratio", "Füllgrad")), lc("The full silo exceeds V_Rd: confirm that the filling is limited in operation, or check the full silo.", "Das volle Silo überschreitet V_Rd: bestätigen, dass die Füllung im Betrieb begrenzt ist, oder das volle Silo nachweisen.")));
        }
        if lifts && v <= silo.v_rd_n {
            a = outside_model(a, lc(&format!("the seismic axial force {dynamic:.0} N from overturning 2M/R = {n_ov:.0} N and vertical acceleration exceeds the weight {:.0} N, so the wall lifts and the anchors are in tension, but only their shear is checked here.", mass * 9.81), &format!("die seismische Normalkraft {dynamic:.0} N aus Kippen 2M/R = {n_ov:.0} N und Vertikalbeschleunigung übersteigt das Gewicht {:.0} N, die Wand hebt also ab und die Anker stehen unter Zug, hier wird aber nur ihr Schub nachgewiesen.", mass * 9.81)));
        }
        report.push(require(if v > silo.v_rd_n || lifts { a } else { confirm(a, &filling) }, &needs).build());
    }
    if document.tanks.is_empty() && scope.part("tanks-na") {
        report.push(CheckResult::assess("en1998.4.tank.na", "DIN EN 1998-4", ClauseId::new("EN 1998-4", "4", "4"), SubjectRef::whole(lc("Tanks", "Behälter")), lc("Tank checks", "Tank-Nachweise")).not_applicable(lc("No tanks in the subject.", "Keine Tanks im Gegenstand.")).annex(annex).build());
    }
    for (_, tank) in document.tanks.iter().enumerate().filter(|(index, _)| scope.admits("tanks", *index)).inspect(|_| isolate()) {
        let fluid_height = semio_s_artifact_norm_en1998_schema::tank::fluid_height_m(tank.height_m, tank.filling_ratio);
        let hr = fluid_height / tank.radius_m.max(1e-9);
        let t_c = part_4::convective_period_s(fluid_height, tank.radius_m);
        let s_e_i = gamma_i * part_1::elastic_response_spectrum(a_g, s, tb, tc, td, tc);
        let s_e_c = gamma_i * part_1::elastic_response_spectrum_eta(a_g, s, tb, tc, td, t_c, part_4::convective_damping_eta());
        let fluid_mass = tank.filling_ratio.clamp(0.0, 1.0) * tank.content_qk_n / 9.81;
        let wall_mass = tank.permanent_gk_n / 9.81;
        let v_i = (fluid_mass * part_4::impulsive_mass_ratio(hr) + wall_mass) * s_e_i;
        let v_c = fluid_mass * part_4::convective_mass_ratio(hr) * s_e_c;
        let v = part_4::srss(v_i, v_c);
        let path = id_sel("tanks", &tank.id);
        let mut c = CheckResult::assess(format!("en1998.4.{}.shear", tank.id), "DIN EN 1998-4", ClauseId::new("EN 1998-4", "4", "4.3"), SubjectRef::new(&tank.id, format!("{path}.vRdN"), lc(&tank.id, &tank.id)), lc("Tank base shear", "Tank-Fußquerkraft")).utilization(q_force(v), floor_limit(q_force(tank.v_rd_n))).annex(annex).ndps(&action).explanation(with_soil_factor_note(lc(&format!("V_i={v_i:.0} N, V_c={v_c:.0} N (T_c={t_c:.2} s, η=1.348), SRSS V_Ed={v:.0} N"), &format!("V_i={v_i:.0} N, V_c={v_c:.0} N (T_c={} s, η=1,348), SRSS V_Ed={v:.0} N", semio_s_plugin_norm_compliance::german_number(format_args!("{t_c:.2}")))), &action));
        if v > tank.v_rd_n {
            c = c.remedy(Remedy::at_least(SubjectRef::new(&tank.id, format!("{path}.vRdN"), lc("V_Rd", "V_Rd")), q_force(tank.v_rd_n), q_force(v), lc("Increase tank shear resistance.", "Tank-Querkrafttragfähigkeit erhöhen.")));
        }
        let mut needs = vec![
            Need::new(&tank.id, &path, "permanentGkN", "permanent load of the tank", "ständige Last des Behälters", tank.permanent_gk_n),
            Need::new(&tank.id, &path, "heightM", "height of the tank", "Höhe des Behälters", tank.height_m),
            Need::new(&tank.id, &path, "radiusM", "radius of the tank", "Radius des Behälters", tank.radius_m),
        ];
        if tank.filling_ratio > 0.0 {
            needs.push(Need::new(&tank.id, &path, "contentQkN", "weight of the content", "Gewicht des Inhalts", tank.content_qk_n));
        }
        let filling = [Need::new(&tank.id, &path, "fillingRatio", "filling ratio", "Füllgrad", tank.filling_ratio)];
        report.push(require(if v > tank.v_rd_n { c } else { confirm(c, &filling) }, &needs).build());
        let (a_v, vertical_ndps) = record_ndp_reads(|| part_4::tank_vertical_acceleration(gamma_i * a_g));
        check_tank_hydrodynamics(report, annex, tank, s_e_i, s_e_c, a_v, t_c, &[action.as_slice(), &vertical_ndps].concat());
        check_tank_shell_assessments(report, document, tank, annex);
    }
}

/// 🏋️ The supported weight a check at the row `path` of `entity` needs: names the storeys of a building without a permanent load, or the reference of the row when it finds no building.
fn weight_need(document: &En1998Snapshot, building_id: &str, entity: &str, path: &str) -> Need {
    if document.buildings.iter().any(|b| b.id == building_id) {
        Need::new(building_id, &id_sel("buildings", building_id), "storeys", "storeys with the permanent load of the supported building", "Geschosse mit der ständigen Last des getragenen Gebäudes", building_gravity_n(document, building_id).0)
    } else {
        Need::new(entity, path, "supportedBuildingId", "supported building that gives the load", "getragenes Gebäude, das die Last liefert", 0.0)
    }
}

/// 🎼️ The missing entries of a modal analysis of the supported building in the directions of its systems.
fn supported_modal_needs(document: &En1998Snapshot, building_id: &str) -> Vec<Need> {
    let Some(building) = document.buildings.iter().find(|b| b.id == building_id) else { return Vec::new() };
    if building.systems.is_empty() { modal_needs(building, None) } else { building.systems.iter().flat_map(|system| modal_needs(building, Some(system))).collect() }
}

fn building_gravity_n(document: &En1998Snapshot, building_id: &str) -> (f64, f64) {
    let Some(building) = document.buildings.iter().find(|b| b.id == building_id) else { return (0.0, 0.0) };
    building.storeys.iter().map(part_1::storey_gravity_n).fold((0.0, 0.0), |sum, load| (sum.0 + load.0, sum.1 + load.1))
}

/// 🪨 Seismic action effects of a building on its foundation in the direction of one system: the base shear F_b, the base moment of the storey forces, combined over the modes for a modal analysis, and the overstrength factor γ_Rd Ω of the capacity design (EN 1998-1 4.4.2.6).
#[derive(Clone, Copy, Debug)]
struct BaseEffects {
    direction: semio_s_artifact_norm_en1998_model::AnalysisDirection,
    shear_n: f64,
    moment_nm: f64,
    overstrength: f64,
}

/// 🧭 The base effects of every system of the building in its direction, or of the unspecified structure with q = 1.5 in both directions without a system; a check takes the direction that governs it.
fn building_base_effects(document: &En1998Snapshot, building_id: &str, gamma_i: f64, a_g: f64, s: f64, tb: f64, tc: f64, td: f64) -> Vec<BaseEffects> {
    let Some(building) = document.buildings.iter().find(|b| b.id == building_id) else { return Vec::new() };
    let heights: Vec<f64> = building.storeys.iter().map(|st| st.height_m).collect();
    let n = building.storeys.len();
    let masses: Vec<f64> = building.storeys.iter().enumerate().map(|(i, st)| part_1::storey_seismic_mass_kg(st, i + 1 == n)).collect();
    let periods = building_effects::periods(building, &masses);
    let effects = |system: Option<&En1998System>, direction: semio_s_artifact_norm_en1998_model::AnalysisDirection| {
        let t1 = periods.of(direction);
        let base = part_1::design_base_shear(system, building.elevation_regular, n, masses.iter().sum(), t1, a_g, gamma_i, s, tb, tc, td);
        let lateral = building_effects::of(building, direction, &base, &masses, &heights, GroundMotion { a_g, gamma_i, s, tb, tc, td }).unwrap_or_else(|| LateralEffects::unknown(n));
        BaseEffects { direction, shear_n: lateral.base_shear_n, moment_nm: lateral.base_moment_nm, overstrength: part_1::foundation_overstrength(system, building.elevation_regular, t1, s, tb, tc, td) }
    };
    if building.systems.is_empty() { [semio_s_artifact_norm_en1998_model::AnalysisDirection::X, semio_s_artifact_norm_en1998_model::AnalysisDirection::Y].map(|direction| effects(None, direction)).to_vec() } else { building.systems.iter().map(|system| effects(Some(system), system.direction)).collect() }
}

/// 🧭 Simultaneous effects of the two horizontal components on a foundation: `E_Ed` of the governing direction and 0.30 of the other one (EN 1998-1 4.3.3.5.1(3)), each with its overstrength; 0 across where the building has no system in the other direction.
#[derive(Clone, Copy, Debug, Default)]
struct FoundationDemand {
    along: f64,
    across: f64,
}

impl FoundationDemand {
    /// 📐 Resultant of the two perpendicular components.
    fn resultant(self) -> f64 {
        self.along.hypot(self.across)
    }
}

/// 🧭 The [`FoundationDemand`] for the effect `pick`, one per system that can govern.
fn foundation_demands(effects: &[BaseEffects], pick: impl Fn(&BaseEffects) -> f64) -> Vec<FoundationDemand> {
    let design = |e: &BaseEffects| e.overstrength * pick(e);
    effects.iter().map(|own| FoundationDemand { along: design(own), across: part_1::COMPONENT_SHARE * effects.iter().filter(|other| other.direction != own.direction).map(design).fold(0.0_f64, |a, b| if a.is_nan() || b.is_nan() { f64::NAN } else { a.max(b) }) }).collect()
}

pub(super) fn evaluate_foundations_walls(report: &mut CheckReport, document: &En1998Snapshot, annex_params: &AnnexParams, a_g: f64, s: f64, tb: f64, tc: f64, td: f64, gamma_i: f64, scope: Scope<'_>) {
    let annex = annex_params.choice();
    let action = action_ndps(annex_params, || part_1::gamma_i(document.site.importance_class));
    if document.foundations.is_empty() && scope.part("foundations-na") {
        report.push(CheckResult::assess("en1998.5.foundation.na", "DIN EN 1998-5", ClauseId::new("EN 1998-5", "5", "7"), SubjectRef::whole(lc("Foundations", "Gründungen")), lc("Foundation checks", "Gründungsnachweise")).not_applicable(lc("No foundations in the subject.", "Keine Gründungen im Gegenstand.")).annex(annex).build());
    }
    for (_, f) in document.foundations.iter().enumerate().filter(|(index, _)| scope.admits("foundations", *index)).inspect(|_| isolate()) {
        let path = id_sel("foundations", &f.id);
        check_liquefaction(report, annex, f, gamma_i, a_g, s, &action);
        check_soil_profile(report, annex, document, f, gamma_i, a_g, s, &action);
        check_bearing_annex_f(report, annex, f, gamma_i, a_g, s, &action);
        check_pile(report, annex, document, f, gamma_i, a_g, s, &action);
        check_liquefaction_hazard(report, annex, document, f, gamma_i, a_g, s, &action);
        check_pile_liquefied(report, annex, document, f, gamma_i, a_g, s, &action);
        check_degraded_modulus(report, annex, document, f, gamma_i, a_g, s, &action);
        let building_ok = document.buildings.iter().any(|b| b.id == f.supported_building_id);
        {
            let mut href = CheckResult::assess(
                format!("en1998.5.{}.supportedBuilding", f.id),
                "DIN EN 1998-5",
                ClauseId::new("EN 1998-5", "5", "5.3"),
                SubjectRef::new(&f.id, format!("{path}.supportedBuildingId"), lc(&f.id, &f.id)),
                lc("Foundation supported building reference", "Gründung — Bezug Gebäude"),
            )
            .status(if building_ok { semio_s_plugin_norm_compliance::CheckStatus::Pass } else { semio_s_plugin_norm_compliance::CheckStatus::Fail })
            .annex(annex)
            .explanation(lc(
                &format!("Supported building: {}{}", f.supported_building_id, if building_ok { "" } else { ", which does not exist" }),
                &format!("Getragenes Gebäude: {}{}", f.supported_building_id, if building_ok { "" } else { ", das nicht vorhanden ist" }),
            ));
            if !building_ok {
                let building_ids: Vec<String> = document.buildings.iter().map(|b| b.id.clone()).collect();
                let opts = if building_ids.is_empty() { vec![format!("{}-missing", f.supported_building_id)] } else { building_ids };
                href = href
                    .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
                    .remedy(Remedy::one_of(
                        SubjectRef::new(&f.id, format!("{path}.supportedBuildingId"), lc("Supported building id", "Gebäude-ID")),
                        opts,
                        lc("Choose one of the existing buildings.", "Eines der vorhandenen Gebäude wählen."),
                    ));
            }
            report.push(href.build());
        }

        let support_id = if f.supported_building_id.is_empty() {
            document.buildings.first().map(|b| b.id.clone()).unwrap_or_default()
        } else {
            f.supported_building_id.clone()
        };
        let (effects, shear_ndps) = record_ndp_reads(|| building_base_effects(document, &support_id, gamma_i, a_g, s, tb, tc, td));
        let shear = foundation_demands(&effects, |effects| effects.shear_n).into_iter().max_by(|a, b| a.resultant().total_cmp(&b.resultant())).unwrap_or_default();
        let p_rd = f.p_rd_pa / part_5::bearing_gamma_rd();
        let ((n_min, n_max), gravity_ndps) = record_ndp_reads(|| building_gravity_n(document, &support_id));
        let pressure = |n: f64, m: FoundationDemand| part_5::eccentric_bearing_pressure_pa(n, m.along, m.across, f.area_m2);
        let (p_ed, n_ed, moment) = foundation_demands(&effects, |effects| effects.moment_nm).into_iter().flat_map(|m| [n_min, n_max].map(|n| (pressure(n, m), n, m))).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((pressure(n_max, FoundationDemand::default()), n_max, FoundationDemand::default()));
        let mut c = CheckResult::assess(format!("en1998.5.{}.bearing", f.id), "DIN EN 1998-5", ClauseId::new("EN 1998-5", "5", "5.4.1.1"), SubjectRef::new(&f.id, format!("{path}.pRdPa"), lc(&f.id, &f.id)), lc("Seismic bearing pressure", "Seismische Sohldruckspannung")).utilization(q_press(p_ed), floor_limit(q_press(p_rd))).annex(annex).ndps(&action).ndps(&shear_ndps).ndps(&gravity_ndps).explanation(with_soil_factor_note(lc(&format!("building {support_id}, N_Ed={n_ed:.0} N, M_Ed=γ_Rd·Ω·ΣF_i·z_i={:.0} N·m with 30 % of the other direction={:.0} N·m, p_Ed={p_ed:.0} Pa, reduced p_Rd={p_rd:.0} Pa", moment.along, moment.across), &format!("Gebäude {support_id}, N_Ed={n_ed:.0} N, M_Ed=γ_Rd·Ω·ΣF_i·z_i={:.0} N·m mit 30 % der anderen Richtung={:.0} N·m, p_Ed={p_ed:.0} Pa, abgemindertes p_Rd={p_rd:.0} Pa", moment.along, moment.across)), &action));
        if p_ed > p_rd {
            let req_area = n_ed / p_rd.max(1.0) * 1.5;
            c = c.remedy(Remedy::at_least(SubjectRef::new(&f.id, format!("{path}.areaM2"), lc("Area", "Fläche")), Quantity::area_m2(f.area_m2), Quantity::area_m2(req_area), lc(&format!("Increase foundation area to at least {req_area:.2} m²."), &format!("Gründungsfläche auf mindestens {} m² erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{req_area:.2}"))))));
        }
        let weight = [weight_need(document, &support_id, &f.id, &path)];
        report.push(require(open(c, &supported_modal_needs(document, &support_id)), &weight).build());
        let h_ed = shear.resultant();
        let gamma_rd = semio_s_plugin_norm_compliance::ndp_number("ndp.en1998.en5.sliding.gamma-rd", annex);
        let u_n = f.base_pore_pressure_pa * f.area_m2;
        let friction = part_5::sliding_friction_resistance_n(n_min, u_n, f.base_friction_angle_deg, gamma_rd);
        let h_rd = friction + f.passive_resistance_n;
        let mut sld = CheckResult::assess(format!("en1998.5.{}.sliding", f.id), "DIN EN 1998-5", ClauseId::new("EN 1998-5", "5", "5.3"), SubjectRef::new(&f.id, format!("{path}.baseFrictionAngleDeg"), lc(&f.id, &f.id)), lc("Foundation sliding", "Gleiten der Gründung")).utilization(q_force(h_ed), floor_limit(q_force(h_rd))).annex(annex).ndps(&["ndp.en1998.en5.sliding.gamma-rd"]).ndps(&action).ndps(&shear_ndps).explanation(with_soil_factor_note(lc(
            &format!("H_Ed={h_ed:.0} N from {support_id}, the resultant of γ_Rd·Ω·V_b={:.0} N and 30 % of the other direction={:.0} N, against H_Rd=(V-u) tan(δ)/γ_Rd + passive={friction:.0}+{:.0} N with V=ΣG_k={n_min:.0} N, u={u_n:.0} N, δ={:.1} deg, γ_Rd={gamma_rd:.2}", shear.along, shear.across, f.passive_resistance_n, f.base_friction_angle_deg),
            &format!("H_Ed={h_ed:.0} N aus {support_id}, die Resultierende aus γ_Rd·Ω·V_b={:.0} N und 30 % der anderen Richtung={:.0} N, gegen H_Rd=(V-u) tan(δ)/γ_Rd + passiv={friction:.0}+{:.0} N mit V=ΣG_k={n_min:.0} N, u={u_n:.0} N, δ={} Grad, γ_Rd={}", shear.along, shear.across, f.passive_resistance_n, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", f.base_friction_angle_deg)), semio_s_plugin_norm_compliance::german_number(format_args!("{gamma_rd:.2}"))),
        ), &action));
        if h_ed > h_rd {
            sld = sld.remedy(Remedy::at_least(SubjectRef::new(&f.id, format!("{path}.passiveResistanceN"), lc("Passive resistance", "Passiver Widerstand")), q_force(f.passive_resistance_n), q_force((h_ed - friction).max(0.0)), lc("Credit more passive resistance at the sides of the footing.", "Mehr passiven Widerstand an den Seiten des Fundaments ansetzen.")));
            if let Some(delta) = part_5::required_friction_angle_deg(h_ed, f.passive_resistance_n, n_min, u_n, gamma_rd).filter(|delta| *delta < 90.0) {
                sld = sld.remedy(Remedy::at_least(SubjectRef::new(&f.id, format!("{path}.baseFrictionAngleDeg"), lc("Interface friction angle δ", "Sohlreibungswinkel δ")), Quantity::new(QuantityKind::Dimensionless, f.base_friction_angle_deg), Quantity::new(QuantityKind::Dimensionless, delta), lc(&format!("Raise the base interface friction angle to {delta:.1} deg."), &format!("Sohlreibungswinkel auf {} Grad erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{delta:.1}"))))));
            }
        }
        report.push(require(open(sld, &supported_modal_needs(document, &support_id)), &weight).build());
        let xi = part_5::radiation_damping(part_5::stiffness_ratio(f.k_foundation, f.k_soil));
        let ratio = part_5::stiffness_ratio(f.k_foundation, f.k_soil);
        let rd = CheckResult::assess(
            format!("en1998.5.{}.radiationDamping", f.id),
            "DIN EN 1998-5",
            ClauseId::new("EN 1998-5", "5", "5.3"),
            SubjectRef::new(&f.id, format!("{path}.kFoundation"), lc(&f.id, &f.id)),
            lc("Stiffness ratio k_f/k_s and radiation damping", "Steifigkeitsverhältnis k_f/k_s und Abstrahlungsdämpfung"),
        )
        .informative(q_dim(ratio))
        .annex(annex)
        .explanation(lc(
            &format!("k_f/k_s={ratio:.3}, ξ={xi:.3} from k_f/k_s; no other check uses this damping, and no limit of the ratio is known to this repository"),
            &format!("k_f/k_s={}, ξ={} aus k_f/k_s; kein anderer Nachweis verwendet diese Dämpfung, und diesem Repository ist keine Grenze des Verhältnisses bekannt", semio_s_plugin_norm_compliance::german_number(format_args!("{ratio:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{xi:.3}"))),
        ));
        let stiffnesses = [Need::new(&f.id, &path, "kFoundation", "stiffness of the foundation", "Steifigkeit der Gründung", f.k_foundation), Need::new(&f.id, &path, "kSoil", "stiffness of the soil", "Steifigkeit des Bodens", f.k_soil)];
        report.push(open(rd, &stiffnesses).build());
    }
    if document.retaining_walls.is_empty() && scope.part("walls-na") {
        report.push(CheckResult::assess("en1998.5.wall.na", "DIN EN 1998-5", ClauseId::new("EN 1998-5", "5", "7.3.2"), SubjectRef::whole(lc("Retaining walls", "Stützwände")), lc("Retaining wall checks", "Stützwandnachweise")).not_applicable(lc("No retaining walls in the subject.", "Keine Stützwände im Gegenstand.")).annex(annex).build());
    }
    for (_, w) in document.retaining_walls.iter().enumerate().filter(|(index, _)| scope.admits("retainingWalls", *index)).inspect(|_| isolate()) {
        check_wall_thrust(report, annex, document, w, gamma_i, a_g, s, &action);
    }
    if document.tie_beams.is_empty() && scope.part("tie-beams-na") {
        report.push(CheckResult::assess("en1998.5.tie-beam.na", "DIN EN 1998-5", ClauseId::new("EN 1998-5", "5", "5.4.1.2"), SubjectRef::whole(lc("Tie beams", "Fundamentbalken")), lc("Tie beam checks", "Fundamentbalkennachweise")).not_applicable(lc("No tie beams in the subject.", "Keine Fundamentbalken im Gegenstand.")).annex(annex).build());
    }
    for (_, t) in document.tie_beams.iter().enumerate().filter(|(index, _)| scope.admits("tieBeams", *index)).inspect(|_| isolate()) {
        check_tie_beam(report, annex, document, t, gamma_i, a_g, s, &action);
    }
    if document.slopes.is_empty() && scope.part("slopes-na") {
        report.push(CheckResult::assess("en1998.5.slope.na", "DIN EN 1998-5", ClauseId::new("EN 1998-5", "5", "4.1.3.3"), SubjectRef::whole(lc("Slopes", "Böschungen")), lc("Slope checks", "Böschungsnachweise")).not_applicable(lc("No slopes in the subject.", "Keine Böschungen im Gegenstand.")).annex(annex).build());
    }
    for (_, sl) in document.slopes.iter().enumerate().filter(|(index, _)| scope.admits("slopes", *index)).inspect(|_| isolate()) {
        check_slope(report, annex, document, sl, gamma_i, a_g, s, &action);
    }
}

fn foundation_gravity_n(document: &En1998Snapshot, f: &En1998Foundation) -> f64 {
    let support_id = if f.supported_building_id.is_empty() { document.buildings.first().map(|b| b.id.clone()).unwrap_or_default() } else { f.supported_building_id.clone() };
    building_gravity_n(document, &support_id).1
}

fn least_passing(mut lo: f64, mut hi: f64, passes: impl Fn(f64) -> bool) -> Option<f64> {
    if !passes(hi) {
        return None;
    }
    for _ in 0..16 {
        let mid = 0.5 * (lo + hi);
        if passes(mid) { hi = mid } else { lo = mid }
    }
    Some(hi)
}

fn check_tie_beam(report: &mut CheckReport, annex: AnnexChoice, document: &En1998Snapshot, t: &En1998TieBeam, gamma_i: f64, a_g: f64, s: f64, action: &[&'static str]) {
    use semio_s_plugin_norm_compliance::{ndp_number, CheckStatus};
    let path = id_sel("tieBeams", &t.id);
    let clause = || ClauseId::new("EN 1998-5", "5", "5.4.1.2");
    let ends = [(format!("en1998.5.{}.foundationAId", t.id), &t.foundation_a_id, "foundationAId", "First foundation", "Erstes Fundament"), (format!("en1998.5.{}.foundationBId", t.id), &t.foundation_b_id, "foundationBId", "Second foundation", "Zweites Fundament")];
    let foundation_ids: Vec<String> = document.foundations.iter().map(|f| f.id.clone()).collect();
    let mut resolved = true;
    for (check_id, id, field, en, de) in ends {
        let ok = foundation_ids.iter().any(|f| f == id);
        resolved &= ok;
        let mut c = CheckResult::assess(check_id, "DIN EN 1998-5", clause(), SubjectRef::new(&t.id, format!("{path}.{field}"), lc(&t.id, &t.id)), lc(&format!("Tie beam end: {en}"), &format!("Fundamentbalken-Ende: {de}")))
            .status(if ok { CheckStatus::Pass } else { CheckStatus::Fail })
            .annex(annex)
            .explanation(lc(&format!("{en}: {id}{}", if ok { "" } else { ", which does not exist" }), &format!("{de}: {id}{}", if ok { "" } else { ", das nicht vorhanden ist" })));
        if !ok {
            let options = if foundation_ids.is_empty() { vec![format!("{id}-missing")] } else { foundation_ids.clone() };
            c = c.remedy(Remedy::one_of(SubjectRef::new(&t.id, format!("{path}.{field}"), lc(en, de)), options, lc("Set the end to one of the existing foundation ids.", "Das Ende auf eine der vorhandenen Fundament-Ids setzen.")));
        }
        report.push(c.build());
    }
    let ground = if annex == AnnexChoice::De { na_de::GroundCombo::from(document.site.de_ground_combo).ground_class() } else { part_1::spectrum_ground_letter_of(document) };
    let coefficient_id = match ground {
        'B' => Some("ndp.en1998.en5.tie.coefficient.b"),
        'C' => Some("ndp.en1998.en5.tie.coefficient.c"),
        'D' => Some("ndp.en1998.en5.tie.coefficient.d"),
        _ => None,
    };
    let subject = SubjectRef::new(&t.id, format!("{path}.steelArea"), lc(&t.id, &t.id));
    let title = lc("Tie beam force", "Fundamentbalkenkraft");
    let (n_ed, weight_ndps) = record_ndp_reads(|| document.foundations.iter().filter(|f| f.id == t.foundation_a_id || f.id == t.foundation_b_id).map(|f| foundation_gravity_n(document, f)).fold(0.0, f64::max));
    match (coefficient_id, resolved) {
        (None, _) if ground != 'A' => report.push(outside_model(CheckResult::assess(format!("en1998.5.{}.tie", t.id), "DIN EN 1998-5", clause(), subject, title), lc(&format!("no tie force coefficient is registered for ground type {ground}, which is softer than rock."), &format!("für die Baugrundklasse {ground}, die weicher als Fels ist, ist kein Zugkraftbeiwert registriert."))).annex(annex).build()),
        (None, _) => report.push(CheckResult::assess(format!("en1998.5.{}.tie", t.id), "DIN EN 1998-5", clause(), subject, title).not_applicable(lc(&format!("No tie force coefficient is registered for ground type {ground}."), &format!("Für die Baugrundklasse {ground} ist kein Zugkraftbeiwert registriert."))).annex(annex).build()),
        (Some(id), true) => {
            let coefficient = ndp_number(id, annex);
            let n = part_5::tie_force_n(coefficient, a_g * gamma_i, s, n_ed);
            let n_rd = part_5::tie_resistance_n(t.steel_area, t.steel_design_strength);
            let mut c = CheckResult::assess(format!("en1998.5.{}.tie", t.id), "DIN EN 1998-5", clause(), subject, title).utilization(q_force(n), floor_limit(q_force(n_rd))).annex(annex).ndps(&[id]).ndps(action).ndps(&weight_ndps).explanation(lc(
                &format!("N=±{coefficient:.2}·α·S·N_Ed={n:.0} N with ground type {ground}, N_Ed={n_ed:.0} N (larger supported weight of the two foundations), against N_Rd=A_s·f_yd={n_rd:.0} N"),
                &format!("N=±{}·α·S·N_Ed={n:.0} N mit Baugrundklasse {ground}, N_Ed={n_ed:.0} N (größeres getragenes Gewicht der beiden Fundamente), gegen N_Rd=A_s·f_yd={n_rd:.0} N", semio_s_plugin_norm_compliance::german_number(format_args!("{coefficient:.2}"))),
            ));
            if n > n_rd {
                c = c.remedy(Remedy::at_least(SubjectRef::new(&t.id, format!("{path}.steelArea"), lc("Steel area", "Stahlquerschnitt")), Quantity::area_m2(t.steel_area), Quantity::area_m2(n / t.steel_design_strength.max(1.0)), lc("Increase the tie steel area.", "Stahlquerschnitt des Fundamentbalkens erhöhen.")));
            }
            let weights: Vec<Need> = document
                .foundations
                .iter()
                .filter(|f| f.id == t.foundation_a_id || f.id == t.foundation_b_id)
                .map(|f| {
                    let support = if f.supported_building_id.is_empty() { document.buildings.first().map(|b| b.id.clone()).unwrap_or_default() } else { f.supported_building_id.clone() };
                    weight_need(document, &support, &f.id, &id_sel("foundations", &f.id))
                })
                .collect();
            report.push(require(c, &weights).build());
        }
        (Some(_), false) => {}
    }
    let d = CheckResult::assess(format!("en1998.5.{}.displacement", t.id), "DIN EN 1998-5", clause(), SubjectRef::new(&t.id, format!("{path}.displacementLimit"), lc(&t.id, &t.id)), lc("Tie beam relative displacement", "Relative Verschiebung des Fundamentbalkens")).annex(annex);
    let source = t.displacement_limit_source.trim();
    let basis = [
        Need::new(&t.id, &path, "displacementLimit", "admissible relative displacement", "zulässige Relativverschiebung", t.displacement_limit),
        Need::new(&t.id, &path, "displacementLimitSource", "source of the admissible displacement", "Quelle der zulässigen Verschiebung", if source.is_empty() { 0.0 } else { 1.0 }),
    ];
    let mut d = d.utilization(q_len(t.relative_displacement.abs()), floor_limit(q_len(t.displacement_limit))).explanation(lc(
        &format!("d={:.4} m between the footings against the entered limit {:.4} m, source “{source}”, over the span {:.2} m; the program does not check the source", t.relative_displacement, t.displacement_limit, t.span),
        &format!("d={} m zwischen den Fundamenten gegen die eingegebene Grenze {} m, Quelle „{source}“, auf der Spannweite {} m; das Programm prüft die Quelle nicht", semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", t.relative_displacement)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", t.displacement_limit)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", t.span))),
    ));
    if !basis.iter().all(Need::is_met) {
        d = open(d, &basis);
    } else if t.relative_displacement.abs() > t.displacement_limit {
        d = d.remedy(Remedy::advisory(SubjectRef::new(&t.id, format!("{path}.relativeDisplacement"), lc("Relative displacement", "Relativverschiebung")), lc("Reduce the relative displacement of the footings, or design the tie beam for the larger one and enter the limit with its source.", "Relativverschiebung der Fundamente verringern oder den Fundamentbalken für die größere bemessen und die Grenze mit ihrer Quelle eingeben.")));
    } else {
        d = confirm(d, &[Need::new(&t.id, &path, "relativeDisplacement", "relative ground displacement of the two footings", "relative Bodenverschiebung der beiden Fundamente", t.relative_displacement.abs())]);
    }
    report.push(d.build());
}

/// 🪨️ First layer beside the governing one of a slope, with the depth of its top, that a circle of the search can reach and that is softer by its shear wave velocity or its blow count, or has neither value to compare: the slope check knows the strength of one soil only.
fn softer_layer<'a>(document: &'a En1998Snapshot, sl: &En1998Slope) -> Option<(&'a semio_s_artifact_norm_en1998_model::En1998SoilLayer, f64)> {
    let governing = document.soil_layers.iter().find(|layer| layer.id == sl.governing_layer_id)?;
    let reach = (1.0 + part_5::SLOPE_DEPTH_BELOW_TOE) * sl.height;
    let mut top = 0.0;
    document.soil_layers.iter().filter(|layer| layer.foundation_id == governing.foundation_id).find_map(|layer| {
        let from = top;
        top += layer.thickness_m.max(0.0);
        let pairs = [(layer.shear_wave_velocity_m_s, governing.shear_wave_velocity_m_s), (layer.n1_60, governing.n1_60)];
        let mut known = pairs.iter().filter(|(own, other)| *own > 0.0 && *other > 0.0).peekable();
        let softer = known.peek().is_none() || known.any(|(own, other)| own < other);
        (layer.id != governing.id && from < reach && layer.thickness_m > 0.0 && softer).then_some((layer, from))
    })
}

fn check_slope(report: &mut CheckReport, annex: AnnexChoice, document: &En1998Snapshot, sl: &En1998Slope, gamma_i: f64, a_g: f64, s: f64, action: &[&'static str]) {
    use semio_s_plugin_norm_compliance::CheckStatus;
    let path = id_sel("slopes", &sl.id);
    let clause = || ClauseId::new("EN 1998-5", "5", "4.1.3.3");
    let Some(forces) = part_5::slope_forces(document, sl, annex, a_g * gamma_i, s) else {
        let ids: Vec<String> = document.soil_layers.iter().map(|l| l.id.clone()).collect();
        let options = if ids.is_empty() { vec![format!("{}-missing", sl.governing_layer_id)] } else { ids };
        report.push(CheckResult::assess(format!("en1998.5.{}.slope", sl.id), "DIN EN 1998-5", clause(), SubjectRef::new(&sl.id, format!("{path}.governingLayerId"), lc(&sl.id, &sl.id)), lc("Seismic slope stability", "Seismische Böschungsstandsicherheit")).status(CheckStatus::Fail).annex(annex).explanation(lc(&format!("The governing layer {} is not a soil layer: the unit weight of the slope is unknown.", sl.governing_layer_id), &format!("Die maßgebende Schicht {} ist keine Bodenschicht: die Wichte der Böschung ist unbekannt.", sl.governing_layer_id))).remedy(Remedy::one_of(SubjectRef::new(&sl.id, format!("{path}.governingLayerId"), lc("Governing soil layer", "Maßgebende Bodenschicht")), options, lc("Set the governing layer to one of the existing soil layers.", "Die maßgebende Schicht auf eine der vorhandenen Bodenschichten setzen."))).build());
        return;
    };
    let avg_id = if document.site.en_spectrum_type == EnSpectrumType::Type2 { "ndp.en1998.vertical-spectrum.avg-ratio-type2" } else { "ndp.en1998.vertical-spectrum.avg-ratio" };
    let least = semio_s_plugin_norm_compliance::ndp_number("ndp.en1998.en5.slope.min-safety-factor", annex);
    let ids = ["ndp.en1998.en5.slope.min-safety-factor", "ndp.en1998.en5.slope.horizontal-factor", avg_id, "ndp.en1998.en5.vertical-force.threshold", "ndp.en1998.en5.vertical-force.ratio-high", "ndp.en1998.en5.vertical-force.ratio-low", "ndp.en1997.m2.phi", "ndp.en1997.m2.c"];
    let (gamma_phi, gamma_c, topographic, share) = (forces.gamma_phi, forces.gamma_c, forces.topographic, forces.vertical_share);
    let subject = SubjectRef::new(&sl.id, format!("{path}.frictionAngle"), lc(&sl.id, &sl.id));
    let title = lc("Seismic slope stability", "Seismische Böschungsstandsicherheit");
    let mut needs = vec![
        Need::new(&sl.id, &path, "height", "height of the slope", "Höhe der Böschung", sl.height),
        Need::new(&sl.id, &path, "angle", "angle of the slope", "Winkel der Böschung", sl.angle),
        Need::new(&sl.governing_layer_id, &id_sel("soilLayers", &sl.governing_layer_id), "unitWeightNM3", "unit weight of the governing layer", "Wichte der maßgebenden Schicht", forces.unit_weight_n_m3),
    ];
    if sl.cohesion <= 0.0 {
        needs.push(Need::new(&sl.id, &path, "frictionAngle", "friction angle of the soil (or a cohesion)", "Reibungswinkel des Bodens (oder eine Kohäsion)", sl.friction_angle));
    }
    if !needs.iter().all(Need::is_met) {
        report.push(open(CheckResult::assess(format!("en1998.5.{}.slope", sl.id), "DIN EN 1998-5", clause(), subject, title), &needs).annex(annex).ndps(&ids).ndps(action).build());
        return;
    }
    let result = part_5::slope_result(&forces, sl, sl.height, sl.angle, sl.friction_angle);
    let Some(fos) = result.least() else {
        report.push(CheckResult::assess(format!("en1998.5.{}.slope", sl.id), "DIN EN 1998-5", clause(), subject, title).status(CheckStatus::Pass).annex(annex).ndps(&ids).ndps(action).explanation(with_soil_factor_note(lc("No circle develops a driving moment: the slope is stable under the pseudo-static forces.", "Kein Kreis entwickelt ein treibendes Moment: die Böschung ist unter den pseudostatischen Kräften standsicher."), action)).build());
        return;
    };
    let (cx, cz, cr) = result.critical.as_ref().map_or((f64::NAN, f64::NAN, f64::NAN), |(c, _)| (c.xc, c.yc, c.r));
    let given = result.fixed.as_ref().map(|(_, f)| *f);
    let mut c = CheckResult::assess(format!("en1998.5.{}.slope", sl.id), "DIN EN 1998-5", clause(), subject, title).minimum(q_dim(fos), q_dim(least)).annex(annex).ndps(&ids).ndps(action).explanation(with_soil_factor_note(lc(
        &format!("F_s={fos:.3} against {least} (Bishop, M2 γ_φ={gamma_phi:.2}, γ_c={gamma_c:.2}) under F_H={:.3} W and F_V=±{share:.2} F_H with S_T={topographic:.2}; given circle {}, critical circle centre ({cx:.2}, {cz:.2}) m, radius {cr:.2} m; dry slope of one soil, circles down to one slope height below the toe", forces.pseudostatic.horizontal, given.map_or("without sliding mass".to_owned(), |f| format!("F_s={f:.3}"))),
        &format!("F_s={} gegen {least} (Bishop, M2 γ_φ={}, γ_c={}) unter F_H={} W und F_V=±{} F_H mit S_T={}; gegebener Kreis {}, kritischer Kreis Mittelpunkt ({}; {}) m, Radius {} m; trockene Böschung aus einem Boden, Kreise bis eine Böschungshöhe unter den Fuß", semio_s_plugin_norm_compliance::german_number(format_args!("{fos:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{gamma_phi:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{gamma_c:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", forces.pseudostatic.horizontal)), semio_s_plugin_norm_compliance::german_number(format_args!("{share:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{topographic:.2}")), given.map_or("ohne Gleitmasse".to_owned(), |f| format!("F_s={}", semio_s_plugin_norm_compliance::german_number(format_args!("{f:.3}")))), semio_s_plugin_norm_compliance::german_number(format_args!("{cx:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{cz:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{cr:.2}")), least = semio_s_plugin_norm_compliance::german_number(least)),
    ), action));
    let stable = |height: f64, angle: f64, phi: f64| part_5::slope_result(&forces, sl, height, angle, phi).least().is_none_or(|f| f >= least);
    let water = document.foundations.iter().find(|f| f.id == document.soil_layers.iter().find(|l| l.id == sl.governing_layer_id).map_or("", |l| l.foundation_id.as_str())).filter(|f| f.liq_magnitude > 0.0 || f.liq_water_depth_m > 0.0).map(|f| f.liq_water_depth_m);
    if fos >= least {
        let mut reasons: Vec<LocalizedCopy> = Vec::new();
        if let Some(depth) = water.filter(|depth| *depth < sl.height) {
            reasons.push(lc(&format!("F_s = {fos:.3} holds for a dry slope, but the ground water of the governing layer stands {depth:.2} m below the surface, within the slope height of {:.2} m.", sl.height), &format!("F_s = {} gilt für eine trockene Böschung, das Grundwasser der maßgebenden Schicht steht aber {} m unter Gelände, innerhalb der Böschungshöhe von {} m.", semio_s_plugin_norm_compliance::german_number(format_args!("{fos:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{depth:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", sl.height)))));
        }
        if let Some((layer, top)) = softer_layer(document, sl) {
            reasons.push(lc(&format!("F_s = {fos:.3} holds for one soil, but layer {} at {top:.2} m below the surface is softer than the governing layer, or their stiffness cannot be compared, and circles through it are not calculated.", layer.id), &format!("F_s = {} gilt für einen einheitlichen Boden, die Schicht {} in {} m Tiefe ist aber weicher als die maßgebende Schicht, oder ihre Steifigkeit ist nicht vergleichbar, und Kreise durch sie sind nicht berechnet.", semio_s_plugin_norm_compliance::german_number(format_args!("{fos:.3}")), layer.id, semio_s_plugin_norm_compliance::german_number(format_args!("{top:.2}")))));
        }
        if !reasons.is_empty() {
            let joined = |pick: fn(&LocalizedCopy) -> &str| reasons.iter().map(pick).collect::<Vec<_>>().join(" ");
            c = outside_model(c, lc(&joined(|reason| &reason.en), &joined(|reason| &reason.de)));
        }
    }
    if fos < least {
        if let Some(phi) = least_passing(sl.friction_angle, 89.0, |phi| stable(sl.height, sl.angle, phi)) {
            c = c.remedy(Remedy::at_least(SubjectRef::new(&sl.id, format!("{path}.frictionAngle"), lc("Friction angle", "Reibungswinkel")), Quantity::new(QuantityKind::Dimensionless, sl.friction_angle), Quantity::new(QuantityKind::Dimensionless, phi), lc(&format!("Raise the friction angle to {phi:.1} degrees."), &format!("Reibungswinkel auf {} Grad erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{phi:.1}"))))));
        }
        if let Some(negated) = least_passing(-sl.angle, -1.0, |x| stable(sl.height, -x, sl.friction_angle)) {
            c = c.remedy(Remedy::at_most(SubjectRef::new(&sl.id, format!("{path}.angle"), lc("Slope angle", "Böschungswinkel")), Quantity::new(QuantityKind::Dimensionless, sl.angle), Quantity::new(QuantityKind::Dimensionless, -negated), lc(&format!("Flatten the slope to at most {:.1} degrees.", -negated), &format!("Böschung auf höchstens {} Grad abflachen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", -negated))))));
        }
    }
    report.push(c.build());
}

pub(super) fn evaluate_towers(report: &mut CheckReport, document: &En1998Snapshot, annex_params: &AnnexParams, gamma_i: f64, a_g: f64, s: f64, tb: f64, tc: f64, td: f64, scope: Scope<'_>) {
    let annex = annex_params.choice();
    if document.towers.is_empty() && scope.part("towers-na") {
        report.push(CheckResult::assess("en1998.6.na", "DIN EN 1998-6", ClauseId::new("EN 1998-6", "6", "4.3"), SubjectRef::whole(lc("Towers", "Türme")), lc("Tower checks", "Turmnachweise")).not_applicable(lc("No towers in the subject.", "Keine Türme im Gegenstand.")).annex(annex).build());
        return;
    }
    for (_, t) in document.towers.iter().enumerate().filter(|(index, _)| scope.admits("towers", *index)).inspect(|_| isolate()) {
        let q = part_6::tower_behaviour_factor(t.q_nominal, t.is_chimney);
        let (mass, mass_ndps) = record_ndp_reads(|| part_1::entity_seismic_mass_kg(t.permanent_gk_n, &t.variables, false, t.correlated_occupancy));
        let ground = Ground { a_g, s, tb, tc, td, gamma_i, ndps: [action_ndps(annex_params, || part_1::gamma_i(document.site.importance_class)), mass_ndps].concat() };
        let t_read = tower_period(report, annex, t, mass, tc);
        check_tower_modal(report, annex, t, mass, &ground, q);
        let s_d = part_1::design_spectrum_at(a_g, gamma_i, s, tb, tc, td, q, t_read);
        let v = part_6::tower_base_shear_n(part_6::cantilever_force_factor(), s_d, mass);
        let m_ed = part_6::tower_overturning_moment_nm(v, t.height_m);
        let path = id_sel("towers", &t.id);
        let mut c = CheckResult::assess(format!("en1998.6.{}.overturning", t.id), "DIN EN 1998-6", ClauseId::new("EN 1998-6", "6", "4.3.2"), SubjectRef::new(&t.id, format!("{path}.mRdNm"), lc(&t.id, &t.id)), lc("Tower overturning moment", "Turm-Kippmoment")).utilization(q_mom(m_ed), floor_limit(q_mom(t.m_rd_nm))).annex(annex).ndps(&ground.ndps).explanation(with_soil_factor_note(lc(
                &format!("V={v:.0} N, Med={m_ed:.0} Nm, Mrd={:.0} Nm; second-order moments of the leaning weight (EN 1998-6 4.7) are not included", t.m_rd_nm),
                &format!("V={v:.0} N, M_Ed={m_ed:.0} Nm, M_Rd={:.0} Nm; Momente nach Theorie II. Ordnung aus der Schiefstellung (EN 1998-6 4.7) sind nicht enthalten", t.m_rd_nm),
            ), &ground.ndps));
        if m_ed > t.m_rd_nm {
            c = c.remedy(Remedy::at_least(SubjectRef::new(&t.id, format!("{path}.mRdNm"), lc("M_Rd", "M_Rd")), q_mom(t.m_rd_nm), q_mom(m_ed), lc("Increase overturning resistance.", "Kippwiderstand erhöhen.")));
        }
        let needs = [Need::new(&t.id, &path, "permanentGkN", "permanent load of the tower", "ständige Last des Turms", t.permanent_gk_n), Need::new(&t.id, &path, "heightM", "height of the tower", "Höhe des Turms", t.height_m)];
        report.push(require(c, &needs).build());
    }
}

pub fn evaluate(document: &En1998Snapshot) -> CheckReport {
    check_full_seismic(document)
}

fn check_wall_thrust(report: &mut CheckReport, annex: AnnexChoice, document: &En1998Snapshot, w: &En1998RetainingWall, gamma_i: f64, a_g: f64, s: f64, action: &[&'static str]) {
    use semio_s_plugin_norm_compliance::{ndp_common, ndp_number};
    let path = id_sel("retainingWalls", &w.id);
    let k_h = part_5::horizontal_seismic_coefficient(a_g * gamma_i, s, w.r);
    let avg_id = if document.site.en_spectrum_type == EnSpectrumType::Type2 { "ndp.en1998.vertical-spectrum.avg-ratio-type2" } else { "ndp.en1998.vertical-spectrum.avg-ratio" };
    let avg = ndp_common(avg_id);
    let share = part_5::vertical_force_ratio(avg, ndp_number("ndp.en1998.en5.vertical-force.threshold", annex), ndp_number("ndp.en1998.en5.vertical-force.ratio-high", annex), ndp_number("ndp.en1998.en5.vertical-force.ratio-low", annex));
    let water = Water { height_m: w.water_height_m, saturated_unit_weight: w.saturated_gamma, permeable: w.permeability_m_s >= ndp_number("ndp.en1998.en5.annex-e.permeability-limit", annex) };
    let interface = Interface::vertical(w.phi_deg, 0.0);
    let reduction = lc(
        &if w.r > part_5::WALL_R_MAX { format!(" The entered r = {:.2} counts as {:.0}, the largest value of EN 1998-5 Table 7.1.", w.r, part_5::WALL_R_MAX) } else if w.r > 1.0 { format!(" r = {:.2} needs a wall that may move accordingly.", w.r) } else { String::new() },
        &if w.r > part_5::WALL_R_MAX { format!(" Der eingegebene Beiwert r = {} zählt als {:.0}, der größte Wert der EN 1998-5 Tabelle 7.1.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", w.r)), part_5::WALL_R_MAX) } else if w.r > 1.0 { format!(" r = {} setzt eine Wand voraus, die sich entsprechend verschieben darf.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", w.r))) } else { String::new() },
    );
    let ndps = [avg_id, "ndp.en1998.en5.vertical-force.threshold", "ndp.en1998.en5.vertical-force.ratio-high", "ndp.en1998.en5.vertical-force.ratio-low", "ndp.en1998.en5.annex-e.permeability-limit"];
    let subject = SubjectRef::new(&w.id, format!("{path}.hRdNPerM"), lc(&w.id, &w.id));
    let title = lc("Retaining wall thrust", "Stützwandschub");
    let needs = [
        Need::new(&w.id, &path, "heightM", "height of the wall", "Höhe der Wand", w.height_m),
        Need::new(&w.id, &path, "phiDeg", "friction angle of the backfill", "Reibungswinkel der Hinterfüllung", w.phi_deg),
        Need::new(&w.id, &path, "soilGamma", "unit weight of the backfill", "Wichte der Hinterfüllung", w.soil_gamma),
    ];
    if !needs.iter().all(Need::is_met) {
        let entered = |phi_deg: f64| thrust(Side::Active, &Interface::vertical(phi_deg, 0.0), w.soil_gamma, w.height_m, water, Acceleration { kh: k_h, kv: share * k_h });
        let least = if w.phi_deg > 0.0 { entered(w.phi_deg).map_or(0.0, |l| l.total()) } else { entered(45.0).map_or(0.0, |l| l.water()) };
        if least.is_nan() || least <= w.h_rd_n_per_m {
            report.push(open(CheckResult::assess(format!("en1998.5.{}.thrust", w.id), "DIN EN 1998-5", ClauseId::new("EN 1998-5", "5", "E.2"), subject, title), &needs).annex(annex).ndps(&ndps).ndps(action).build());
            return;
        }
    }
    let Some(load) = thrust(Side::Active, &interface, w.soil_gamma, w.height_m, water, Acceleration { kh: k_h, kv: share * k_h }) else {
        let required = (1..=40).map(|i| w.r + 0.05 * f64::from(i)).filter(|r| *r <= part_5::WALL_R_MAX).find(|r| thrust(Side::Active, &interface, w.soil_gamma, w.height_m, water, Acceleration { kh: part_5::horizontal_seismic_coefficient(a_g * gamma_i, s, *r), kv: share * part_5::horizontal_seismic_coefficient(a_g * gamma_i, s, *r) }).is_some());
        let target = SubjectRef::new(&w.id, format!("{path}.r"), lc("Factor r", "Beiwert r"));
        let remedy = match required {
            Some(required) => Remedy::at_least(target, Quantity::new(QuantityKind::Dimensionless, w.r), Quantity::new(QuantityKind::Dimensionless, required), lc(&format!("Raise the factor r to {required:.2} so that k_h leaves a limit equilibrium; the wall must be able to move accordingly."), &format!("Beiwert r auf {} erhöhen, damit k_h ein Grenzgleichgewicht zulässt; die Wand muss sich entsprechend verschieben dürfen.", semio_s_plugin_norm_compliance::german_number(format_args!("{required:.2}"))))),
            None => Remedy::advisory(target, lc("No factor r of the standard leaves a limit equilibrium: use a backfill with a larger friction angle or another wall.", "Kein Beiwert r der Norm lässt ein Grenzgleichgewicht zu: Hinterfüllung mit größerem Reibungswinkel oder andere Wand wählen.")),
        };
        report.push(CheckResult::assess(format!("en1998.5.{}.thrust", w.id), "DIN EN 1998-5", ClauseId::new("EN 1998-5", "5", "E.2"), subject, title).status(semio_s_plugin_norm_compliance::CheckStatus::Fail).annex(annex).ndps(&ndps).ndps(action).explanation(with_soil_factor_note(lc(
            &format!("k_h={k_h:.3} with k_v={:.3} leaves no limit equilibrium of the backfill (θ > φ′): the Mononobe-Okabe thrust does not exist.", share * k_h),
            &format!("k_h={} mit k_v={} lässt kein Grenzgleichgewicht der Hinterfüllung zu (θ > φ′): der Mononobe-Okabe-Erddruck existiert nicht.", semio_s_plugin_norm_compliance::german_number(format_args!("{k_h:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", share * k_h))),
        ), action)).remedy(remedy).build());
        return;
    };
    let h_ed = load.total();
    let mut c = CheckResult::assess(format!("en1998.5.{}.thrust", w.id), "DIN EN 1998-5", ClauseId::new("EN 1998-5", "5", "E.2"), subject, title).utilization(q_force(h_ed), floor_limit(q_force(w.h_rd_n_per_m))).annex(annex).ndps(&ndps).ndps(action).explanation(with_soil_factor_note(lc(
        &format!("H_Ed={h_ed:.0} N/m (soil {:.0}, water {:.0}) from k_h={k_h:.3}, k_v={:.3}, K_AE={:.3}, H_Rd={:.0} N/m. The inertia k_h·W of the wall itself is not included, because its weight is not entered: H_Rd must be what is left after it.{}", load.soil, load.water(), share * k_h, load.coefficient, w.h_rd_n_per_m, reduction.en),
        &format!("H_Ed={h_ed:.0} N/m (Boden {:.0}, Wasser {:.0}) aus k_h={}, k_v={}, K_AE={}, H_Rd={:.0} N/m. Die Trägheitskraft k_h·W der Wand selbst ist nicht enthalten, weil ihr Gewicht nicht eingegeben ist: H_Rd muss der danach verbleibende Widerstand sein.{}", load.soil, load.water(), semio_s_plugin_norm_compliance::german_number(format_args!("{k_h:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", share * k_h)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", load.coefficient)), w.h_rd_n_per_m, reduction.de),
    ), action));
    if h_ed > w.h_rd_n_per_m {
        c = c.remedy(Remedy::at_least(SubjectRef::new(&w.id, format!("{path}.hRdNPerM"), lc("H_Rd", "H_Rd")), q_force(w.h_rd_n_per_m), q_force(h_ed), lc("Increase wall sliding resistance.", "Wand-Gleitwiderstand erhöhen.")));
    } else {
        c = c.status(CheckStatus::UnverifiedBasis);
    }
    report.push(c.build());
    if w.water_height_m > 0.0 {
        let wet = w.water_height_m.min(w.height_m);
        let mut water_check = CheckResult::assess(format!("en1998.5.{}.water", w.id), "DIN EN 1998-5", ClauseId::new("EN 1998-5", "5", "E.8"), SubjectRef::new(&w.id, format!("{path}.waterHeightM"), lc(&w.id, &w.id)), lc("Hydrostatic and hydrodynamic water thrust", "Hydrostatischer und hydrodynamischer Wasserschub")).utilization(q_force(load.water()), floor_limit(q_force(w.h_rd_n_per_m))).annex(annex).ndps(&ndps).ndps(action).explanation(lc(
            &format!("{} backfill, water height {wet:.2} m: hydrostatic {:.0} N/m, Westergaard {:.0} N/m (7/12 k_h γ_w H² acting at {:.2} m above the base) against H_Rd={:.0} N/m", if water.permeable { "Permeable" } else { "Low permeability" }, load.water_static, load.water_dynamic, WESTERGAARD_ARM * wet, w.h_rd_n_per_m),
            &format!("{}e Hinterfüllung, Wasserhöhe {} m: hydrostatisch {:.0} N/m, Westergaard {:.0} N/m (7/12 k_h γ_w H² in {} m über der Sohle) gegen H_Rd={:.0} N/m", if water.permeable { "Durchlässig" } else { "Gering durchlässig" }, semio_s_plugin_norm_compliance::german_number(format_args!("{wet:.2}")), load.water_static, load.water_dynamic, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", WESTERGAARD_ARM * wet)), w.h_rd_n_per_m),
        ));
        if load.water() > w.h_rd_n_per_m {
            water_check = water_check.remedy(Remedy::at_most(SubjectRef::new(&w.id, format!("{path}.waterHeightM"), lc("Retained water height", "Angestaute Wasserhöhe")), Quantity::length_m(w.water_height_m), Quantity::length_m(wet * (w.h_rd_n_per_m / load.water()).sqrt()), lc("Lower the retained water, for example by drainage.", "Das angestaute Wasser absenken, zum Beispiel durch Dränung.")));
        }
        report.push(water_check.build());
    }
}
