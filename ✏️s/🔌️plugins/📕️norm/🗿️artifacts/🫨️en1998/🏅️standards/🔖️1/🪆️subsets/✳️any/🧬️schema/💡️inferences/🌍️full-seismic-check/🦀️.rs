//! 🌍️ The full seismic check of the EN 1998 inference: the clause-by-clause evaluation across the claimed parts. See [`super`].

use super::*;
use semio_s_artifact_norm_en1998_model::zero_paths;
use semio_s_plugin_norm_compliance::{fault_copy, rests_on_zeros, statement_faults, zero_basis, CheckStatus, ZeroBasis};

#[path = "🏢️building-regularity-and-base-shear-checks/🦀️.rs"]
mod building_regularity_and_base_shear_checks;
use building_regularity_and_base_shear_checks::{check_building_base_shear};

#[path = "🧩️building-details/🦀️.rs"]
mod building_details;
use building_details::{check_building_details, check_capacity_joints, check_site_ground};

use semio_s_artifact_norm_en1998_inferences_structural::check_building_systems;

/// 🌍️ The zone exemption of a site whose reference acceleration is 0. It holds only where the document states the 0 with its source; an unstated 0 may be a forgotten entry and leaves the exemption open.
fn zone_zero(document: &En1998Snapshot, annex: AnnexChoice, id: String) -> CheckResult {
    let (field, en, de, value) = match annex {
        AnnexChoice::De => ("sApR", "plateau spectral acceleration S_aP,R of the site", "Spektralbeschleunigung S_aP,R des Standorts im Plateau", document.site.s_ap_r),
        _ => ("aGr", "reference peak ground acceleration a_gR of the site", "Referenz-Spitzenwert der Bodenbeschleunigung a_gR des Standorts", document.site.a_gr),
    };
    let subject = SubjectRef::new("", format!("site.{field}"), lc(en, de));
    let check = CheckResult::assess(id, "DIN EN 1998-1/NA", ClauseId::new("EN 1998-1", "1", "3.2.1"), subject.clone(), lc("Very low seismicity exemption", "Befreiung bei sehr geringer Seismizität"));
    if value != 0.0 {
        return confirm(check, &[Need::new("", "site", field, en, de, value)]).annex(annex).build();
    }
    let check = check.not_applicable(lc("In cases of very low seismicity EN 1998 need not be observed.", "Bei sehr geringer Seismizität braucht EN 1998 nicht beachtet zu werden."));
    rests_on_zeros(check, vec![subject], document.stated(), zero_paths(annex), || document.zero_entries()).annex(annex).build()
}

/// 0️⃣ One failed row for each statement about a zero that the document contradicts.
fn check_stated_zeros(document: &En1998Snapshot, annex: AnnexChoice, report: &mut CheckReport) {
    let statements = document.stated();
    report.extend(statement_faults(statements, zero_paths(annex), &document.zero_entries()).into_iter().map(|(index, fault)| {
        let path = &statements[index].path;
        let name = semio_s_artifact_norm_en1998_schema::inputs::names::field(path);
        let copy = fault_copy(fault, &LocalizedCopy::new(name.en.clone(), name.de.clone()));
        let subject = SubjectRef::new("", path.clone(), lc(&format!("Stated 0: {}", name.en), &format!("Bestätigte 0: {}", name.de)));
        CheckResult::assess(format!("en1998.statedZero.{}", index + 1), "DIN EN 1998-1/NA", ClauseId::new("EN 1998-1", "1", "3.2.1"), subject.clone(), lc("Stated 0", "Bestätigte 0"))
            .status(CheckStatus::Fail)
            .annex(annex)
            .explanation(copy)
            .remedy(Remedy::advisory(subject, lc("Withdraw the statement, or correct the entry.", "Bestätigung zurücknehmen oder den Eintrag berichtigen.")))
            .build()
    }));
}

/// 📋️ Full EN 1998 evaluate across claimed parts (scoped; empty lists → NotApplicable).
pub fn check_full_seismic(document: &En1998Snapshot) -> CheckReport {
    check_full_seismic_scoped(document, Scope::All, &mut |_| true)
}

/// 🎯️ The full seismic check restricted to `scope` (`step(fraction)` is polled once per building and returns `false` to cancel): the parts `integrity` (annex gate, site and referential checks), `buildings-na`, `bridges-na`, `assessments-na`, `silos-na`, `tanks-na`, `foundations-na`, `walls-na`, `towers-na` or one row of `buildings`, `bridges`, `assessments`, `silos`, `tanks`, `foundations`, `retainingWalls`, `towers`; the ordered concatenation of the units in [`En1998Units`] is [`check_full_seismic`].
pub fn check_full_seismic_scoped(document: &En1998Snapshot, scope: Scope<'_>, step: &mut dyn FnMut(f32) -> bool) -> CheckReport {
    let mut report = CheckReport::default();
    let entered = document;
    let (used, refused) = semio_s_artifact_norm_en1998_schema::inputs::model_range::usable(entered);
    let document = &used;
    let annex_params = match resolve_annex(document) {
        Ok(p) => p,
        Err(fail) => {
            if scope.part("integrity") {
                report.push(fail);
            }
            return report;
        }
    };
    let annex = annex_params.choice();
    let (a_g, s, tb, tc, td) = annex_params.ground_params();
    let gamma_i = part_1::gamma_i(document.site.importance_class);
    let action = action_ndps(&annex_params, || part_1::gamma_i(document.site.importance_class));

    if scope.part("integrity") {
    if matches!(annex_params, AnnexParams::En { .. }) {
        let annex = AnnexChoice::En;
        let combo = na_de::GroundCombo::from(document.site.de_ground_combo);
        let en_g = document.site.en_ground_type.letter();
        let expected_combo = match en_g {
            'A' => na_de::GroundCombo::AR,
            'B' => na_de::GroundCombo::BR,
            'C' => na_de::GroundCombo::CR,
            'D' | 'E' => na_de::GroundCombo::CS,
            _ => na_de::GroundCombo::BR,
        };
        let combo_ok = combo == expected_combo;
        let token = match en_g {
            'A' => "A-R",
            'C' => "C-R",
            'D' | 'E' => "C-S",
            _ => "B-R",
        };
        let mut zc = CheckResult::assess(
            "en1998.site.deNaConsistencyUnderEn",
            "EN 1998-1",
            ClauseId::new("EN 1998-1", "1", "3.2.1"),
            SubjectRef::new("", "site.deGroundCombo", lc("DE ground combo", "DE-Baugrundkombination")),
            lc("DE NA combo consistent with EN site", "DE-NA Kombination konsistent mit EN-Standort"),
        )
        .status(if combo_ok { semio_s_plugin_norm_compliance::CheckStatus::Pass } else { semio_s_plugin_norm_compliance::CheckStatus::Fail })
        .annex(annex)
        .explanation(lc(
            &format!("The DE ground combination is {}; the EN ground type {en_g} corresponds to {token}.", document.site.de_ground_combo.as_str()),
            &format!("Die DE-Untergrundkombination ist {}; dem EN-Baugrundtyp {en_g} entspricht {token}.", document.site.de_ground_combo.as_str()),
        ));
        if !combo_ok {
            zc = zc.remedy(Remedy::one_of(
                SubjectRef::new("", "site.deGroundCombo", lc("DE ground combo", "DE-Baugrundkombination")),
                vec![token.to_string()],
                lc(&format!("Align the DE ground combination with the EN ground type: {token}."), &format!("Die DE-Baugrundkombination an die EN-Baugrundklasse anpassen: {token}.")),
            ));
        }
        report.push(zc.build());
    }

    if matches!(annex, AnnexChoice::De) {
        let derived = na_de::a_gr_from_s_ap_r(document.site.s_ap_r);
        if document.site.a_gr > 0.0 && (document.site.a_gr - derived).abs() > 1e-9 {
            let contradicts = document.site.s_ap_r == 0.0 && matches!(zero_basis(document.stated(), zero_paths(annex), "site.sApR", || document.zero_entries()), ZeroBasis::Stated(_));
            let explanation = if contradicts {
                lc(
                    &format!("S_aP,R is stated as meant to be 0, but the entered a_gR={:.3} m/s² gives a seismic action for the same site.", document.site.a_gr),
                    &format!("S_aP,R ist als gemeinte 0 bestätigt, das eingegebene a_gR={} m/s² gibt für denselben Standort aber eine Erdbebeneinwirkung an.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", document.site.a_gr))),
                )
            } else {
                lc(
                    &format!("DE annex derives a_gR={derived:.3} m/s² from S_aP,R={:.3} m/s²; the entered a_gR={:.3} m/s² is ignored for the spectrum.", document.site.s_ap_r, document.site.a_gr),
                    &format!("DE-NA leitet a_gR={} m/s² aus S_aP,R={} m/s² ab; das eingegebene a_gR={} m/s² wird für das Spektrum ignoriert.", semio_s_plugin_norm_compliance::german_number(format_args!("{derived:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", document.site.s_ap_r)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", document.site.a_gr))),
                )
            };
            let action = if contradicts {
                lc("Set a_gR to 0, or withdraw the stated 0 and enter S_aP,R.", "a_gR auf 0 setzen oder die Bestätigung der 0 zurücknehmen und S_aP,R eintragen.")
            } else {
                lc(&format!("Set a_gR to {derived:.3} m/s², the value of S_aP,R (or switch annex to EN)."), &format!("a_gR auf {} m/s² setzen, den Wert aus S_aP,R (oder Anhang EN wählen).", semio_s_plugin_norm_compliance::german_number(format_args!("{derived:.3}"))))
            };
            report.push(
                CheckResult::assess(
                    "en1998.site.aGr.derived",
                    "DIN EN 1998-1/NA",
                    ClauseId::new("EN 1998-1", "1", "3.2.1"),
                    SubjectRef::new("", "site.aGr", lc("Reference PGA a_gR", "Bezugsspitzenwert a_gR")),
                    lc("DE a_gR derived from plateau acceleration S_aP,R", "DE a_gR aus Plateau-Beschleunigung S_aP,R"),
                )
                .status(if contradicts { CheckStatus::Fail } else { CheckStatus::Warning })
                .annex(annex)
                .explanation(explanation)
                .remedy(Remedy::advisory(SubjectRef::new("", "site.aGr", lc("Reference PGA a_gR", "Bezugsspitzenwert a_gR")), action))
                .build(),
            );
        }
    }

    check_site_ground(&mut report, document, annex);
    push_referential_integrity(&mut report, entered, annex);
    semio_s_artifact_norm_en1998_schema::inputs::model_range::checks(refused, annex).into_iter().for_each(|check| report.push(check));
    if a_g <= 0.0 {
        report.push(zone_zero(document, annex, "en1998.site.zone0".to_owned()));
    }
    check_stated_zeros(document, annex, &mut report);
    }

    let low_seismicity = a_g <= 0.0;

    if document.buildings.is_empty() && scope.part("buildings-na") {
        report.push(
            CheckResult::assess("en1998.1.buildings.na", "DIN EN 1998-1", ClauseId::new("EN 1998-1", "1", "4"), SubjectRef::whole(lc("Buildings", "Hochbauten")), lc("Building seismic checks", "Hochbau-Erdbebennachweise"))
                .not_applicable(lc("No buildings in the subject.", "Keine Hochbauten im Gegenstand."))
                .annex(annex)
                .build(),
        );
    }

    for (index, building) in document.buildings.iter().enumerate().filter(|(index, _)| scope.admits("buildings", *index)).inspect(|_| isolate()) {
        if !step(0.0) {
            report.push(cancelled_check(annex));
            return report;
        }
        let bid = &building.id;
        let bpath = id_sel("buildings", bid);
        let blabel = lc(&building.name, &building.name);
        if low_seismicity {
            report.push(zone_zero(document, annex, format!("en1998.1.{bid}.zone0")));
            continue;
        }
        let (masses, heights, total_mass, t1) = check_building_base_shear(annex, &mut report, s, tc, building, bid, &bpath, &blabel, &action);
        check_building_details(annex, &mut report, gamma_i, a_g, s, building, document.buildings.get(index + 1), document.joints.iter().any(|joint| joint.building_id == *bid), bid, &bpath, &blabel, t1, &action);
        check_capacity_joints(&mut report, annex, building, &document.joints, bid);
        let systems = if building.systems.is_empty() {
            report.push(
                CheckResult::assess(format!("en1998.1.{bid}.system.na"), "DIN EN 1998-1", ClauseId::new("EN 1998-1", "1", "5"), SubjectRef::new(bid, format!("{bpath}.systems"), blabel.clone()), lc("Structural system", "Aussteifungssystem"))
                    .not_applicable(lc("No structural systems defined.", "Keine Aussteifungssysteme definiert."))
                    .annex(annex)
                    .build(),
            );
            continue;
        } else {
            &building.systems
        };
        check_building_systems(document, annex, &mut report, gamma_i, a_g, s, tb, tc, td, building, bid, &bpath, &blabel, &masses, &heights, total_mass, t1, systems, &action);
    }

    evaluate_bridges(&mut report, document, &annex_params, gamma_i, a_g, s, tb, tc, td, scope);
    evaluate_isolation_systems(&mut report, document, &annex_params, gamma_i, a_g, s, tb, tc, td, scope);
    evaluate_pier_bases(&mut report, document, &annex_params, a_g, s, tb, tc, td, scope);
    evaluate_assessments(&mut report, document, &annex_params, gamma_i, a_g, s, tb, tc, td, scope);
    evaluate_silos_tanks(&mut report, document, &annex_params, gamma_i, a_g, s, tb, tc, td, scope);
    evaluate_foundations_walls(&mut report, document, &annex_params, a_g, s, tb, tc, td, gamma_i, scope);
    evaluate_towers(&mut report, document, &annex_params, gamma_i, a_g, s, tb, tc, td, scope);
    for (index, case) in document.cases.iter().enumerate() {
        if !scope.admits("cases", index) {
            continue;
        }
        isolate();
        if !step(0.0) {
            report.push(cancelled_check(annex));
            return report;
        }
        check_frp_association(&mut report, document, annex, case);
        report.extend(crate::case_catalogue::evaluate_design_case(
            &semio_s_plugin_norm_compliance::design_case::DesignCase::from(case),
            annex,
        ));
    }

    report
}


/// 🛑 A cancelled evaluation is incomplete: it must never read as compliant, so it carries one Fail check.
fn cancelled_check(annex: AnnexChoice) -> CheckResult {
    CheckResult::assess(
        "en1998.cancelled",
        "DIN EN 1998-1",
        ClauseId::new("EN 1998-1", "1", "2"),
        SubjectRef::whole(lc("Evaluation", "Auswertung")),
        lc("Evaluation cancelled, the report is incomplete", "Auswertung abgebrochen, der Bericht ist unvollständig"),
    )
    .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
    .annex(annex)
    .explanation(lc("The run was cancelled before every building was checked; no verdict can be derived.", "Der Lauf wurde abgebrochen, bevor alle Gebäude geprüft waren; es ist kein Urteil ableitbar."))
    .remedy(Remedy::one_of(SubjectRef::whole(lc("Evaluation", "Auswertung")), vec!["rerun".into()], lc("Run the evaluation again to completion.", "Auswertung erneut vollständig ausführen.")))
    .build()
}
