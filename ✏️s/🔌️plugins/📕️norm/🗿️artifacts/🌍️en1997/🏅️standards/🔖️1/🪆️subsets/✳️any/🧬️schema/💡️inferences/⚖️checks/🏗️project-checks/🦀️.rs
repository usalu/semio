//! 🏗️ EN 1997 project checks: footing and layer checks of a project snapshot and the governing situation.

use super::*;
use crate::catalogue::foundations::eccentricity::{self, open_evidence, open_evidence_text, precaution_review, PrecautionReview};
use semio_s_artifact_norm_en1997_model::{ApproachChoice, CaseRow, InvestigationKind};
use semio_s_plugin_norm_compliance::CheckBuilder;

const KERN_PERMANENT_ID: &str = "ndp.en1997.6.6.5.kern-permanent";

/// 📚️ The demo document with a design case for every catalogue entry that no typed entity realises: the compliant package plus [`catalogue_demo_cases`] without the entries whose spec-trace row is a `Check` row (their entities already carry the checks, so a case would duplicate them).
pub fn catalogue_demo_document() -> En1997Snapshot {
    let realised = |entry: &str| spec_trace::TABLE.items.iter().any(|item| item.id == entry && matches!(item.realisation, semio_s_plugin_norm_compliance::spec_trace::Realisation::Check(_)));
    En1997Snapshot { cases: catalogue::catalogue_demo_cases().into_iter().filter(|case| !realised(&case.entry_id)).collect(), ..semio_s_artifact_norm_en1997_model::compliant_demo() }
}

pub fn check_project(doc: &En1997Snapshot) -> CheckReport {
    check_project_scoped(doc, Scope::All, &mut |_| true)
}

/// 🌐️ The governing-situation summary of the whole project, derived from the merged results of every other check (the post-fold aggregate of the units).
pub fn governing_summary(doc: &En1997Snapshot, report: &CheckReport) -> Vec<CheckResult> {
    let (part1, annex) = ("DIN EN 1997-1", doc.annex);
    let design_situations = project_design_situations(doc);
    let mut out = CheckReport::default();
    let candidates = report.checks.iter().filter(|c| c.status != CheckStatus::NotApplicable && !c.id.starts_with("en1997.governing.situation"));
    if let Some(governing) = semio_s_plugin_norm_compliance::governing_check(candidates) {
        let sit_guess = design_situations
            .iter()
            .find(|s| governing.explanation.en.contains(situation_short(s)) || governing.explanation.en.contains(s.as_str()))
            .cloned()
            .unwrap_or_else(|| doc.design_situation.as_str().to_string());
        push_governing_situation_summary(&mut out, "en1997.governing.situation".into(), part1, annex, SubjectRef::whole(loc("Project", "Projekt")), &sit_guess, doc.design_approach, governing);
    }
    out.checks
}

/// 🎯️ The project check restricted to `scope` (`step(fraction)` is polled by the slip-circle search and returns `false` to cancel): the parts `integrity`, `footing-na`, `pile-na`, `wall-na`, `slope-na`, `upl-na` or one row of `layers`, `footings`, `piles`, `retainingWalls`, `slopes`, `upliftCases`; the ordered concatenation of the units in [`En1997Units`] plus [`governing_summary`] is [`check_project`].
pub fn check_project_scoped(declared: &En1997Snapshot, scope: Scope<'_>, step: &mut dyn FnMut(f32) -> bool) -> CheckReport {
    let mut report = check_combination(declared, scope, step);
    if let Some(partner) = da1_partner(declared.design_approach.as_str()).filter(|_| !matches!(scope, Scope::Row("slopes", _))) {
        let other = check_combination(&En1997Snapshot { design_approach: partner, ..declared.clone() }, scope, step);
        report.checks = envelope(report.checks, other.checks);
    }
    if matches!(scope, Scope::All) {
        let summary = governing_summary(declared, &report);
        report.extend(summary);
    }
    report
}

/// 🔁️ The other combination of design approach 1: EN 1997-1 2.4.7.3.4.2 verifies both, whichever the document names.
fn da1_partner(approach: &str) -> Option<ApproachChoice> {
    match parse_design_approach(approach) {
        DesignApproach::Da1Str => Some(ApproachChoice::Da1Geo),
        DesignApproach::Da1Geo => Some(ApproachChoice::Da1Str),
        _ => None,
    }
}

/// 🔝️ The governing result of each check over the two combinations of design approach 1, taken over whole ([`CheckResult::verdict_cmp`]).
fn envelope(first: Vec<CheckResult>, second: Vec<CheckResult>) -> Vec<CheckResult> {
    let mut rest = std::collections::VecDeque::from(second);
    let mut out: Vec<CheckResult> = first
        .into_iter()
        .map(|own| match rest.iter().position(|other| other.id == own.id).and_then(|index| rest.remove(index)) {
            Some(other) if other.verdict_cmp(&own).is_gt() => other,
            _ => own,
        })
        .collect();
    out.extend(rest);
    out
}

/// 🧾️ The checks of one user design case; a case with a combination of design approach 1 is evaluated with both.
fn design_case_checks(case: &CaseRow, annex: AnnexChoice) -> Vec<CheckResult> {
    let evaluate = |case: &CaseRow| crate::catalogue::evaluate_design_case(&semio_s_plugin_norm_compliance::design_case::DesignCase::from(case), annex);
    let own = evaluate(case);
    let Some(partner) = case.texts.iter().find(|text| text.id == "approach").and_then(|text| da1_partner(&text.value)) else { return own };
    let mut twin = case.clone();
    twin.texts.iter_mut().filter(|text| text.id == "approach").for_each(|text| text.value = partner.as_str().to_owned());
    envelope(own, evaluate(&twin))
}

/// 🧮️ The checks of `scope` with the one factor combination the design approach of `declared` names.
fn check_combination(declared: &En1997Snapshot, scope: Scope<'_>, step: &mut dyn FnMut(f32) -> bool) -> CheckReport {
    let resolved = ground_derivation::resolved_document(declared);
    let doc: &En1997Snapshot = &resolved;
    let mut report = CheckReport::default();
    if scope.part("integrity") {
        push_all_duplicate_ids(&mut report, doc);
        ground_derivation::push_integrity(&mut report, doc);
        input_bounds::push_bound_failures(&mut report, declared);
    }
    let approach = parse_design_approach(doc.design_approach.as_str());
    let annex = doc.annex;
    let part1 = "DIN EN 1997-1";
    let part2 = "DIN EN 1997-2";
    let part1054 = "DIN 1054";
    let gwl = doc.groundwater_level;
    let gk = doc.geotechnical_category;
    let design_situations = project_design_situations(doc);
    if scope.part("integrity") {
        push_design_selection_check(doc, &mut report, part1054);
        let gk_ok = (1..=3).contains(&gk);
        let mut gk_check = CheckResult::assess(
            "en1997.gk.category",
            part1054,
            ClauseId::new("DIN 1054", "A", "A.2"),
            subject_entity("", "geotechnicalCategory", "Geotechnical category", "Geotechnische Kategorie"),
            loc("Geotechnical category GK", "Geotechnische Kategorie GK"),
        )
        .annex(annex)
        .explanation(loc(
            &format!("GK={gk} (1=simple, 2=standard, 3=complex)."),
            &format!("GK={gk} (1=einfach, 2=üblich, 3=schwierig)."),
        ));
        if !gk_ok {
            gk_check = gk_check.status(CheckStatus::Fail).remedy(Remedy::one_of(
                subject_entity("", "geotechnicalCategory", "Geotechnical category", "Geotechnische Kategorie"),
                vec!["1".into(), "2".into(), "3".into()],
                loc("Set geotechnical category to 1, 2, or 3.", "Geotechnische Kategorie auf 1, 2 oder 3 setzen."),
            ));
        } else {
            gk_check = gk_check.status(CheckStatus::Pass);
        }
        report.push(gk_check.ndps(&factor_ndp_ids(annex)).build());
    }
    if scope.part("investigation-extent") {
        investigation_extent::push_investigation_extent(&mut report, doc);
    }
    check_soil_layers(declared, doc, &mut report, annex, part1, part2, scope);
    if doc.footings.is_empty() && scope.part("footing-na") {
        report.push(
            CheckResult::assess("en1997.footing.na", part1, ClauseId::new("EN 1997-1", "6", "6.5"), SubjectRef::whole(loc("Project", "Projekt")), loc("Spread foundation checks", "Flachgründungsnachweise"))
                .not_applicable(loc("No spread foundations in the subject.", "Keine Flachgründungen im Gegenstand."))
                .annex(annex)
                .build(),
        );
    }
    check_footings(doc, &mut report, approach, annex, part1, part2, part1054, gwl, gk, scope);
    sls_pairs::check_sls_pairs(doc, &mut report, annex, gwl, scope);
    if doc.piles.is_empty() && scope.part("pile-na") {
        report.push(
            CheckResult::assess("en1997.pile.na", part1, ClauseId::new("EN 1997-1", "7", "7.6"), SubjectRef::whole(loc("Project", "Projekt")), loc("Pile checks", "Pfahlnachweise"))
                .not_applicable(loc("No piles in the subject.", "Keine Pfähle im Gegenstand."))
                .annex(annex)
                .build(),
        );
    }
    check_piles_walls_slopes_and_uplift(doc, &mut report, approach, annex, gwl, part1, part1054, &design_situations, scope, step);
    geo_entities::check_embedded_walls(doc, &mut report, scope);
    geo_entities::check_anchors(doc, &mut report, scope);
    geo_entities::check_pile_groups(doc, &mut report, scope);
    geo_entities::check_lab_tests(doc, &mut report, scope);
    geo_entities::check_layer_waters(doc, &mut report, scope);
    for (_, case) in doc.cases.iter().enumerate().filter(|(index, _)| scope.admits("cases", *index)) {
        report.extend(design_case_checks(case, annex));
    }
    report
}

/// 🧱️ Checks the strength parameters and the id uniqueness of every soil layer.
fn check_soil_layers(declared: &En1997Snapshot, doc: &En1997Snapshot, report: &mut CheckReport, annex: AnnexChoice, part1: &str, part2: &str, scope: Scope<'_>) {
    for (_, layer) in doc.layers.iter().enumerate().filter(|(index, _)| scope.admits("layers", *index)) {
        report.push(layer_model_check(doc, layer, annex, part1));
        for check in ground_derivation::layer_checks(declared, layer) {
            report.push(check);
        }
        report.extend(investigation_extent::cone_factor_check(layer, annex));
        report.extend(ground_derivation::unsupported_friction(declared, layer));
        if layer.cpt_qc > 0.0 || layer.spt_n > 0.0 {
            let (owner, strength) = (ground_derivation::layer_owner(layer, annex), [missing_inputs::layer_strength(layer)]);
            let overburden = sounding_overburden(&doc.layers, doc.groundwater_level, layer, 0.5 * (layer.depth_top + layer.depth_bottom));
            let path_phi = format!("layers[id={}].phiPrimeDeg", layer.id);
            let path_cpt = format!("layers[id={}].cptQc", layer.id);
            let path_spt = format!("layers[id={}].sptN", layer.id);
            let label_l = loc(&format!("Layer {}", layer.id), &format!("Schicht {}", layer.id));
            let phi_derived = geo_entities::phi_is_derived(doc, &layer.id);
            let phi_remedy = |bound: f64, source_en: &str, source_de: &str| {
                let target = subject_entity(&layer.id, &path_phi, &label_l.en, &label_l.de);
                if phi_derived {
                    Remedy::advisory(target, loc("φ′ follows the investigation readings of its characteristic basis: revise the readings or declare the basis.", "φ′ folgt den Erkundungswerten seiner Grundlage: die Messwerte überarbeiten oder die Grundlage angeben."))
                } else {
                    let action = loc(&format!("Reduce stated φ′ to ≤ {bound:.1}° ({source_en}, EN 1997-1 §2.4.5.2)."), &format!("Angegebenen φ′ auf ≤ {}° absenken ({source_de}, EN 1997-1 §2.4.5.2).", semio_s_plugin_norm_compliance::german_number(format_args!("{bound:.1}"))));
                    Remedy::at_most(target, Quantity::new(QuantityKind::Dimensionless, layer.phi_prime_deg), Quantity::new(QuantityKind::Dimensionless, bound), action)
                }
            };
            if layer.cpt_qc > 0.0 {
                let (phi_cpt, rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_2::phi_from_cpt_deg(layer.cpt_qc, part_2::correlation_overburden_pa(overburden)));
                let mut cpt_chk = CheckResult::assess(
                    format!("en1997.2.phi.cpt.{}", layer.id),
                    part2,
                    ClauseId::new("EN 1997-2", "D", "D"),
                    subject_entity(&layer.id, &path_cpt, &label_l.en, &label_l.de),
                    loc("φ′ vs CPT correlation (EN 1997-2)", "φ′ vs CPT-Korrelation (EN 1997-2)"),
                )
                .utilization(
                    Quantity::new(QuantityKind::Dimensionless, layer.phi_prime_deg.max(0.0)),
                    Quantity::new(QuantityKind::Dimensionless, phi_cpt.max(1e-6)),
                )
                .annex(annex)
                .ndps(&rows)
                .explanation(loc(
                    &format!("φ′_stated={:.1}° vs φ′_CPT={:.1}° (qc={:.2} MPa, σ′v0={:.0} kPa).", layer.phi_prime_deg, phi_cpt, layer.cpt_qc/1e6, overburden/1000.0),
                    &format!("φ′_angegeben={}° gegen φ′_CPT={}° (qc={} MPa, σ′v0={:.0} kPa).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", layer.phi_prime_deg)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", phi_cpt)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", layer.cpt_qc/1e6)), overburden/1000.0),
                ));
                if layer.phi_prime_deg > phi_cpt + 1e-9 {
                    cpt_chk = cpt_chk.status(CheckStatus::Fail).remedy(phi_remedy(phi_cpt, "CPT correlation", "CPT-Korrelation"));
                }
                report.push(owner.resting_on(cpt_chk, layer.phi_prime_deg / phi_cpt.max(1e-6), &strength).build());
            }
            if layer.spt_n > 0.0 {
                let (phi_spt, rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_2::phi_from_spt_deg(layer.spt_n, part_2::correlation_overburden_pa(overburden)));
                let mut spt_chk = CheckResult::assess(
                    format!("en1997.2.phi.spt.{}", layer.id),
                    part2,
                    ClauseId::new("EN 1997-2", "F", "F"),
                    subject_entity(&layer.id, &path_spt, &label_l.en, &label_l.de),
                    loc("φ′ vs SPT correlation (EN 1997-2)", "φ′ vs SPT-Korrelation (EN 1997-2)"),
                )
                .utilization(
                    Quantity::new(QuantityKind::Dimensionless, layer.phi_prime_deg.max(0.0)),
                    Quantity::new(QuantityKind::Dimensionless, phi_spt.max(1e-6)),
                )
                .annex(annex)
                .ndps(&rows)
                .explanation(loc(
                    &format!("φ′_stated={:.1}° vs φ′_SPT={:.1}° (N={:.0}).", layer.phi_prime_deg, phi_spt, layer.spt_n),
                    &format!("φ′_angegeben={}° gegen φ′_SPT={}° (N={:.0}).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", layer.phi_prime_deg)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", phi_spt)), layer.spt_n),
                ));
                if layer.phi_prime_deg > phi_spt + 1e-9 {
                    spt_chk = spt_chk.status(CheckStatus::Fail).remedy(phi_remedy(phi_spt, "SPT correlation", "SPT-Korrelation"));
                }
                report.push(owner.resting_on(spt_chk, layer.phi_prime_deg / phi_spt.max(1e-6), &strength).build());
            }
            let (derived, rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_2::investigation_phi_deg(layer, overburden));
            let (phi_char, phi_src) = derived.unwrap_or((layer.phi_prime_deg, "stated"));
            let (source_en, source_de) = match phi_src {
                "cpt" => (InvestigationKind::Cpt.labels().label_en, InvestigationKind::Cpt.labels().label_de),
                "spt" => (InvestigationKind::Spt.labels().label_en, InvestigationKind::Spt.labels().label_de),
                _ => ("the value stated on the layer", "der Angabe der Schicht"),
            };
            let mut phi_chk = CheckResult::assess(
                format!("en1997.2.phi.derived.{}", layer.id),
                part1,
                ClauseId::new("EN 1997-1", "2", "2.4.5.2"),
                subject_entity(&layer.id, &path_phi, &label_l.en, &label_l.de),
                loc("Characteristic φ′ vs investigation (EN 1997-1 §2.4.5.2)", "Charakteristischer φ′ vs Erkundung (EN 1997-1 §2.4.5.2)"),
            )
            .utilization(
                Quantity::new(QuantityKind::Dimensionless, layer.phi_prime_deg.max(0.0)),
                Quantity::new(QuantityKind::Dimensionless, phi_char.max(1e-6)),
            )
            .annex(annex)
            .ndps(&rows)
            .explanation(loc(
                &format!("φ′_stated={:.1}° vs φ′_char={:.1}° from {source_en} (EN 1997-2 CPT/SPT; qc={:.0} MPa, N={:.0}).", layer.phi_prime_deg, phi_char, layer.cpt_qc/1e6, layer.spt_n),
                &format!("φ′_angegeben={}° gegen φ′_char={}° aus {source_de} (EN 1997-2 CPT/SPT; qc={:.0} MPa, N={:.0}).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", layer.phi_prime_deg)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", phi_char)), layer.cpt_qc/1e6, layer.spt_n),
            ));
            if layer.phi_prime_deg > phi_char + 1e-9 {
                phi_chk = phi_chk.status(CheckStatus::Fail).remedy(phi_remedy(phi_char, &format!("cautious estimate from {source_en}"), &format!("vorsichtiger Schätzwert aus {source_de}")));
            }
            report.push(owner.resting_on(phi_chk, layer.phi_prime_deg / phi_char.max(1e-6), &strength).build());
        }
    }
}



/// 🕳️ Why an elastic settlement within its limit is not verified.
const ELASTIC_REASON: (&str, &str) = (
    "the calculation model takes E_oed for E, which is an assumption of this program",
    "das Rechenmodell E_oed für E ansetzt, was eine Annahme dieses Programms ist",
);

/// 🪵️ Checks the bearing, sliding, eccentricity and settlement of every spread foundation.
fn check_footings(
    doc: &En1997Snapshot,
    report: &mut CheckReport,
    approach: DesignApproach,
    annex: AnnexChoice,
    part1: &str,
    part2: &str,
    part1054: &str,
    gwl: f64,
    gk: u8,
    scope: Scope<'_>,
) {
    for (_, footing) in doc.footings.iter().enumerate().filter(|(index, _)| scope.admits("footings", *index)) {
        let owner = missing_inputs::Owner { collection: "footings", id: &footing.id, en: format!("Footing {}", footing.id), de: format!("Fundament {}", footing.id), annex };
        report.extend(missing_inputs::ground_gap(doc, &owner, footing.embedment));
        let Some(layer) = layer_below(&doc.layers, footing.embedment).cloned() else { continue };
        let overburden = sounding_overburden(&doc.layers, gwl, &layer, footing.embedment);
        let (phi_char, _phi_src) = part_2::characteristic_phi_deg(&layer, overburden);
        let path_w = id_path("footings", &footing.id, "width");
        let label = loc(&format!("Footing {}", footing.id), &format!("Fundament {}", footing.id));
        if footing.load_cases.is_empty() {
            let actions = missing_inputs::Verification { id: format!("en1997.footing.{}.loads", footing.id), part: part1.into(), clause: ClauseId::new("EN 1997-1", "6", "6.5"), title: loc("Foundation actions", "Einwirkungen auf das Fundament") };
            report.extend(owner.missing(actions, CheckStatus::UnverifiedBasis, &missing_inputs::footing_loads(footing)));
        }
        let gamma_below = part_1::effective_gamma_below_pa_m(layer.gamma, layer.gamma_prime, footing.embedment, gwl, footing.width);
        let phi_use = phi_char;
        let mut foot_gov_u = -1.0f64;
        let mut foot_gov_sit = doc.design_situation.as_str().to_string();
        let mut foot_gov_check = String::new();
        check_footing_load_cases(doc, report, approach, annex, part1, part1054, gwl, gk, footing, &layer, &path_w, &label, gamma_below, phi_use, &mut foot_gov_u, &mut foot_gov_sit, &mut foot_gov_check);
        check_footing_uplift_and_bounds(doc, report, annex, part1, gwl, footing, &layer, &label);
        check_footing_governing_situation(doc, report, annex, part1, part2, gk, footing, &path_w, &label, foot_gov_u, &foot_gov_sit, &foot_gov_check);
    }
}

/// ↔️ The remedy of a footing without enough bearing resistance: the tested width, or the statement that no tried width is enough.
fn wider_footing(footing: &SpreadFoundation, path_w: &str, label: &LocalizedCopy, required: Option<f64>) -> Remedy {
    let subject = subject_entity(&footing.id, path_w, &label.en, &label.de);
    match required {
        Some(width) => Remedy::at_least(
            subject,
            Quantity::length_m(footing.width),
            Quantity::length_m(width),
            loc(&format!("Increase footing width from {:.2} m to at least {width:.2} m.", footing.width), &format!("Fundamentbreite von {} m auf mindestens {} m erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", footing.width)), semio_s_plugin_norm_compliance::german_number(format_args!("{width:.2}")))),
        ),
        None => Remedy::advisory(
            subject,
            loc(&format!("No footing width up to {WIDEST_FOOTING:.0} m gives enough bearing resistance: reduce the loads or their eccentricity, or improve the ground."), &format!("Keine Fundamentbreite bis {WIDEST_FOOTING:.0} m ergibt genug Tragfähigkeit: Lasten oder Ausmitte verringern oder den Baugrund verbessern.")),
        ),
    }
}

/// 📐️ Friction angle [°] below which the ground counts as purely cohesive, because the drained formula of Annex D.4 needs friction.
const LEAST_FRICTION_DEG: f64 = 1.0;

/// 📐️ Load `(V_d, R_d)` on the top of `deeper`, which lies below the base: the loads spread 2:1 through the ground above it, whose weight joins them, and the horizontal force gains the lever down to the layer. The resistance is the smaller one of the drained and, with an entered c_u of cohesive ground, the undrained strength of the layer; ground without friction has the resistance of its cohesion.
fn load_on_layer(doc: &En1997Snapshot, footing: &SpreadFoundation, width: f64, deeper: &SoilLayer, gwl: f64, p: &AnnexParams, combinations: &[FootingActions]) -> (f64, f64) {
    let depth = deeper.depth_top;
    let z = depth - footing.embedment;
    let (b, l) = (width + z, footing.length + z);
    let stress = |depth: f64| effective_stress(&doc.layers, gwl, depth);
    let ground = p.gamma_g * (stress(depth) - stress(footing.embedment)).max(0.0) * b * l;
    let spread: Vec<FootingActions> = combinations.iter().map(|a| FootingActions { v: a.v + ground, m: a.m + a.h * z, ml: a.ml + a.hl * z, ..*a }).collect();
    let above = mean_unit_weight_above(&doc.layers, gwl, depth);
    let below = part_1::effective_gamma_below_pa_m(deeper.gamma, deeper.gamma_prime, depth, gwl, b);
    let phi = part_2::characteristic_phi_deg(deeper, sounding_overburden(&doc.layers, gwl, deeper, depth)).0;
    let undrained = part_1::is_cohesive_layer(deeper) && deeper.cohesion_undrained > 0.0;
    let (_, load, resistance) = governing_bearing(&spread, |a| {
        let by_cohesion = |cohesion: f64| part_1::undrained_bearing_resistance_n(cohesion, below.min(above), b, l, depth, a.eccentricity(), a.eccentricity_l(), a.h, a.hl, a.v, p);
        let drained = if phi >= LEAST_FRICTION_DEG {
            Some(part_1::design_bearing_resistance_with_params(phi, deeper.cohesion_effective, above, below, b, l, depth, a.eccentricity(), a.eccentricity_l(), a.h, a.hl, a.v, 0.0, p))
        } else {
            (deeper.cohesion_effective > 0.0).then(|| by_cohesion(deeper.cohesion_effective))
        };
        let short_term = undrained.then(|| by_cohesion(deeper.cohesion_undrained));
        drained.into_iter().chain(short_term).reduce(f64::min).unwrap_or(0.0)
    });
    (load, resistance)
}

/// 🪨️ The second bearing check of a load case: the least favourable layer below the one the base rests on that is weaker than it, loaded as in [`load_on_layer`]. The load spread is an own assumption, so a kept limit stays open; `None` without a weaker layer. Returns the utilisation, the check id and the row.
#[allow(clippy::too_many_arguments, reason = "the load case, its factors and the ground are independent inputs")]
fn weaker_layer_below(
    doc: &En1997Snapshot, footing: &SpreadFoundation, lc: &FoundationLoadCase, label: &LocalizedCopy, path_w: &str, owner: &missing_inputs::Owner<'_>,
    (p, combinations): (&AnnexParams, &[FootingActions]), verified: &dyn Fn() -> Vec<(AnnexParams, Vec<FootingActions>)>, phi: f64, base: &SoilLayer, gwl: f64,
) -> Option<(f64, String, CheckBuilder)> {
    let weaker: Vec<&SoilLayer> = doc
        .layers
        .iter()
        .filter(|deeper| deeper.depth_top > footing.embedment + 1e-9 && deeper.id != base.id)
        .filter(|deeper| {
            let own = part_2::characteristic_phi_deg(deeper, sounding_overburden(&doc.layers, gwl, deeper, deeper.depth_top)).0;
            own < phi - 1e-9 || deeper.cohesion_effective < base.cohesion_effective - 1e-9 || part_1::is_cohesive_layer(deeper) && deeper.cohesion_undrained > 0.0
        })
        .collect();
    let ratio = |deeper: &SoilLayer| {
        let (load, resistance) = load_on_layer(doc, footing, footing.width, deeper, gwl, p, combinations);
        (load / resistance, load, resistance)
    };
    let ((utilisation, load, resistance), layer) = weaker.iter().map(|deeper| (ratio(deeper), *deeper)).reduce(|worst, next| if next.0.0 > worst.0.0 { next } else { worst })?;
    let id = format!("en1997.6.5.bearing.below.{}.{}", footing.id, lc.id);
    let title = loc("Bearing resistance of the weaker layer below", "Tragfähigkeit der schwächeren Schicht darunter");
    let start = CheckResult::assess(id.clone(), "EN 1997-1", ClauseId::new("EN 1997-1", "6", "6.5.2"), subject_entity(&footing.id, path_w, &label.en, &label.de), title).annex(doc.annex);
    let needs: Vec<missing_inputs::Need> = weaker.iter().map(|deeper| missing_inputs::layer_strength(deeper)).chain(missing_inputs::case_loads(footing, lc)).collect();
    if needs.iter().take(weaker.len()).any(|need| !need.given) {
        let open = start.evidence_only(CheckStatus::UnverifiedBasis);
        return Some((0.0, id, owner.naming(open, &needs, loc("Not verified, missing or unusable input", "Nicht nachgewiesen, fehlende oder unbrauchbare Eingabe"))));
    }
    let z = layer.depth_top - footing.embedment;
    let steps = loc(
        &format!("Layer {} begins {z:.2} m below the base. Load spread 2:1 to {:.2} m × {:.2} m: V_d={:.0} kN vs R_d={:.0} kN.", layer.id, footing.width + z, footing.length + z, load / 1000.0, resistance / 1000.0),
        &format!("Schicht {} beginnt {} m unter der Sohle. Lastausbreitung 2:1 auf {} m × {} m: V_d={:.0} kN gegen R_d={:.0} kN.", layer.id, semio_s_plugin_norm_compliance::german_number(format_args!("{z:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", footing.width + z)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", footing.length + z)), load / 1000.0, resistance / 1000.0),
    );
    let mut row = missing_inputs::unsourced(
        start.utilization(Quantity::new(QuantityKind::Force, load), Quantity::new(QuantityKind::Force, resistance)),
        load <= resistance,
        steps,
        ("the load spread of 2:1 is an own assumption without a source", "die Lastausbreitung 2:1 eine eigene Annahme ohne Quelle ist"),
    );
    if load > resistance {
        let verified = verified();
        let required = find_required_width(footing.width, |width| {
            verified.iter().all(|(p, combinations)| weaker.iter().all(|deeper| {
                let (load, resistance) = load_on_layer(doc, footing, width, deeper, gwl, p, combinations);
                load <= resistance
            }))
        });
        row = row.remedy(wider_footing(footing, path_w, label, required));
    }
    Some((utilisation, id, owner.resting_on(row, utilisation, &needs)))
}

/// 🔩️ Checks the bearing, sliding, eccentricity and settlement of every load case of one spread foundation and tracks the governing one.
#[allow(clippy::too_many_arguments, reason = "the extracted phase keeps the locals of its original function as explicit parameters")]
fn check_footing_load_cases(
    doc: &En1997Snapshot,
    report: &mut CheckReport,
    approach: DesignApproach,
    annex: AnnexChoice,
    part1: &str,
    part1054: &str,
    gwl: f64,
    gk: u8,
    footing: &SpreadFoundation,
    layer: &SoilLayer,
    path_w: &str,
    label: &LocalizedCopy,
    gamma_below: f64,
    phi_use: f64,
    foot_gov_u: &mut f64,
    foot_gov_sit: &mut String,
    foot_gov_check: &mut String,
) {
    let owner = missing_inputs::Owner { collection: "footings", id: &footing.id, en: label.en.clone(), de: label.de.clone(), annex };
    for lc in footing.load_cases.iter() {
        let load = missing_inputs::case_loads(footing, lc);
        let sit = situation_for_load_case(doc, lc);
        let p = resolve_params(approach, annex, &sit);
        let combinations = footing_combinations(&p, lc, annex);
        let shares = variable_shares(lc, annex);
        let accompanying = accompanying_entries(lc);
        let toward = |direction: f64| design_maximum(&p, direction * lc.horizontal_permanent, combined_variable(&shares, |share| direction * share.horizontal));
        let a = footing.width * footing.length;
        let horizontal = |p: &AnnexParams, shares: &[VariableShare]| {
            let toward = |direction: f64| design_maximum(p, direction * lc.horizontal_permanent, combined_variable(shares, |share| direction * share.horizontal));
            let along = |direction: f64| design_maximum(p, direction * lc.horizontal_permanent_lengthwise.unwrap_or(0.0), combined_variable(shares, |share| direction * share.horizontal_l));
            toward(1.0).max(toward(-1.0)).hypot(along(1.0).max(along(-1.0)))
        };
        let h_d = horizontal(&p, &shares);

        let sit_kind = parse_design_situation(&sit);
        let cohesive = part_1::is_cohesive_layer(layer);
        let short_term = matches!(sit_kind, DesignSituation::Transient | DesignSituation::Accidental);
        let use_undrained = cohesive && short_term && layer.cohesion_undrained > 0.0;
        let presumptive = if gk == 1 { part_1::presumptive_bearing_pa(layer.soil_type, footing.embedment) } else { None };
        let method = if presumptive.is_some() {
            ("", "")
        } else if gk == 1 {
            (", calculated from the entered soil strength because this program has no presumptive value for fill", ", aus der eingegebenen Bodenfestigkeit berechnet, weil dieses Programm für Auffüllung keinen Tabellenwert hat")
        } else if use_undrained {
            (", undrained c_u Annex D.3", ", undräniert c_u Anhang D.3")
        } else {
            ("", "")
        };
        let verified = || {
            let params = |approach: &DesignApproach| {
                let p = resolve_params(*approach, annex, &sit);
                (p, footing_combinations(&p, lc, annex))
            };
            semio_s_plugin_norm_compliance::record_ndp_reads(|| verified_combinations(approach).iter().map(params).collect::<Vec<_>>()).0
        };
        let gamma_above = mean_unit_weight_above(&doc.layers, gwl, footing.embedment);
        let resistance = |p: &AnnexParams, width: f64, actions: &FootingActions| {
            let gamma = part_1::effective_gamma_below_pa_m(layer.gamma, layer.gamma_prime, footing.embedment, gwl, width);
            if let Some(pressure) = presumptive {
                pressure * width * footing.length / p.gamma_r_v
            } else if use_undrained {
                part_1::undrained_bearing_resistance_n(
                    layer.cohesion_undrained, gamma.min(gamma_above), width, footing.length, footing.embedment, actions.eccentricity(), actions.eccentricity_l(), actions.h, actions.hl, actions.v, p,
                )
            } else {
                part_1::design_bearing_resistance_with_params(
                    phi_use, layer.cohesion_effective, gamma_above, gamma, width, footing.length, footing.embedment,
                    actions.eccentricity(), actions.eccentricity_l(), actions.h, actions.hl, actions.v, footing.base_inclination_deg, p,
                )
            }
        };
        let (governing, v_d, r_v) = governing_bearing(&combinations, |actions| resistance(&p, footing.width, actions));
        let e_b = governing.eccentricity();
        let lengthwise = stand_ins::notes(&stand_ins::lengthwise_loads(&footing.id, lc), v_d <= r_v);
        let mut bearing = CheckResult::assess(
            format!("en1997.6.5.bearing.{}.{}", footing.id, lc.id),
            if presumptive.is_some() { part1054 } else { part1 },
            ClauseId::new(if presumptive.is_some() { "DIN 1054" } else { "EN 1997-1" }, "6", if presumptive.is_some() { "A.6.10" } else { "6.5.2" }),
            subject_entity(&footing.id, path_w, &label.en, &label.de),
            loc("Bearing resistance", "Tragfähigkeit"),
        )
        .utilization(Quantity::new(QuantityKind::Force, v_d), Quantity::new(QuantityKind::Force, r_v))
        .annex(annex)
        .explanation(loc(
            &format!("Governing of all favourable and unfavourable combinations: V_d={:.0} kN (H_d={:.0} kN, e={e_b:.3} m) vs R_d={:.0} kN (GK{gk}, α={:.1}°, γ′_eff={:.0}, GWL={:.1} m{}).{}", v_d / 1000.0, governing.h / 1000.0, r_v / 1000.0, footing.base_inclination_deg, gamma_below, gwl, method.0, lengthwise.en),
            &format!("Maßgebend aus allen günstigen und ungünstigen Kombinationen: V_d={:.0} kN (H_d={:.0} kN, e={} m) gegen R_d={:.0} kN (GK{gk}, α={}°, γ′_eff={:.0}, GW={} m{}).{}", v_d / 1000.0, governing.h / 1000.0, semio_s_plugin_norm_compliance::german_number(format_args!("{e_b:.3}")), r_v / 1000.0, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", footing.base_inclination_deg)), gamma_below, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", gwl)), method.1, lengthwise.de),
        ));
        let open_lengthwise = !stand_ins::lengthwise_loads(&footing.id, lc).is_empty();
        if v_d <= r_v && open_lengthwise {
            bearing = bearing.status(CheckStatus::UnverifiedBasis);
        }
        if v_d > r_v {
            let verified = verified();
            let required = find_required_width(footing.width, |width| {
                verified.iter().all(|(p, combinations)| {
                    let (_, demand, capacity) = governing_bearing(combinations, |actions| resistance(p, width, actions));
                    demand <= capacity
                })
            });
            bearing = bearing.remedy(wider_footing(footing, path_w, label, required));
        }
        let u_bearing = if r_v > 1e-9 { v_d / r_v } else { 0.0 };
        if u_bearing > *foot_gov_u {
            *foot_gov_u = u_bearing;
            *foot_gov_sit = sit.clone();
            *foot_gov_check = format!("en1997.6.5.bearing.{}.{}", footing.id, lc.id);
        }
        if presumptive.is_none() {
            bearing = bearing.field("soil-pressure", station_fields::contact_pressure(footing.width, footing.length, e_b, v_d, u_bearing));
        }
        if let Some(soil) = part_1::presumptive_soil_key(layer.soil_type).filter(|_| presumptive.is_some()) {
            for key in [soil, "embedment-gain", "embedment-cap"] {
                bearing = bearing.ndp(&format!("ndp.en1997.gk1.presumptive.{key}"));
            }
        }
        report.push(owner.resting_on(bearing, if r_v > 1e-9 { u_bearing } else { f64::INFINITY }, &load).ndps(&factor_ndp_ids(annex)).ndps(&accompanying).build());
        if let Some((utilisation, id, row)) = weaker_layer_below(doc, footing, lc, &label, path_w, &owner, (&p, combinations.as_slice()), &verified, phi_use, layer, gwl) {
            if utilisation > *foot_gov_u {
                *foot_gov_u = utilisation;
                *foot_gov_sit = sit.clone();
                *foot_gov_check = id;
            }
            report.push(row.ndps(&factor_ndp_ids(annex)).ndps(&accompanying).build());
        }

        let interface_angle = footing.base_interface_friction_deg.filter(|angle| angle.is_finite() && (0.0..90.0).contains(angle));
        let interface_verified = interface_angle.is_some() && footing.base_interface_reference.as_deref().is_some_and(|reference| !reference.trim().is_empty());
        let sliding_phi = interface_angle.map_or(phi_use, |angle| angle.min(phi_use));
        let sliding_capacity = |p: &AnnexParams| {
            let v_min = (lc.vertical_permanent - p.gamma_q * combined_variable(&shares, |share| -share.vertical)).max(0.0);
            let resistance = if use_undrained {
                part_1::undrained_sliding_resistance_n(layer.cohesion_undrained, a, p)
            } else {
                part_1::sliding_resistance_with_params(sliding_phi, 0.0, v_min, a, p, 0.0, 0.0, 0.0, false)
            };
            resistance.max(0.0)
        };
        let r_h = sliding_capacity(&p);
        let direction = if toward(-1.0) > toward(1.0) { -1.0 } else { 1.0 };
        let push = |share: &VariableShare| direction * share.horizontal;
        let reducible = (0..shares.len()).filter(|at| push(&shares[*at]) > 0.0).max_by(|a, b| push(&shares[*a]).total_cmp(&push(&shares[*b])));
        let path_hv = match reducible.and_then(|at| lc.variable_actions.get(at)) {
            Some(action) => format!("footings[id={}].loadCases[id={}].variableActions[id={}].horizontal", footing.id, lc.id, action.id),
            None => format!("footings[id={}].loadCases[id={}].horizontalPermanent", footing.id, lc.id),
        };
        let mut sliding = CheckResult::assess(
            format!("en1997.6.5.3.sliding.{}.{}", footing.id, lc.id),
            part1,
            ClauseId::new("EN 1997-1", "6", "6.5.3"),
            subject_entity(&footing.id, &path_hv, &label.en, &label.de),
            loc("Sliding resistance", "Gleitwiderstand"),
        )
        .utilization(Quantity::new(QuantityKind::Force, h_d), Quantity::new(QuantityKind::Force, r_h))
        .annex(annex)
        .explanation(loc(
            &format!("H_d={:.0} kN vs R_h,d={:.0} kN; no passive resistance credited.", h_d / 1000.0, r_h / 1000.0),
            &format!("H_d={:.0} kN gegen R_h,d={:.0} kN; kein Erdwiderstand angesetzt.", h_d / 1000.0, r_h / 1000.0),
        ));
        if !use_undrained {
            let reference = footing.base_interface_reference.as_deref().unwrap_or("");
            sliding = sliding.explanation(loc(
                &format!("Estimated H_d={:.0} kN vs R_h,d={:.0} kN; interface angle {:.2}°; reference: {}.{}{}", h_d / 1000.0, r_h / 1000.0, sliding_phi, reference, if interface_verified { "" } else { " Base interface friction evidence is incomplete or invalid." }, if footing.embedment > 0.0 { " No passive resistance is credited; active earth action inclusion is unverified." } else { "" }),
                &format!("Geschätzt H_d={:.0} kN gegen R_h,d={:.0} kN; Sohlenreibungswinkel {}°; Nachweis: {}.{}{}", h_d / 1000.0, r_h / 1000.0, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", sliding_phi)), reference, if interface_verified { "" } else { " Der Nachweis der Sohlengrenzfläche ist unvollständig oder ungültig." }, if footing.embedment > 0.0 { " Es wird kein Erdwiderstand angesetzt; der Ansatz einer aktiven Erddruckeinwirkung ist ungeprüft." } else { "" }),
            ));
            if !interface_verified || footing.embedment > 0.0 { sliding = sliding.status(CheckStatus::UnverifiedBasis); }
        }
        if (use_undrained || (interface_verified && footing.embedment <= 0.0)) && h_d > r_h && toward(-direction) <= r_h && p.gamma_q > 0.0 {
            let verified = verified();
            let admissible = |at: usize| {
                let least = verified.iter().map(|(p, _)| admissible_share(&shares, at, (sliding_capacity(p) - design_maximum(p, direction * lc.horizontal_permanent, 0.0)) / p.gamma_q, push)).collect::<Option<Vec<f64>>>()?.into_iter().fold(f64::INFINITY, f64::min);
                let clears = |bound: &f64| {
                    let mut reduced = shares.clone();
                    reduced[at].horizontal = direction * bound;
                    verified.iter().all(|(p, _)| horizontal(p, &reduced) <= sliding_capacity(p))
                };
                [least, least * (1.0 - 1e-12)].into_iter().chain((0..50).rev().map(|step| least * f64::from(step) / 50.0)).find(clears).map(|bound| (at, bound))
            };
            if let Some((at, bound)) = reducible.and_then(admissible) {
                let remedy = if direction < 0.0 { Remedy::at_least } else { Remedy::at_most };
                sliding = sliding.remedy(remedy(
                    subject_entity(&footing.id, &path_hv, &label.en, &label.de),
                    Quantity::new(QuantityKind::Force, shares[at].horizontal),
                    Quantity::new(QuantityKind::Force, direction * bound),
                    loc("Reduce horizontal variable action.", "Horizontale veränderliche Einwirkung reduzieren."),
                ));
            }
        }
        if footing.embedment > 0.0 {
            let path_lc = format!("footings[id={}].loadCases[id={}]", footing.id, lc.id);
            report.push(CheckResult::assess(
                format!("en1997.6.5.3.active-earth.{}.{}", footing.id, lc.id), part1,
                ClauseId::new("EN 1997-1", "6", "6.5.3"),
                subject_entity(&footing.id, &path_lc, &label.en, &label.de),
                loc("Active earth action basis", "Grundlage der aktiven Erdeinwirkung"),
            ).status(CheckStatus::UnverifiedBasis).annex(annex).explanation(loc(
                "Whether active earth action applies and is included in horizontal action is not established.",
                "Ob eine aktive Erdeinwirkung vorliegt und in der horizontalen Einwirkung enthalten ist, ist nicht nachgewiesen.",
            )).build());
        }
        let u_sliding = if r_h > 1e-9 { h_d / r_h } else if h_d > 0.0 { f64::MAX } else { 0.0 };
        if u_sliding > *foot_gov_u {
            *foot_gov_u = u_sliding;
            *foot_gov_sit = sit.clone();
            *foot_gov_check = format!("en1997.6.5.3.sliding.{}.{}", footing.id, lc.id);
        }
        report.push(owner.resting_on(sliding, u_sliding, &load).ndps(&factor_ndp_ids(annex)).ndps(&accompanying).build());
        entity_catalogue_cases::footing_sliding_catalogue(doc, footing, lc, direction * combined_variable(&shares, push), &sit, sliding_phi, use_undrained.then_some(layer.cohesion_undrained), report);
        if presumptive.is_none() && !use_undrained && layer.phi_prime_deg > 0.5 {
            entity_catalogue_cases::footing_din4017_catalogue(doc, footing, lc, &sit, &governing, layer, gamma_below, report);
        }
        if layer.cohesion_undrained > 0.0 || cohesive {
            let path_cu = format!("layers[id={}].cohesionUndrained", layer.id);
            let (_, v_u, r_vu) = governing_bearing(&combinations, |a| part_1::undrained_bearing_resistance_n(layer.cohesion_undrained.max(1.0), gamma_below.min(gamma_above), footing.width, footing.length, footing.embedment, a.eccentricity(), a.eccentricity_l(), a.h, a.hl, a.v, &p));
            let lengthwise = stand_ins::notes(&stand_ins::lengthwise_loads(&footing.id, lc), v_u <= r_vu);
            let mut ub = CheckResult::assess(
                format!("en1997.6.5.bearing.undrained.{}.{}", footing.id, lc.id),
                part1,
                ClauseId::new("EN 1997-1", "6", "D.3"),
                subject_entity(&footing.id, &path_cu, &label.en, &label.de),
                loc("Undrained bearing resistance (Annex D.3)", "Undränierte Tragfähigkeit (Anhang D.3)"),
            )
            .utilization(Quantity::new(QuantityKind::Force, v_u), Quantity::new(QuantityKind::Force, r_vu))
            .annex(annex)
            .explanation(loc(
                &format!("Total-stress R/A′=(π+2)·c_u·b_c·s_c·i_c+q; c_u={:.0} kPa, R_d={:.0} kN (BS-T short-term).{}", layer.cohesion_undrained/1000.0, r_vu/1000.0, lengthwise.en),
                &format!("Totalspannung R/A′=(π+2)·c_u·b_c·s_c·i_c+q; c_u={:.0} kPa, R_d={:.0} kN (BS-T kurzzeitig).{}", layer.cohesion_undrained/1000.0, r_vu/1000.0, lengthwise.de),
            ));
            if v_u <= r_vu && open_lengthwise {
                ub = ub.status(CheckStatus::UnverifiedBasis);
            }
            if v_u > r_vu {
                let verified = verified();
                let holds = |strength: f64, width: f64| verified.iter().all(|(p, combinations)| {
                    let gamma = part_1::effective_gamma_below_pa_m(layer.gamma, layer.gamma_prime, footing.embedment, gwl, width);
                    let (_, demand, capacity) = governing_bearing(combinations, |a| part_1::undrained_bearing_resistance_n(strength.max(1.0), gamma.min(gamma_above), width, footing.length, footing.embedment, a.eccentricity(), a.eccentricity_l(), a.h, a.hl, a.v, p));
                    demand <= capacity
                });
                if let Some(strength) = (1..=400).map(|step| layer.cohesion_undrained.max(1.0) * 1.02_f64.powi(step)).find(|strength| holds(*strength, footing.width)) {
                    ub = ub.remedy(Remedy::at_least(
                        subject_entity(&layer.id, &path_cu, &format!("Layer {}", layer.id), &format!("Schicht {}", layer.id)),
                        Quantity::new(QuantityKind::Pressure, layer.cohesion_undrained),
                        Quantity::new(QuantityKind::Pressure, strength),
                        loc("Increase undrained strength or footing size for short-term bearing.", "Undränierte Festigkeit oder Fundamentgröße für Kurzzeit erhöhen."),
                    ));
                }
                ub = ub.remedy(wider_footing(footing, path_w, label, find_required_width(footing.width, |width| holds(layer.cohesion_undrained, width))));
            }
            report.push(owner.resting_on(ub, v_u / r_vu.max(1e-9), &load).ndps(&factor_ndp_ids(annex)).ndps(&accompanying).build());
            let r_hu = part_1::undrained_sliding_resistance_n(layer.cohesion_undrained.max(1.0), a, &p);
            let r_hu = r_hu.max(1.0);
            let mut us = CheckResult::assess(
                format!("en1997.6.5.3.sliding.undrained.{}.{}", footing.id, lc.id),
                part1,
                ClauseId::new("EN 1997-1", "6", "6.5.3"),
                subject_entity(&footing.id, &path_cu, &label.en, &label.de),
                loc("Undrained sliding resistance (short-term)", "Undränierter Gleitwiderstand (kurzzeitig)"),
            )
            .utilization(Quantity::new(QuantityKind::Force, h_d), Quantity::new(QuantityKind::Force, r_hu))
            .annex(annex)
            .explanation(loc(
                &format!("R_d=A·c_u/γ_R,h; c_u={:.0} kPa, R_h,d={:.0} kN.", layer.cohesion_undrained/1000.0, r_hu/1000.0),
                &format!("R_d=A·c_u/γ_R,h; c_u={:.0} kPa, R_h,d={:.0} kN. (DE-NA)", layer.cohesion_undrained/1000.0, r_hu/1000.0),
            ));
            if h_d > r_hu {
                let capacity = |p: &AnnexParams, strength: f64| part_1::undrained_sliding_resistance_n(strength.max(1.0), a, p).max(1.0);
                let ratio = verified().iter().map(|(p, _)| horizontal(p, &shares) / capacity(p, layer.cohesion_undrained)).fold(1.0, f64::max);
                us = us.remedy(Remedy::at_least(
                    subject_entity(&layer.id, &path_cu, &format!("Layer {}", layer.id), &format!("Schicht {}", layer.id)),
                    Quantity::new(QuantityKind::Pressure, layer.cohesion_undrained),
                    Quantity::new(QuantityKind::Pressure, (layer.cohesion_undrained.max(1.0) * ratio + 1e-6).ceil()),
                    loc("Increase c_u or reduce horizontal action for short-term sliding.", "c_u erhöhen oder Horizontallast für Kurzzeitgleiten reduzieren."),
                ));
            }
            report.push(owner.resting_on(us, h_d / r_hu, &load).ndps(&factor_ndp_ids(annex)).ndps(&accompanying).build());
        }

        let across = [lc.moment_permanent / lc.vertical_permanent.max(1.0), total_eccentricity(lc, annex, Axis::Width)];
        let along = [lc.moment_permanent_lengthwise.unwrap_or(0.0) / lc.vertical_permanent.max(1.0), total_eccentricity(lc, annex, Axis::Length)];
        let largest = |pair: [f64; 2]| if pair[0].abs() >= pair[1].abs() { pair[0] } else { pair[1] };
        let ([e_perm, e_tot], dimension, side) = if largest(along).abs() / footing.length.max(1e-9) > largest(across).abs() / footing.width.max(1e-9) { (along, footing.length, "L") } else { (across, footing.width, "B") };
        let e_gov = largest([e_perm, e_tot]);
        let (share, share_rows) = eccentricity::share_without_precautions();
        let limit = dimension * share;
        let (reference, assessment) = (lc.precaution_reference.as_deref().unwrap_or(""), lc.precaution_assessment.as_deref().unwrap_or(""));
        let conclusion = lc.precaution_conclusion.map_or("", |conclusion| conclusion.as_str());
        let review = precaution_review(e_gov, dimension, reference, assessment, conclusion);
        let (finding, open) = (review.finding(), open_evidence(review, reference, assessment, conclusion));
        let entries = open_evidence_text(&open);
        let status = match review {
            PrecautionReview::WithinThird if open_lengthwise => CheckStatus::UnverifiedBasis,
            PrecautionReview::Adequate | PrecautionReview::WithinThird => CheckStatus::Pass,
            PrecautionReview::Unverified => CheckStatus::UnverifiedBasis,
            PrecautionReview::Inadequate => CheckStatus::Fail,
        };
        let lengthwise = stand_ins::notes(&stand_ins::lengthwise_loads(&footing.id, lc), review == PrecautionReview::WithinThird);
        let mut ecc = CheckResult::assess(
            format!("en1997.6.5.4.eccentricity.{}.{}", footing.id, lc.id),
            part1,
            ClauseId::new("EN 1997-1", "6", "6.5.4"),
            subject_entity(&footing.id, path_w, &label.en, &label.de),
            loc("Large eccentricity", "Große Ausmitte"),
        )
        .utilization(Quantity::length_m(e_gov.abs()), Quantity::length_m(limit))
        .status(status)
        .annex(annex)
        .explanation(loc(
            &format!("e_perm={e_perm:.3} m, e_tot={e_tot:.3} m, {side}/3={limit:.3} m. {} Reference: {reference}; assessment: {assessment}.{}{}", finding.en, entries.en, lengthwise.en),
            &format!("e_perm={} m, e_tot={} m, {side}/3={} m. {} Nachweis: {reference}; Beurteilung: {assessment}.{}{}", semio_s_plugin_norm_compliance::german_number(format_args!("{e_perm:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{e_tot:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.3}")), finding.de, entries.de, lengthwise.de),
        ));
        for (_, field, copy) in open {
            let row = format!("footings[id={}].loadCases[id={}]", footing.id, lc.id);
            let entered = match field {
                "precautionReference" => lc.precaution_reference.is_some(),
                "precautionAssessment" => lc.precaution_assessment.is_some(),
                _ => lc.precaution_conclusion.is_some(),
            };
            let path = if entered { format!("{row}.{field}") } else { row };
            ecc = ecc.remedy(Remedy::advisory(subject_entity(&footing.id, &path, &label.en, &label.de), copy));
        }
        if review == PrecautionReview::Inadequate {
            let b_need = e_gov.abs() / share;
            ecc = ecc.remedy(Remedy::at_least(
                subject_entity(&footing.id, &if side == "L" { id_path("footings", &footing.id, "length") } else { path_w.to_string() }, &label.en, &label.de),
                Quantity::length_m(dimension),
                Quantity::length_m(b_need),
                loc(&format!("Widen the footing to at least {b_need:.2} m or provide adequate special precautions."), &format!("Fundament auf mindestens {} m verbreitern oder ausreichende besondere Maßnahmen vorsehen.", semio_s_plugin_norm_compliance::german_number(format_args!("{b_need:.2}")))),
            ));
        }
        let ecc = if review == PrecautionReview::Adequate { ecc } else { ecc.ndps(&share_rows) };
        report.push(owner.resting_on(ecc, if status == CheckStatus::Fail { f64::INFINITY } else { 0.0 }, &load).ndps(&accompanying).build());
        if annex == AnnexChoice::De {
            for (kern, load) in [(Kern::Permanent, &load[..1]), (Kern::Total, &load[..])] {
                report.push(kern_check(footing, lc, kern, part1, path_w, &owner, load));
            }
        }
    }
}

/// 🧭️ The direction of a footing a load acts in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Axis {
    Width,
    Length,
}

/// 📏️ The largest signed eccentricity along one side under characteristic permanent and variable actions; a relieving variable vertical load or moment is left out.
fn total_eccentricity(lc: &FoundationLoadCase, annex: AnnexChoice, axis: Axis) -> f64 {
    let shares = variable_shares(lc, annex);
    let (v_g, m_g) = (lc.vertical_permanent, if axis == Axis::Width { lc.moment_permanent } else { lc.moment_permanent_lengthwise.unwrap_or(0.0) });
    (0..shares.len().max(1))
        .flat_map(|lead| {
            let (moments, verticals) = (led_range(&shares, lead, |share| if axis == Axis::Width { share.moment } else { share.moment_l }), led_range(&shares, lead, |share| share.vertical));
            [moments.0, moments.1].into_iter().flat_map(move |m| [verticals.0, 0.0, verticals.1].map(|v| (m_g + m) / (v_g + v).max(1.0)))
        })
        .fold(0.0_f64, |worst, e| if e.abs() > worst.abs() { e } else { worst })
}

/// 📐️ The characteristic load levels of DIN 1054 A 6.6.5: permanent actions stay in the first kern (B/6), permanent and variable actions in the second kern (B/3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kern {
    Permanent,
    Total,
}

/// 📐️ With loads along the length the eccentricities are joined for a rectangle, e_B/B + e_L/L in the first kern and the root of the squares in the second, both stated as an equivalent e_B. DE only: the resultant stays in the kern of its load level, so no joint gapes under permanent actions and the base stays compressed up to its centroid under all actions (DIN 1054 A 6.6.5, first kern from the registry row [`KERN_PERMANENT_ID`], unverified; the second kern is twice as wide). Precaution evidence does not lift the limit. See [Dlubal](https://www.dlubal.com/de/downloads-und-infos/dokumente/online-handbuecher/rfem-6-concrete-foundations/005741).
fn kern_check(footing: &SpreadFoundation, lc: &FoundationLoadCase, kern: Kern, part1: &str, path_w: &str, owner: &missing_inputs::Owner<'_>, load: &[missing_inputs::Need]) -> CheckResult {
    let first = semio_s_plugin_norm_compliance::ndp_number(KERN_PERMANENT_ID, AnnexChoice::De);
    let slenderness = footing.width / footing.length.max(1e-9);
    let (id, e, ratio, limit_name, title, actions) = match kern {
        Kern::Permanent => ("kern", (lc.moment_permanent.abs() + lc.moment_permanent_lengthwise.unwrap_or(0.0).abs() * slenderness) / lc.vertical_permanent.max(1.0), first, "B/6", loc("Gaping joint under permanent actions", "Klaffende Fuge unter ständigen Einwirkungen"), loc("permanent actions", "ständige Einwirkungen")),
        Kern::Total => ("kern-total", total_eccentricity(lc, AnnexChoice::De, Axis::Width).hypot(total_eccentricity(lc, AnnexChoice::De, Axis::Length) * slenderness), 2.0 * first, "B/3", loc("Gaping joint beyond the centroid under all actions", "Klaffende Fuge über den Schwerpunkt hinaus unter allen Einwirkungen"), loc("permanent and variable actions", "ständige und veränderliche Einwirkungen")),
    };
    let limit = ratio * footing.width;
    let mut check = CheckResult::assess(format!("en1997.a6.6.5.{id}.{}.{}", footing.id, lc.id), part1, ClauseId::new("DIN 1054", "6", "A 6.6.5"), subject_entity(&footing.id, path_w, &owner.en, &owner.de), title)
        .utilization(Quantity::length_m(e), Quantity::length_m(limit))
        .annex(AnnexChoice::De)
        .explanation(loc(&format!("Characteristic {}: e={e:.3} m, {limit_name}={limit:.3} m.", actions.en), &format!("Charakteristische {}: e={} m, {limit_name}={} m.", actions.de, semio_s_plugin_norm_compliance::german_number(format_args!("{e:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.3}")))));
    if e > limit {
        let b_need = e / ratio;
        check = check.remedy(Remedy::at_least(
            subject_entity(&footing.id, path_w, &owner.en, &owner.de),
            Quantity::length_m(footing.width),
            Quantity::length_m(b_need),
            loc(&format!("Widen the footing to at least {b_need:.2} m to keep the resultant inside the kern."), &format!("Fundament auf mindestens {} m verbreitern, damit die Resultierende in der Kernweite bleibt.", semio_s_plugin_norm_compliance::german_number(format_args!("{b_need:.2}")))),
        ));
    }
    let accompanying = if kern == Kern::Total { accompanying_entries(lc) } else { Vec::new() };
    owner.resting_on(check, e / limit, load).ndp(KERN_PERMANENT_ID).ndps(&accompanying).build()
}

/// 🤝 Neighbours a settlement row names; the others are counted.
const NAMED_NEIGHBOURS: usize = 5;

/// 🤝 The settlement [m] that the neighbours of a footing add, and the sentence naming each with its share, the largest first.
fn neighbour_share(neighbours: &[(&SpreadFoundation, (f64, f64))], pick: fn(&(f64, f64)) -> f64) -> (f64, LocalizedCopy) {
    let mut shares: Vec<(&str, f64)> = neighbours.iter().map(|(footing, settlements)| (footing.id.as_str(), pick(settlements))).collect();
    let total: f64 = shares.iter().map(|(_, share)| share).sum();
    if shares.is_empty() {
        return (0.0, loc("", ""));
    }
    shares.sort_by(|a, b| b.1.total_cmp(&a.1));
    let (named, rest) = shares.split_at(shares.len().min(NAMED_NEIGHBOURS));
    let millimetres = |metres: f64| format!("{:.2}", metres * 1000.0);
    let mut en: Vec<String> = named.iter().map(|(id, share)| format!("{id} {} mm", millimetres(*share))).collect();
    let mut de: Vec<String> = named.iter().map(|(id, share)| format!("{id} {} mm", semio_s_plugin_norm_compliance::german_number(millimetres(*share)))).collect();
    if !rest.is_empty() {
        let others: f64 = rest.iter().map(|(_, share)| share).sum();
        en.push(format!("{} others {} mm", rest.len(), millimetres(others)));
        de.push(format!("{} weitere {} mm", rest.len(), semio_s_plugin_norm_compliance::german_number(millimetres(others))));
    }
    (total, loc(&format!(" Of this, {} mm come from the neighbouring footings: {}.", millimetres(total), en.join("; ")), &format!(" Davon stammen {} mm aus den Nachbarfundamenten: {}.", semio_s_plugin_norm_compliance::german_number(millimetres(total)), de.join("; "))))
}

/// ⚙️ Checks the uplift and the dimension bounds of one spread foundation.
#[allow(clippy::too_many_arguments, reason = "the extracted phase keeps the locals of its original function as explicit parameters")]
fn check_footing_uplift_and_bounds(
    doc: &En1997Snapshot,
    report: &mut CheckReport,
    annex: AnnexChoice,
    part1: &str,
    gwl: f64,
    footing: &SpreadFoundation,
    layer: &SoilLayer,
    label: &LocalizedCopy,
) {
    {
        let q_sls_max = service_pressure(footing, annex);
        let accompanying: Vec<&'static str> = footing.load_cases.iter().flat_map(accompanying_entries).collect();
        let (neighbours, neighbour_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| sls_pairs::neighbours_of(doc, footing));
        let (added, share) = neighbour_share(&neighbours, |settlements| settlements.0);
        let (added_elastic, share_elastic) = neighbour_share(&neighbours, |settlements| settlements.1);
        let ((own, gov_id, s_gov), cutoff_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_1::settlement_oedometric_with_gwl(&doc.layers, footing.width, footing.length, footing.embedment, q_sls_max, gwl));
        let s = own + added;
        let cutoff = part_1::settlement_cutoff_ratio();
        let gov_layer = doc.layers.iter().find(|l| l.id == gov_id).unwrap_or(layer);
        let gov_path = format!("layers[id={}].oedometricModulus", gov_layer.id);
        let path_limit = id_path("footings", &footing.id, "settlementLimit");
        let mut sett = CheckResult::assess(
            format!("en1997.6.6.settlement.{}", footing.id),
            part1,
            ClauseId::new("EN 1997-1", "6", "6.6"),
            subject_entity(&footing.id, &path_limit, &label.en, &label.de),
            loc("Serviceability settlement", "Setzung (GZ 2)"),
        )
        .utilization(Quantity::length_m(s), Quantity::length_m(footing.settlement_limit))
        .annex(annex)
        .ndps(&cutoff_rows)
        .ndps(&neighbour_rows)
        .explanation(loc(
            &format!("s={:.1} mm vs limit {:.1} mm (oedometric, GWL={:.1} m, layer {}).{}", s * 1000.0, footing.settlement_limit * 1000.0, gwl, gov_layer.id, share.en),
            &format!("s={} mm gegen Grenze {} mm (ödometrisch, GW={} m, Schicht {}).{}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", s * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", footing.settlement_limit * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", gwl)), gov_layer.id, share.de),
        ));
        if s > footing.settlement_limit {
            let s_other = (s - s_gov).max(0.0);
            let room = (footing.settlement_limit - s_other).max(footing.settlement_limit * 1e-6);
            let e_req = gov_layer.oedometric_modulus * (s_gov / room).max(1.0) * 1.02;
            sett = sett.remedy(Remedy::at_least(
                subject_entity(&gov_layer.id, &gov_path, &format!("Layer {}", gov_layer.id), &format!("Schicht {}", gov_layer.id)),
                Quantity::new(QuantityKind::Stress, gov_layer.oedometric_modulus),
                Quantity::new(QuantityKind::Stress, e_req),
                loc(&format!("Increase oedometric modulus of layer {} to at least {:.0} MPa.", gov_layer.id, e_req / 1e6), &format!("Steifemodul der Schicht {} auf mindestens {:.0} MPa erhöhen.", gov_layer.id, e_req / 1e6)),
            )).remedy(Remedy::at_least(
                subject_entity(&footing.id, &path_limit, &label.en, &label.de),
                Quantity::length_m(footing.settlement_limit),
                Quantity::length_m(s),
                loc("Raise the settlement limit to at least the computed settlement.", "Setzungsgrenze mindestens auf die berechnete Setzung anheben."),
            ));
        }
        if let Some(ratio) = part_1::remaining_stress_ratio(&doc.layers, footing.width, footing.length, footing.embedment, q_sls_max, gwl).filter(|_| s <= footing.settlement_limit) {
            let bottom = part_1::summed_depth(&doc.layers, footing.embedment);
            let ends = if doc.layers.iter().any(|l| l.depth_bottom > bottom) {
                loc(
                    &format!("s={:.1} mm vs limit {:.1} mm is outside the range of our model: it sums the settlement down to {bottom:.0} m, where σ_z/σ′_v0={ratio:.2} is still above {cutoff:.2}.", s * 1000.0, footing.settlement_limit * 1000.0),
                    &format!("s={} mm gegen Grenze {} mm liegt außerhalb des Bereichs unseres Modells: Es summiert die Setzung bis {bottom:.0} m Tiefe, wo σ_z/σ′_v0={} noch über {} liegt.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", s * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", footing.settlement_limit * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{ratio:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{cutoff:.2}"))),
                )
            } else {
                loc(
                    &format!("s={:.1} mm vs limit {:.1} mm covers only the entered layers: at their lower end ({bottom:.2} m) σ_z/σ′_v0={ratio:.2} is still above {cutoff:.2}, so the settlement below is missing.", s * 1000.0, footing.settlement_limit * 1000.0),
                    &format!("s={} mm gegen Grenze {} mm erfasst nur die eingegebenen Schichten: An ihrem unteren Ende ({} m) liegt σ_z/σ′_v0={} noch über {}, die Setzung darunter fehlt.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", s * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", footing.settlement_limit * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{bottom:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{ratio:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{cutoff:.2}"))),
                )
            };
            sett = sett
                .status(CheckStatus::UnverifiedBasis)
                .explanation(loc(&format!("{}{}", ends.en, share.en), &format!("{}{}", ends.de, share.de)))
                .remedy(Remedy::advisory(
                    subject_entity(&footing.id, "layers", &label.en, &label.de),
                    loc(&format!("Enter the soil layers with their unit weight γ′ down to the depth where σ_z falls to {cutoff:.2} σ′_v0, or down to the rock."), &format!("Die Bodenschichten mit ihrer Wichte γ′ bis zu der Tiefe eingeben, in der σ_z auf {} σ′_v0 abfällt, oder bis zum Fels.", semio_s_plugin_norm_compliance::german_number(format_args!("{cutoff:.2}")))),
                ));
        }
        let owner = missing_inputs::Owner { collection: "footings", id: &footing.id, en: label.en.clone(), de: label.de.clone(), annex };
        let loads: Vec<missing_inputs::Need> = std::iter::once(footing).chain(neighbours.iter().map(|(neighbour, _)| *neighbour)).flat_map(missing_inputs::footing_loads).collect();
        report.push(owner.resting_on(sett, s / footing.settlement_limit, &loads).ndps(&accompanying).build());
        let ((own_elastic, el_gov_id), depth_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_1::elastic_settlement_layered(&doc.layers, footing.width, footing.length, footing.embedment, q_sls_max));
        let s_el = own_elastic + added_elastic;
        let depth_factor = part_1::elastic_averaging_factor();
        let el_gov = doc.layers.iter().find(|l| l.id == el_gov_id).unwrap_or(gov_layer);
        let nu = el_gov.poisson_ratio.clamp(0.0, 0.49);
        let e_mod = el_gov.oedometric_modulus.max(1.0);
        let path_nu = format!("layers[id={}].poissonRatio", el_gov.id);
        let mut el = CheckResult::assess(
            format!("en1997.6.6.elastic.{}", footing.id),
            part1,
            ClauseId::new("EN 1997-1", "6", "F.2"),
            subject_entity(&footing.id, &path_nu, &label.en, &label.de),
            loc("Immediate elastic settlement (Annex F.2)", "Sofortsetzung elastisch (Anhang F.2)"),
        )
        .utilization(Quantity::length_m(s_el), Quantity::length_m(footing.settlement_limit))
        .annex(annex);
        el = missing_inputs::unsourced(
            el,
            s_el <= footing.settlement_limit,
            loc(
                &format!("s_el=p·B·(1−ν²)·I/E = {:.1} mm (ν={:.2}, E_oed={:.0} MPa, layer {}).{}", s_el*1000.0, nu, e_mod/1e6, el_gov.id, share_elastic.en),
                &format!("s_el=p·B·(1−ν²)·I/E = {} mm (ν={}, E_oed={:.0} MPa, Schicht {}).{}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", s_el*1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", nu)), e_mod/1e6, el_gov.id, share_elastic.de),
            ),
            ELASTIC_REASON,
        );
        if s_el > footing.settlement_limit {
            el = el.remedy(Remedy::at_least(
                subject_entity(&el_gov.id, &format!("layers[id={}].oedometricModulus", el_gov.id), &format!("Layer {}", el_gov.id), &format!("Schicht {}", el_gov.id)),
                Quantity::new(QuantityKind::Pressure, e_mod),
                Quantity::new(QuantityKind::Pressure, e_mod * s_el / footing.settlement_limit.max(1e-6)),
                loc("Increase oedometric modulus to reduce elastic settlement.", "Ödometermodul erhöhen, um Sofortsetzung zu reduzieren."),
            ));
        }
        if let Some(needed) = part_1::uncovered_averaging_depth(&doc.layers, footing.width, footing.embedment).filter(|_| s_el <= footing.settlement_limit) {
            el = el
                .status(CheckStatus::UnverifiedBasis)
                .explanation(loc(
                    &format!("s_el={:.1} mm averages the stiffness of the entered layers only; they end above {needed:.2} m ({depth_factor:.1} B under the base), so the ground below is unknown.{}", s_el * 1000.0, share_elastic.en),
                    &format!("s_el={} mm mittelt nur die Steifigkeit der eingegebenen Schichten; sie enden oberhalb von {} m ({} B unter der Sohle), der Baugrund darunter ist unbekannt.{}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", s_el * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{needed:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{depth_factor:.1}")), share_elastic.de),
                ))
                .remedy(Remedy::advisory(
                    subject_entity(&footing.id, "layers", &label.en, &label.de),
                    loc(&format!("Enter the soil layers down to at least {needed:.2} m."), &format!("Die Bodenschichten bis mindestens {} m Tiefe eingeben.", semio_s_plugin_norm_compliance::german_number(format_args!("{needed:.2}")))),
                ));
        }
        report.push(owner.resting_on(el, s_el / footing.settlement_limit, &loads).ndps(&accompanying).ndps(&depth_rows).ndps(&neighbour_rows).build());
    }
}

/// 🧲️ Reports the governing situation of one spread foundation.
#[allow(clippy::too_many_arguments, reason = "the extracted phase keeps the locals of its original function as explicit parameters")]
fn check_footing_governing_situation(
    doc: &En1997Snapshot,
    report: &mut CheckReport,
    annex: AnnexChoice,
    part1: &str,
    part2: &str,
    gk: u8,
    footing: &SpreadFoundation,
    path_w: &str,
    label: &LocalizedCopy,
    foot_gov_u: f64,
    foot_gov_sit: &str,
    foot_gov_check: &str,
) {
    let reached = ground_derivation::reached_depth(doc);
    let deepest = doc.investigations.iter().max_by(|a, b| a.depth.partial_cmp(&b.depth).unwrap_or(std::cmp::Ordering::Equal));
    let (subject_id, subject_path) = deepest.map_or((String::new(), "investigationDepth".to_string()), |i| (i.id.clone(), format!("investigations[id={}].depth", i.id)));
    let (z_min, depth_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| investigation_extent::footing_required_depth_m(footing, gk));
    let z_a = part_2::min_investigation_depth_for_gk(footing.width.min(footing.length), gk);
    let mut inv = CheckResult::assess(
        format!("en1997.2.4.2.investigation.{}", footing.id),
        part2,
        ClauseId::new("EN 1997-2", "2", "2.4.2"),
        subject_entity(&subject_id, &subject_path, "Ground investigation", "Baugrunderkundung"),
        loc("Minimum investigation depth", "Mindestaufschlusstiefe"),
    )
    .minimum(Quantity::length_m(reached), Quantity::length_m(z_min))
    .annex(annex)
    .ndps(&depth_rows)
    .explanation(loc(
        &format!("z={:.2} m ({}); GK{gk} requires embedment {:.2} m + z_a = max(6 m, 3 b_F) = {:.2} m, so ≥ {:.2} m.", reached, if deepest.is_some() { "deepest investigation point" } else { "declared depth" }, footing.embedment, z_a, z_min),
        &format!("z={} m ({}); GK{gk} fordert Einbindetiefe {} m + z_a = max(6 m, 3 b_F) = {} m, also ≥ {} m.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", reached)), if deepest.is_some() { "tiefster Erkundungspunkt" } else { "angegebene Tiefe" }, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", footing.embedment)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", z_a)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", z_min))),
    ));
    if reached < z_min {
        inv = inv.remedy(Remedy::at_least(
            subject_entity(&subject_id, &subject_path, "Ground investigation", "Baugrunderkundung"),
            Quantity::length_m(reached),
            Quantity::length_m(z_min),
            loc(&format!("Deepen investigation from {:.2} m to at least {:.2} m.", reached, z_min), &format!("Aufschlusstiefe von {} m auf mindestens {} m erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", reached)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", z_min)))),
        ));
    }
    report.push(inv.build());
    let governing = report.checks.iter().find(|c| foot_gov_u >= 0.0 && c.id == foot_gov_check).cloned();
    if let Some(governing) = governing {
        push_governing_situation_summary(report, format!("en1997.governing.situation.footing.{}", footing.id), part1, annex, subject_entity(&footing.id, path_w, &label.en, &label.de), foot_gov_sit, doc.design_approach, &governing);
    }
}

/// 🧭️ Rejects design-approach and design-situation spellings the factor tables do not know instead of silently falling back.
fn push_design_selection_check(doc: &En1997Snapshot, report: &mut CheckReport, part: &str) {
    let approach_key = doc.design_approach.as_str().to_ascii_lowercase().replace(['-', '_', ' ', '*'], "");
    let situation_key = doc.design_situation.as_str().to_ascii_lowercase().replace(['-', '_'], "");
    let approach_ok = matches!(approach_key.as_str(), "da1str" | "da1c1" | "da1geo" | "da1c2" | "da2" | "da2star" | "da2s" | "da3" | "geo3");
    let situation_ok = matches!(situation_key.as_str(), "bsp" | "bst" | "bsa" | "persistent" | "transient" | "accidental");
    let subject = subject_entity("", "designApproach", "Design approach", "Nachweisverfahren");
    let mut check = CheckResult::assess(
        "en1997.design.selection",
        part,
        ClauseId::new("EN 1997-1", "2", "2.4.7"),
        subject.clone(),
        loc("Design approach and situation", "Nachweisverfahren und Bemessungssituation"),
    )
    .annex(doc.annex)
    .explanation(loc(
        &format!("Approach '{}' and situation '{}' resolve to {} and {}.", doc.design_approach.labels().label_en, doc.design_situation.labels().label_en, parse_design_approach(doc.design_approach.as_str()).label(doc.annex), situation_short(doc.design_situation.as_str())),
        &format!("Nachweisverfahren '{}' und Situation '{}' werden zu {} und {} aufgelöst.", doc.design_approach.labels().label_de, doc.design_situation.labels().label_de, parse_design_approach(doc.design_approach.as_str()).label(doc.annex), situation_short(doc.design_situation.as_str())),
    ));
    if approach_ok && situation_ok {
        check = check.status(CheckStatus::Pass);
    } else {
        check = check.status(CheckStatus::Fail);
        if !approach_ok {
            check = check.remedy(Remedy::one_of(subject, vec!["da1Str".into(), "da1Geo".into(), "da2".into(), "da2Star".into(), "da3".into(), "geo3".into()], loc("Select a known design approach.", "Ein bekanntes Nachweisverfahren wählen.")));
        }
        if !situation_ok {
            check = check.remedy(Remedy::one_of(subject_entity("", "designSituation", "Design situation", "Bemessungssituation"), vec!["persistent".into(), "transient".into(), "accidental".into()], loc("Select BS-P, BS-T or BS-A.", "BS-P, BS-T oder BS-A wählen.")));
        }
    }
    report.push(check.build());
}

/// 🧱️ Ground-model consistency of one layer (EN 1997-1 §2.4.3, DIN 4020): positive thickness, no gap or overlap with the next layer, γ′ < γ, φ′ ∈ [0°, 50°], c′, c_u ≥ 0, E_oed > 0.
fn layer_model_check(doc: &En1997Snapshot, layer: &SoilLayer, annex: AnnexChoice, part: &str) -> CheckResult {
    let label = loc(&format!("Layer {}", layer.id), &format!("Schicht {}", layer.id));
    let target = |field: &str| subject_entity(&layer.id, &id_path("layers", &layer.id, field), &label.en, &label.de);
    let mut check = CheckResult::assess(
        format!("en1997.layer.model.{}", layer.id),
        part,
        ClauseId::new("EN 1997-1", "2", "2.4.3"),
        target("depthTop"),
        loc("Ground model consistency", "Baugrundmodell Konsistenz"),
    )
    .annex(annex);
    let mut problems_en: Vec<String> = Vec::new();
    let mut problems_de: Vec<String> = Vec::new();
    let mut failed = false;
    let mut note = |en: &str, de: &str| {
        problems_en.push(en.into());
        problems_de.push(de.into());
    };
    if layer.depth_bottom <= layer.depth_top {
        failed = true;
        note("thickness not positive", "Schichtdicke nicht positiv");
        check = check.remedy(Remedy::at_least(target("depthBottom"), Quantity::length_m(layer.depth_bottom), Quantity::length_m(layer.depth_top + 0.1), loc("Make the layer at least 0.1 m thick.", "Schicht mindestens 0,1 m dick machen.")));
    }
    let mut sorted: Vec<&SoilLayer> = doc.layers.iter().collect();
    sorted.sort_by(|a, b| a.depth_top.partial_cmp(&b.depth_top).unwrap_or(std::cmp::Ordering::Equal));
    if let Some(pos) = sorted.iter().position(|l| std::ptr::eq(*l, layer)) {
        if let Some(next) = sorted.get(pos + 1) {
            if (next.depth_top - layer.depth_bottom).abs() > 1e-6 {
                failed = true;
                note("gap or overlap with the next layer", "Lücke oder Überlappung zur nächsten Schicht");
                check = check.remedy(Remedy::exactly(
                    subject_entity(&next.id, &id_path("layers", &next.id, "depthTop"), &format!("Layer {}", next.id), &format!("Schicht {}", next.id)),
                    Quantity::length_m(next.depth_top),
                    Quantity::length_m(layer.depth_bottom),
                    loc("Start the next layer where this layer ends.", "Nächste Schicht dort beginnen lassen, wo diese endet."),
                ));
            }
        }
    }
    let weightless = layer.gamma_prime == 0.0;
    if weightless {
        note("γ′ is 0, so every stress below the groundwater level is too small", "γ′ ist 0, daher ist jede Spannung unter dem Grundwasserspiegel zu klein");
        check = check.remedy(Remedy::advisory(target("gammaPrime"), loc("Enter: buoyant unit weight γ′.", "Eingeben: Wichte unter Auftrieb γ′.")));
    }
    let strengthless = !missing_inputs::layer_strength(layer).given;
    if strengthless {
        note("φ′, c′ and c_u are all 0, so the layer has no strength", "φ′, c′ und c_u sind alle 0, daher hat die Schicht keine Festigkeit");
        check = check.remedy(Remedy::advisory(target("phiPrimeDeg"), loc("Enter: strength of the soil layer, φ′, c′ or c_u.", "Eingeben: Festigkeit der Bodenschicht, φ′, c′ oder c_u.")));
    }
    let open = weightless || strengthless;
    if layer.gamma_prime >= layer.gamma {
        failed = true;
        note("γ′ not below γ", "γ′ nicht kleiner als γ");
        check = check.remedy(Remedy::at_most(target("gammaPrime"), Quantity::new(QuantityKind::Dimensionless, layer.gamma_prime), Quantity::new(QuantityKind::Dimensionless, (layer.gamma - 9_810.0).max(1_000.0)), loc("Set γ′ = γ − γw.", "γ′ = γ − γw setzen.")));
    }
    if !(0.0..=50.0).contains(&layer.phi_prime_deg) {
        failed = true;
        note("φ′ outside 0°…50°", "φ′ außerhalb 0°…50°");
        check = check.remedy(Remedy::one_of(target("phiPrimeDeg"), vec!["0".into(), "30".into(), "50".into()], loc("Set φ′ within 0°…50°.", "φ′ im Bereich 0°…50° wählen.")));
    }
    if layer.cohesion_effective < 0.0 || layer.cohesion_undrained < 0.0 {
        failed = true;
        note("negative cohesion", "negative Kohäsion");
        check = check.remedy(Remedy::at_least(target("cohesionEffective"), Quantity::new(QuantityKind::Pressure, layer.cohesion_effective), Quantity::new(QuantityKind::Pressure, 0.0), loc("Cohesion must not be negative.", "Kohäsion darf nicht negativ sein.")));
    }
    if layer.oedometric_modulus <= 0.0 {
        failed = true;
        note("E_oed not positive", "E_oed nicht positiv");
        check = check.remedy(Remedy::at_least(target("oedometricModulus"), Quantity::new(QuantityKind::Stress, layer.oedometric_modulus), Quantity::new(QuantityKind::Stress, 1.0e6), loc("Set a positive oedometric modulus.", "Positiven Steifemodul setzen.")));
    }
    let verdict_en = if failed || open { problems_en.join("; ") } else { "layer consistent".into() };
    let verdict_de = if failed || open { problems_de.join("; ") } else { "Schicht konsistent".into() };
    check
        .status(if failed { CheckStatus::Fail } else if open { CheckStatus::UnverifiedBasis } else { CheckStatus::Pass })
        .explanation(loc(
            &format!("Layer {} ({}) {:.1}…{:.1} m, φ′={:.1}°, c_u={:.0} kPa: {verdict_en}.", layer.id, layer.soil_type.labels().label_en, layer.depth_top, layer.depth_bottom, layer.phi_prime_deg, layer.cohesion_undrained / 1000.0),
            &format!("Schicht {} ({}) {}…{} m, φ′={}°, c_u={:.0} kPa: {verdict_de}.", layer.id, layer.soil_type.labels().label_de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", layer.depth_top)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", layer.depth_bottom)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", layer.phi_prime_deg)), layer.cohesion_undrained / 1000.0),
        ))
        .build()
}
