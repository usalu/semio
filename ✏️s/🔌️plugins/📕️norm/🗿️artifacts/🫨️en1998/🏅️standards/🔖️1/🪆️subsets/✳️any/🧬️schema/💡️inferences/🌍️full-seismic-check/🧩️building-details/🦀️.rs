//! 🧩️ Building details: geometry-derived regularity, seismic joint, non-structural element and capacity design checks, and the v_s,30 ground classification of the site. See [`super`].

use super::*;
use semio_s_plugin_norm_compliance::record_ndp_reads;

type Building = semio_s_artifact_norm_en1998_model::En1998Building;

fn status_of(ok: bool) -> semio_s_plugin_norm_compliance::CheckStatus {
    if ok { semio_s_plugin_norm_compliance::CheckStatus::Pass } else { semio_s_plugin_norm_compliance::CheckStatus::Fail }
}

/// 🌍️ Checks the ground type derived by Table 3.1 from the site inputs (v_s,30, N_SPT, c_u, soft clay, liquefiable and alluvium fields) against the stated EN ground type or DE-NA ground combination; S1 and S2 have no spectrum letter and need a special study (EN 1998-1 3.1.2(4)).
pub(super) fn check_site_ground(report: &mut CheckReport, document: &En1998Snapshot, annex: AnnexChoice) {
    let (v, source) = part_1::effective_v_s30(document);
    let Some(derived) = part_1::ground_type_table_3_1(&part_1::ground_inputs_of_site(&document.site, v)) else { return };
    let class = derived.spectrum_letter();
    let (stated, path) = if matches!(annex, AnnexChoice::De) {
        (format!("{:?}", na_de::GroundCombo::from(document.site.de_ground_combo)).chars().next().unwrap_or('?'), "site.deGroundCombo")
    } else {
        (document.site.en_ground_type.letter(), "site.enGroundType")
    };
    let ok = class.is_none() || class == Some(stated);
    let name = derived.name();
    let mut check = CheckResult::assess(
        "en1998.site.groundClass",
        "DIN EN 1998-1",
        ClauseId::new("EN 1998-1", "1", "3.1.2"),
        SubjectRef::new("", "site.vS30MS", lc("v_s,30", "v_s,30")),
        lc("Ground type from the site inputs (Table 3.1)", "Baugrundklasse aus den Standorteingaben (Tab. 3.1)"),
    )
    .status(if class.is_none() { semio_s_plugin_norm_compliance::CheckStatus::Warning } else { status_of(ok) })
    .annex(annex)
    .ndps(&part_1::GROUND_NDP_IDS)
    .explanation(lc(
        &format!("v_s,30 = {v:.0} m/s ({}), N_SPT = {:.0}, c_u = {:.0} kPa give ground type {name}; stated class {stated}{}", match &source { part_1::GroundSource::FoundationLayers { foundation_id } => format!("soil layers of {foundation_id}"), part_1::GroundSource::Site => "site input".to_owned() }, document.site.n_spt, document.site.c_u_kpa, if class.is_none() { "; no spectrum letter, special study required" } else { "" }),
        &format!("v_s,30 = {v:.0} m/s ({}), N_SPT = {:.0}, c_u = {:.0} kPa ergeben Baugrundklasse {name}; angegebene Klasse {stated}{}", match &source { part_1::GroundSource::FoundationLayers { foundation_id } => format!("Bodenschichten von {foundation_id}"), part_1::GroundSource::Site => "Standorteingabe".to_owned() }, document.site.n_spt, document.site.c_u_kpa, if class.is_none() { "; kein Spektrumbuchstabe, Sonderuntersuchung erforderlich" } else { "" }),
    ));
    if !ok {
        let letter = class.unwrap_or('?');
        let options: Vec<String> = if matches!(annex, AnnexChoice::De) {
            ["A-R", "B-R", "C-R", "B-T", "C-T", "C-S"].iter().filter(|c| c.starts_with(letter)).map(|c| (*c).to_string()).collect()
        } else {
            vec![letter.to_string()]
        };
        let target = SubjectRef::new("", path, lc("Ground class", "Baugrundklasse"));
        check = check.remedy(if options.is_empty() {
            Remedy::advisory(target, lc(&format!("The DIN EN 1998-1/NA ground combinations cover the classes A, B and C only; ground type {letter} has none, so the site inputs need a special study or a correction."), &format!("Die Baugrundkombinationen der DIN EN 1998-1/NA umfassen nur die Klassen A, B und C; für Baugrundklasse {letter} gibt es keine, daher ist eine Sonderuntersuchung oder eine Korrektur der Standorteingaben nötig.")))
        } else { Remedy::one_of(
            target,
            options,
            lc("Choose the ground class that matches the site inputs or correct them (boundary values take the lower class).", "Baugrundklasse passend zu den Standorteingaben wählen oder diese korrigieren (Grenzwerte gehören zur unteren Klasse)."),
        ) });
    }
    report.push(check.build());
}

/// 🎖️ Reports the importance factor γ_I of the site (EN 1998-1 4.2.5, Table 4.3) and the reduction factor ν of the damage limitation used by the building against the recommended value of the importance class (SEI-10).
pub(super) fn check_importance(report: &mut CheckReport, annex: AnnexChoice, gamma_i: f64, building: &Building, bid: &str, bpath: &str, blabel: &LocalizedCopy, action: &[&'static str]) {
    let (id, classes) = if gamma_i >= 1.2 - 1e-9 { ("ndp.en1998.en1.importance.nu-iii-iv", "III, IV") } else { ("ndp.en1998.en1.importance.nu-i-ii", "I, II") };
    let recommended = semio_s_plugin_norm_compliance::ndp_number(id, annex);
    let differs = (building.nu - recommended).abs() > 1e-9;
    report.push(
        CheckResult::assess(format!("en1998.1.{bid}.importance"), "DIN EN 1998-1", ClauseId::new("EN 1998-1", "1", "4.2.5"), SubjectRef::new(bid, format!("{bpath}.nu"), blabel.clone()), lc("Importance class: γ_I and damage limitation factor ν", "Bedeutungskategorie: γ_I und Abminderungsbeiwert ν der Schadensbegrenzung"))
            .informative(q_dim(gamma_i))
            .annex(annex)
            .explanation(lc(
                &format!("γ_I = {gamma_i:.2} (importance classes {classes}); ν = {:.2}, recommended {recommended:.2}{}", building.nu, if differs { " (differs, e.g. by a national choice)" } else { "" }),
                &format!("γ_I = {} (Bedeutungskategorien {classes}); ν = {}, empfohlen {}{}", semio_s_plugin_norm_compliance::german_number(format_args!("{gamma_i:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", building.nu)), semio_s_plugin_norm_compliance::german_number(format_args!("{recommended:.2}")), if differs { " (weicht ab, z. B. durch nationale Festlegung)" } else { "" }),
            ))
            .ndp(id)
            .ndps(&ndps_ending(action, &[".i", ".ii", ".iii", ".iv"]))
            .build(),
    );
}

/// 🧩️ Checks the plan and elevation geometry, the joint to the next building, the non-structural element and the capacity design node of one building.
#[allow(clippy::too_many_arguments)]
pub(super) fn check_building_details(
    annex: AnnexChoice,
    report: &mut CheckReport,
    gamma_i: f64,
    a_g: f64,
    s: f64,
    building: &Building,
    next: Option<&Building>,
    has_joints: bool,
    bid: &str,
    bpath: &str,
    blabel: &LocalizedCopy,
    t1: part_1::Periods,
    action: &[&'static str],
) {
    check_importance(report, annex, gamma_i, building, bid, bpath, blabel, action);
    let total_height: f64 = building.storeys.iter().map(|x| x.height_m).sum();
    let plan_needs = [Need::new(bid, bpath, "planWidthM", "plan width Lx", "Grundrissbreite Lx", building.plan_width_m), Need::new(bid, bpath, "planLengthM", "plan length Ly", "Grundrisslänge Ly", building.plan_length_m)];
    let ((slender_max, slender), slender_ndps) = record_ndp_reads(|| (semio_s_plugin_norm_compliance::ndp_common("ndp.en1998.en1.plan.slenderness-max"), part_1::plan_slenderness_utilization(building.plan_width_m, building.plan_length_m)));
    let (recess, recess_ndps) = record_ndp_reads(|| part_1::plan_envelope_utilization(building.plan_envelope_gap_ratio));
    let ((setback_max, setback), setback_ndps) = record_ndp_reads(|| (semio_s_plugin_norm_compliance::ndp_common("ndp.en1998.en1.elevation.setback-max"), part_1::setback_utilization(building.setback_ratio)));
    let geometry = [
        (format!("en1998.1.{bid}.plan.slenderness"), "4.2.3.2", slender, "planWidthM", lc("Plan slenderness λ = Lmax / Lmin ≤ 4", "Grundrissschlankheit λ = Lmax / Lmin ≤ 4"), lc("Shorten the longer plan side or separate the building by a seismic joint.", "Längere Grundrissseite kürzen oder das Gebäude durch eine Erdbebenfuge trennen.")),
        (format!("en1998.1.{bid}.plan.envelope"), "4.2.3.2", recess, "planEnvelopeGapRatio", lc("Plan recess: area outside the outline within the convex envelope ≤ 5 %", "Grundrissaussparung: Fläche zwischen Grundriss und konvexer Hülle ≤ 5 %"), lc("Reduce the recess or re-entrant corner so that it stays within 5 % of the floor area.", "Aussparung oder einspringende Ecke auf höchstens 5 % der Geschossfläche verkleinern.")),
        (format!("en1998.1.{bid}.elevation.setback"), "4.2.3.3", setback, "setbackRatio", lc("Set-back per floor ≤ 20 % of the plan dimension below", "Rücksprung je Geschoss ≤ 20 % der darunterliegenden Grundrissabmessung"), lc("Reduce the set-back to at most 20 % of the plan dimension below.", "Rücksprung auf höchstens 20 % der darunterliegenden Grundrissabmessung verringern.")),
    ];
    for (check_id, clause, util, field, title, action) in geometry {
        let mut check = CheckResult::assess(
            check_id,
            "DIN EN 1998-1",
            ClauseId::new("EN 1998-1", "1", clause),
            SubjectRef::new(bid, format!("{bpath}.{field}"), blabel.clone()),
            title,
        )
        .utilization(q_dim(util.min(1e9)), q_dim(1.0))
        .annex(annex)
        .explanation(lc(&format!("utilisation {util:.3} (limit 1)"), &format!("Ausnutzung {} (Grenze 1)", semio_s_plugin_norm_compliance::german_number(format_args!("{util:.3}")))));
        if util > 1.0 && field != "planWidthM" {
            let current = if field == "planEnvelopeGapRatio" { building.plan_envelope_gap_ratio } else { building.setback_ratio };
            check = check.remedy(Remedy::at_most(SubjectRef::new(bid, format!("{bpath}.{field}"), lc("Geometry ratio", "Geometrieanteil")), q_dim(current), q_dim(if field == "planEnvelopeGapRatio" { 0.05 } else { setback_max }), action));
        } else if util > 1.0 {
            let (long_field, long_value) = if building.plan_width_m >= building.plan_length_m { ("planWidthM", building.plan_width_m) } else { ("planLengthM", building.plan_length_m) };
            check = check.remedy(Remedy::at_most(SubjectRef::new(bid, format!("{bpath}.{long_field}"), lc("Longer plan side", "Längere Grundrissseite")), q_len(long_value), q_len(slender_max * building.plan_width_m.min(building.plan_length_m)), action));
        }
        report.push(match field {
            "planEnvelopeGapRatio" => check.ndps(&recess_ndps),
            "planWidthM" => open(check, &plan_needs).ndps(&slender_ndps),
            _ => check.ndps(&setback_ndps),
        }.build());
    }

    let derived_plan = slender <= 1.0 && recess <= 1.0;
    let derived_elevation = setback <= 1.0;
    let consistent = (!building.plan_regular || derived_plan) && (!building.elevation_regular || derived_elevation);
    let mut claim = CheckResult::assess(
        format!("en1998.1.{bid}.regularity.derived"),
        "DIN EN 1998-1",
        ClauseId::new("EN 1998-1", "1", "4.2.3"),
        SubjectRef::new(bid, format!("{bpath}.planRegular"), blabel.clone()),
        lc("Claimed regularity against the geometry", "Beanspruchte Regelmässigkeit gegen die Geometrie"),
    )
    .status(status_of(consistent))
    .annex(annex)
    .explanation(lc(
        &format!("geometry allows regular plan: {derived_plan}, regular elevation: {derived_elevation}; claimed plan {}, elevation {}", building.plan_regular, building.elevation_regular),
        &format!("Geometrie erlaubt regelmässigen Grundriss: {derived_plan}, regelmässigen Aufriss: {derived_elevation}; beansprucht Grundriss {}, Aufriss {}", building.plan_regular, building.elevation_regular),
    ));
    if building.plan_regular && !derived_plan {
        claim = claim.remedy(Remedy::exactly(SubjectRef::new(bid, format!("{bpath}.planRegular"), lc("Plan regularity", "Regelmässigkeit im Grundriss")), q_dim(1.0), q_dim(0.0), lc("The plan geometry is irregular: drop the regularity claim.", "Der Grundriss ist unregelmässig: Regelmässigkeitsanspruch fallen lassen.")));
    }
    if building.elevation_regular && !derived_elevation {
        claim = claim.remedy(Remedy::exactly(SubjectRef::new(bid, format!("{bpath}.elevationRegular"), lc("Elevation regularity", "Regelmässigkeit im Aufriss")), q_dim(1.0), q_dim(0.0), lc("The set-back is too large: drop the regularity claim.", "Der Rücksprung ist zu gross: Regelmässigkeitsanspruch fallen lassen.")));
    }
    if consistent && building.plan_regular {
        claim = open(claim, &plan_needs);
    }
    report.push(claim.ndps(&slender_ndps).ndps(&recess_ndps).ndps(&setback_ndps).build());

    if let Some(next) = next {
        let sway = |x: &Building, along_y: bool| x.storeys.iter().map(|st| if along_y { st.drift_y_m.abs() } else { st.drift_x_m.abs() }).sum::<f64>();
        let [in_x, in_y] = [false, true].map(|along_y| part_1::seismic_joint_gap_m(sway(building, along_y), sway(next, along_y)));
        let (required, axis) = if in_y > in_x { (in_y, "y") } else { (in_x, "x") };
        let mut check = CheckResult::assess(
            format!("en1998.1.{bid}.joint.gap"),
            "DIN EN 1998-1",
            ClauseId::new("EN 1998-1", "1", "4.4.2.7"),
            SubjectRef::new(bid, format!("{bpath}.jointGapM"), blabel.clone()),
            lc("Seismic joint d ≥ √(d₁² + d₂²)", "Erdbebenfuge d ≥ √(d₁² + d₂²)"),
        )
        .utilization(q_len(required), floor_limit(q_len(building.joint_gap_m)))
        .annex(annex)
        .explanation(lc(&format!("gap {:.3} m, required {required:.3} m from the displacements in {axis} next to {}, the next building in the list; the side on which it stands is not entered, so the larger direction counts", building.joint_gap_m, next.id), &format!("Fuge {} m, erforderlich {} m aus den Verschiebungen in {axis} neben {}, dem nächsten Gebäude der Liste; auf welcher Seite es steht, ist nicht eingegeben, daher zählt die grössere Richtung", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", building.joint_gap_m)), semio_s_plugin_norm_compliance::german_number(format_args!("{required:.3}")), next.id)));
        if required > building.joint_gap_m {
            let action = lc(&format!("Provide a seismic joint of at least {required:.3} m."), &format!("Erdbebenfuge von mindestens {} m vorsehen.", semio_s_plugin_norm_compliance::german_number(format_args!("{required:.3}"))));
            check = check.remedy(button_while(building.joint_gap_m > 0.0, Remedy::at_least(SubjectRef::new(bid, format!("{bpath}.jointGapM"), lc("Joint gap", "Fugenbreite")), q_len(building.joint_gap_m), q_len(required), action)));
        } else {
            let sides: Vec<_> = [building, next].into_iter().flat_map(|side| side.storeys.iter().map(move |storey| (side, storey))).collect();
            let first = sides.iter().position(|(_, storey)| storey.drift_x_m == 0.0 || storey.drift_y_m == 0.0);
            let drifts: Vec<Need> = sides
                .iter()
                .enumerate()
                .flat_map(|(index, (side, storey))| {
                    let (pair_en, pair_de) = if Some(index) == first { (format!(" for the joint between {} and {}, the next building in the list", building.id, next.id), format!(" für die Fuge zwischen {} und {}, dem nächsten Gebäude der Liste", building.id, next.id)) } else { Default::default() };
                    [("driftXM", "x", storey.drift_x_m), ("driftYM", "y", storey.drift_y_m)].map(|(field, axis, drift)| Need::new(&side.id, &format!("{}.storeys[id={}]", id_sel("buildings", &side.id), storey.id), field, &format!("design drift d_r,{axis} of storey {} of building {}{pair_en}", storey.id, side.id), &format!("Bemessungsverschiebung d_r,{axis} des Geschosses {} des Gebäudes {}{pair_de}", storey.id, side.id), drift.abs()))
                })
                .collect();
            check = open(check, &drifts);
        }
        let gap = Need::new(bid, bpath, "jointGapM", &format!("joint gap to {}, taken as the neighbour because it is the next building in the list", next.id), &format!("Fugenbreite zu {}, als Nachbar angesetzt, weil es das nächste Gebäude der Liste ist", next.id), building.joint_gap_m);
        report.push(confirm(check, &[gap]).build());
    }

    if building.nonstructural_weight_n <= 0.0 {
        let base = CheckResult::assess(format!("en1998.1.{bid}.nonstructural.force"), "DIN EN 1998-1", ClauseId::new("EN 1998-1", "1", "4.3.5.2"), SubjectRef::new(bid, format!("{bpath}.nonstructuralWeightN"), blabel.clone()), lc("Non-structural element: seismic force F_a against anchorage resistance", "Nichttragendes Bauteil: Erdbebenkraft F_a gegen Verankerungswiderstand"));
        let described = [building.nonstructural_height_m, building.nonstructural_period_s, building.nonstructural_resistance_n].iter().any(|v| *v > 0.0);
        report.push(if described { require(base, &[Need::new(bid, bpath, "nonstructuralWeightN", "weight W_a of the non-structural element", "Gewicht W_a des nichttragenden Bauteils", building.nonstructural_weight_n)]) } else { base.not_applicable(lc("No non-structural element is entered.", "Es ist kein nichttragendes Bauteil eingegeben.")) }.annex(annex).build());
    } else {
        let alpha = gamma_i * a_g / 9.81;
        let (least, least_ndps) = semio_s_plugin_norm_compliance::record_ndp_reads(|| semio_s_plugin_norm_compliance::ndp_common("ndp.en1998.en1.nonstructural.gamma-a-min"));
        let gamma_a = building.nonstructural_gamma_a.max(least);
        let force = |period_s: f64| [t1.x, t1.y].map(|t1| part_1::non_structural_force_n(alpha, s, building.nonstructural_height_m, total_height, period_s, t1, building.nonstructural_weight_n, gamma_a, building.nonstructural_q)).into_iter().fold(0.0, f64::max);
        let q_a = building.nonstructural_q.clamp(1.0, part_1::NON_STRUCTURAL_Q_MAX);
        let f_a = force(building.nonstructural_period_s);
        let least_force = if building.nonstructural_period_s > 0.0 { f_a } else { force(f64::INFINITY) };
        let mut check = CheckResult::assess(
            format!("en1998.1.{bid}.nonstructural.force"),
            "DIN EN 1998-1",
            ClauseId::new("EN 1998-1", "1", "4.3.5.2"),
            SubjectRef::new(bid, format!("{bpath}.nonstructuralResistanceN"), blabel.clone()),
            lc("Non-structural element: seismic force F_a against anchorage resistance", "Nichttragendes Bauteil: Erdbebenkraft F_a gegen Verankerungswiderstand"),
        )
        .utilization(q_force(f_a), floor_limit(q_force(building.nonstructural_resistance_n)))
        .annex(annex)
        .explanation(lc(&format!("F_a = {f_a:.0} N (W_a {:.0} N, z {:.1} m, T_a {:.2} s, q_a {q_a:.1}, γ_a {gamma_a:.2})", building.nonstructural_weight_n, building.nonstructural_height_m, building.nonstructural_period_s), &format!("F_a = {f_a:.0} N (W_a {:.0} N, z {} m, T_a {} s, q_a {}, γ_a {})", building.nonstructural_weight_n, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", building.nonstructural_height_m)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", building.nonstructural_period_s)), semio_s_plugin_norm_compliance::german_number(format_args!("{q_a:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{gamma_a:.2}")))));
        if f_a > building.nonstructural_resistance_n {
            check = check.remedy(Remedy::at_least(SubjectRef::new(bid, format!("{bpath}.nonstructuralResistanceN"), lc("Anchorage resistance", "Verankerungswiderstand")), q_force(building.nonstructural_resistance_n), q_force(f_a), lc("Strengthen the anchorage of the element.", "Verankerung des Bauteils verstärken.")));
        }
        if least_force <= building.nonstructural_resistance_n {
            check = confirm(check, &[
                Need::new(bid, bpath, "nonstructuralHeightM", "height z of the non-structural element above the base", "Höhe z des nichttragenden Bauteils über der Basis", building.nonstructural_height_m),
                Need::new(bid, bpath, "nonstructuralPeriodS", "period T_a of the non-structural element", "Periode T_a des nichttragenden Bauteils", building.nonstructural_period_s),
            ]);
        }
        report.push(check.ndps(&ndps_ending(action, &[".s", ".i", ".ii", ".iii", ".iv"])).ndps(&period_ndps(building)).ndps(&least_ndps).build());
        let subject = SubjectRef::new(bid, format!("{bpath}.nonstructuralGammaA"), blabel.clone());
        let mut importance = CheckResult::assess(format!("en1998.1.{bid}.nonstructural.importance"), "DIN EN 1998-1", ClauseId::new("EN 1998-1", "1", "4.3.5.3"), subject.clone(), lc("Importance factor γ_a of the non-structural element", "Bedeutungsbeiwert γ_a des nichttragenden Bauteils"))
            .minimum(q_dim(building.nonstructural_gamma_a), q_dim(least))
            .annex(annex)
            .explanation(lc(&format!("γ_a = {:.2} against at least {least:.2}; life-safety systems and hazardous contents need 1.5", building.nonstructural_gamma_a), &format!("γ_a = {} gegen mindestens {}; Anlagen der Lebensrettung und gefährliche Inhalte brauchen 1,5", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", building.nonstructural_gamma_a)), semio_s_plugin_norm_compliance::german_number(format_args!("{least:.2}")))));
        if building.nonstructural_gamma_a < least {
            importance = importance.remedy(Remedy::at_least(subject, q_dim(building.nonstructural_gamma_a), q_dim(least), lc("Enter the importance factor γ_a of the element.", "Bedeutungsbeiwert γ_a des Bauteils eingeben.")));
        }
        report.push(importance.ndps(&least_ndps).build());
    }

    for member in &building.members {
        check_member_materials(report, annex, bid, bpath, member);
    }

    let ductile_frame = building.systems.iter().any(|x| matches!(x.system_type, semio_s_artifact_norm_en1998_model::SystemType::Frame | semio_s_artifact_norm_en1998_model::SystemType::Dual) && x.ductility_class != semio_s_artifact_norm_en1998_model::DuctilityClass::Dcl);
    let nodes = CheckResult::assess(format!("en1998.1.{bid}.capacityDesign.nodes"), "DIN EN 1998-1", ClauseId::new("EN 1998-1", "1", "4.4.2.3"), SubjectRef::new(bid, format!("{bpath}.columnMomentSumNm"), blabel.clone()), lc("Strong column, weak beam: ΣM_Rc ≥ 1.3 ΣM_Rb", "Starke Stütze, schwacher Riegel: ΣM_Rc ≥ 1,3 ΣM_Rb"));
    if building.beam_moment_sum_nm <= 0.0 && ductile_frame {
        report.push(if building.storeys.len() < 2 {
            nodes.not_applicable(lc("The capacity design rule of the nodes applies to frames of two or more storeys.", "Die Kapazitätsregel der Knoten gilt für Rahmen mit zwei oder mehr Geschossen."))
        } else if has_joints {
            nodes.not_applicable(lc("No sums for the whole building are entered: the rule is checked at every joint row.", "Es sind keine Summen für das ganze Gebäude eingegeben: die Regel wird an jeder Knotenzeile nachgewiesen."))
        } else {
            confirm(nodes, &[Need::new(bid, bpath, "beamMomentSumNm", "sum of the beam resistances ΣM_Rb at the nodes (or joint rows)", "Summe der Riegelwiderstände ΣM_Rb an den Knoten (oder Knotenzeilen)", building.beam_moment_sum_nm)])
        }.annex(annex).build());
    } else if ductile_frame {
        let demand = 1.3 * building.beam_moment_sum_nm;
        let mut check = nodes
        .utilization(q_mom(demand), floor_limit(q_mom(building.column_moment_sum_nm)))
        .annex(annex)
        .explanation(lc(&format!("ΣM_Rc = {:.0} Nm, 1.3·ΣM_Rb = {demand:.0} Nm, ratio {:.3}", building.column_moment_sum_nm, part_1::strong_column_ratio(building.column_moment_sum_nm, building.beam_moment_sum_nm)), &format!("ΣM_Rc = {:.0} Nm, 1,3·ΣM_Rb = {demand:.0} Nm, Verhältnis {}", building.column_moment_sum_nm, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", part_1::strong_column_ratio(building.column_moment_sum_nm, building.beam_moment_sum_nm))))));
        if building.column_moment_sum_nm < demand {
            check = check.remedy(Remedy::at_least(SubjectRef::new(bid, format!("{bpath}.columnMomentSumNm"), lc("Column moment resistance", "Stützenmomententragfähigkeit")), q_mom(building.column_moment_sum_nm), q_mom(demand), lc("Increase the column resistance or reduce the beam resistance at the node.", "Stützenwiderstand erhöhen oder Riegelwiderstand am Knoten verringern.")));
        }
        report.push(check.build());
    }
}

/// 🔩️ Checks the capacity design rule ΣM_Rc ≥ 1.3 ΣM_Rb (EN 1998-1 4.4.2.3) at every joint row of building `bid`: not applicable outside ductile frames (DCM, DCH) and without beam resistance.
pub(super) fn check_capacity_joints(report: &mut CheckReport, annex: AnnexChoice, building: &Building, rows: &[semio_s_artifact_norm_en1998_model::En1998Joint], bid: &str) {
    let ductile_frame = building.systems.iter().any(|x| matches!(x.system_type, semio_s_artifact_norm_en1998_model::SystemType::Frame | semio_s_artifact_norm_en1998_model::SystemType::Dual) && x.ductility_class != semio_s_artifact_norm_en1998_model::DuctilityClass::Dcl);
    for joint in joint_rows::joints_of(rows, bid) {
        let jid = &joint.id;
        let path = format!("joints[id={jid}]");
        let subject = |field: &str, label: LocalizedCopy| SubjectRef::new(jid.clone(), format!("{path}.{field}"), label);
        let base = CheckResult::assess(
            format!("en1998.1.{bid}.capacityDesign.joint.{jid}"),
            "DIN EN 1998-1",
            ClauseId::new("EN 1998-1", "1", "4.4.2.3"),
            subject("columnMomentRdNm", lc(&format!("Joint {jid}"), &format!("Knoten {jid}"))),
            lc("Strong column, weak beam at the joint: ΣM_Rc ≥ 1.3 ΣM_Rb", "Starke Stütze, schwacher Riegel am Knoten: ΣM_Rc ≥ 1,3 ΣM_Rb"),
        );
        if !ductile_frame {
            report.push(base.annex(annex).not_applicable(lc("Applies to the joints of ductile frames (DCM, DCH).", "Gilt für Knoten duktiler Rahmen (DCM, DCH).")).build());
            continue;
        }
        if joint_rows::is_top_storey_exempt(building, joint) {
            report.push(base.annex(annex).not_applicable(lc("Joints of the top storey of a multi-storey building are exempt from the capacity design rule (EN 1998-1 4.4.2.3(4); target spec en1997-en1998-target.md line 482, SEI-50 \"exempt: top floor\"; code text not yet verified).", "Knoten des obersten Geschosses eines mehrgeschossigen Gebäudes sind von der Kapazitätsbemessungsregel ausgenommen (EN 1998-1 4.4.2.3(4); Zielspezifikation en1997-en1998-target.md Zeile 482, SEI-50 \"ausgenommen: oberstes Geschoss\"; Normtext noch nicht geprüft).")).build());
            continue;
        }
        if joint.beam_moment_rd_nm <= 0.0 {
            report.push(open(base.annex(annex), &[Need::new(jid, &path, "beamMomentRdNm", "sum of the beam resistances ΣM_Rb at the joint", "Summe der Riegelwiderstände ΣM_Rb am Knoten", joint.beam_moment_rd_nm)]).build());
            continue;
        }
        let (demand, ratio) = (joint_rows::demand_nm(joint), joint_rows::ratio(joint));
        let mut check = base
            .utilization(q_mom(demand), floor_limit(q_mom(joint.column_moment_rd_nm)))
            .annex(annex)
            .explanation(lc(&format!("ΣM_Rc = {:.0} Nm, 1.3·ΣM_Rb = {demand:.0} Nm, ratio {ratio:.3}", joint.column_moment_rd_nm), &format!("ΣM_Rc = {:.0} Nm, 1,3·ΣM_Rb = {demand:.0} Nm, Verhältnis {}", joint.column_moment_rd_nm, semio_s_plugin_norm_compliance::german_number(format_args!("{ratio:.3}")))));
        if !joint_rows::is_satisfied(joint) {
            check = check
                .remedy(Remedy::at_least(subject("columnMomentRdNm", lc("Column moment resistance", "Stützenmomententragfähigkeit")), q_mom(joint.column_moment_rd_nm), q_mom(demand), lc("Increase the column resistance at the joint.", "Stützenwiderstand am Knoten erhöhen.")))
                .remedy(Remedy::at_most(subject("beamMomentRdNm", lc("Beam moment resistance", "Riegelmomententragfähigkeit")), q_mom(joint.beam_moment_rd_nm), q_mom(joint.column_moment_rd_nm / part_1::STRONG_COLUMN_FACTOR), lc("Reduce the beam resistance at the joint.", "Riegelwiderstand am Knoten verringern.")));
        }
        report.push(check.build());
    }
}
