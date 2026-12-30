//! 🧱️ EN 1993 member checks: `check_full_steel_structure` verifies every member against EN 1993-1-1 and then runs the special element checks.

use super::*;

#[path = "class4-basis.rs"]
mod class4_basis;

#[path = "🏷️section-class-checks/🦀️.rs"]
mod section_class_checks;
use section_class_checks::{check_section_class};

#[path = "🧮️action-resistance-checks/🦀️.rs"]
mod action_resistance_checks;
use action_resistance_checks::{check_uls_actions, check_sls_deflection};

#[path = "📈️member-profile/🦀️.rs"]
mod member_profile;

#[path = "🧾️vid-checks/🦀️.rs"]
mod vid_checks;
pub use vid_checks::{fire_ltb_summary, torsional_summary, FireLtbSummary, TorsionalSummary};

//#region 🔖️ComplianceHelpers
pub fn check_full_steel_structure(document: &En1993Snapshot) -> CheckReport {
    let mut report = CheckReport::default();
    check_scoped(document, Scope::default(), true, &mut report);
    report
}

/// 🧱️ Referential integrity, duplicate ids and the empty-document verdict: the first unit of the ordered fold.
pub fn check_integrity(document: &En1993Snapshot) -> Vec<CheckResult> {
    let mut report = CheckReport::default();
    check_scoped(document, Scope::nothing(), true, &mut report);
    report.checks
}

/// 🎯️ Every check whose subject is the row `id` of `collection` (a scope tag of [`Scope`]); the unit of incremental evaluation.
pub fn check_entity(document: &En1993Snapshot, collection: &str, id: &str) -> Vec<CheckResult> {
    let mut report = CheckReport::default();
    check_scoped(document, Scope::row(collection, id), false, &mut report);
    report.checks
}

/// 🫙️ Whether the document carries no row of any checked collection: its one verdict is `en1993.empty` and no row is checked.
pub fn subject_is_empty(document: &En1993Snapshot) -> bool {
    document.members.is_empty()
        && document.joints.is_empty()
        && document.fatigue_details.is_empty()
        && document.fire_exposures.is_empty()
        && document.cold_formed_members.is_empty()
        && document.plated_panels.is_empty()
        && document.silo_shells.is_empty()
        && document.tension_components.is_empty()
        && document.bridge_fatigue.is_empty()
        && document.tower_legs.is_empty()
        && document.piles.is_empty()
        && document.crane_runways.is_empty()
        && document.storeys.is_empty()
        && document.restraints.is_empty()
        && document.built_up_members.is_empty()
        && document.weld_groups.is_empty()
        && document.parametric_sections.is_empty()
        && document.hollow_joints.is_empty()
        && document.joint_rows.is_empty()
        && document.frame_nodes.is_empty()
        && document.frame_bars.is_empty()
        && document.joint_plates.is_empty()
        && document.foundation_blocks.is_empty()
        && document.fatigue_stresses.is_empty()
        && document.buckling_lengths.is_empty()
        && document.forming_gains.is_empty()
        && document.fastened_joints.is_empty()
        && document.material_ductility.is_empty()
        && document.cases.is_empty()
}

/// 🔖️ The registry rows behind the shared resistances of one member, the section class included: area, both section moduli, flexural and lateral torsional buckling coefficients.
struct MemberReads {
    area: Vec<&'static str>,
    w_y: Vec<&'static str>,
    w_z: Vec<&'static str>,
    flexural: Vec<&'static str>,
    lateral: Vec<&'static str>,
}

fn check_scoped(document: &En1993Snapshot, scope: Scope<'_>, integrity: bool, report: &mut CheckReport) {
    let annex = document.annex;
    let mut params = AnnexParams::for_choice(annex);
    let first = report.checks.len();
    if integrity {
        push_referential_integrity(report, document);
        push_input_domain(report, document);
        governing_dimensions::push_smaller_entries(report, document);
    }
    let own = governing_dimensions::governing(document);
    let document = &*own;

    if integrity && subject_is_empty(document)
    {
        report.push(
            CheckResult::assess(
                "en1993.empty",
                "DIN EN 1993-1-1",
                ClauseId::new("EN 1993", "1-1", "1"),
                SubjectRef::whole(loc("Steel structure", "Stahltragwerk")),
                loc("Subject presence", "Gegenstand vorhanden"),
            )
            .annex(annex)
            .not_applicable(loc("No members, special elements or design cases to check.", "Keine Bauteile, Sonderelemente oder Bemessungsfälle zu prüfen."))
            .build(),
        );
        return;
    }

    for member in document.members.iter().filter(|m| scope.admits("members", &m.id)) {
        let Some(section) = find_section(document, &member.section_id) else { continue };
        let Some(material) = find_material(document, &member.material_id) else { continue };
        let kind = member_kind(member.member_type.as_str());
        let (class, class_reads) = record_ndp_reads(|| part_1_1::section_class_rolled_i(section, material.fy));
        check_section_class(annex, report, member, section, class, &class_reads);
        if part_1_1::hollow_route_open(section) {
            report.push(
                CheckResult::assess(
                    format!("en1993.6.3.1.route.{}", member.id),
                    "DIN EN 1993-1-1",
                    ClauseId::new("EN 1993-1-1", "6", "6.3.1"),
                    subject_member(member, &format!("sections[id={}].fabrication", section.id)),
                    loc("Hollow section fabrication route", "Herstellungsart des Hohlprofils"),
                )
                .annex(annex)
                .explanation(loc(
                    "The buckling curve of Table 6.2 depends on the fabrication route of the hollow section (hot finished: a, a0 for S460; cold formed: c). Choose it on the section; no curve is assumed, so the buckling and ultimate rows of this member are not evaluated.",
                    "Die Knickspannungslinie nach Tabelle 6.2 hängt von der Herstellungsart des Hohlprofils ab (warmgefertigt: a, a0 bei S460; kaltgefertigt: c). Herstellungsart am Querschnitt wählen; es wird keine Linie angenommen, daher werden die Knick- und Grenzzustandszeilen dieses Bauteils nicht ausgewertet.",
                )).status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
                .build(),
            );
            continue;
        }
        if !member.web_material_id.is_empty() {
            if let Some(web) = find_material(document, &member.web_material_id) {
                section_class_checks::check_hybrid_class(annex, report, member, section, material, web, AnnexParams::for_choice(annex));
            }
        }
        let (a_res, area_reads) = record_ndp_reads(|| if class == 4 { part_1_1::effective_area_class4(section, material.fy) } else { section.area });
        let (w_y, w_y_reads) = record_ndp_reads(|| part_1_1::bending_modulus_y(section, class, material.fy));
        let w_z = if class == 4 {
            section.w_el_z * (a_res / section.area.max(1e-12)).min(1.0)
        } else if class <= 2 {
            section.w_pl_z
        } else {
            section.w_el_z
        };
        let iy = part_1_1::radius_of_gyration(section.iy, section.area);
        let iz = part_1_1::radius_of_gyration(section.iz, section.area);
        let curve_y = part_1_1::buckling_curve_rolled_i(section, 'y', material.fy);
        let curve_z = part_1_1::buckling_curve_rolled_i(section, 'z', material.fy);
        let class4_factor = (a_res / section.area.max(1e-12)).min(1.0).sqrt();
        let lambda_y = part_1_1::lambda_bar(member.buckling_length_y, iy, material.e_modulus, material.fy) * class4_factor;
        let lambda_z = part_1_1::lambda_bar(member.buckling_length_z, iz, material.e_modulus, material.fy) * class4_factor;
        let ((chi_y, chi_z), flexural) = record_ndp_reads(|| (part_1_1::chi(lambda_y, curve_y), part_1_1::chi(lambda_z, curve_z)));
        let n_b_rd_y = part_1_1::buckling_resistance_n(a_res, material.fy, chi_y, params);
        let n_b_rd_z = part_1_1::buckling_resistance_n(a_res, material.fy, chi_z, params);
        let n_b_rd = n_b_rd_y.min(n_b_rd_z);
        let m_cr = member_m_cr(member, section, material, member.ltb_length.max(member.ltb_restraint_spacing));
        let lambda_lt = part_1_1::lambda_lt(w_y, material.fy, m_cr);
        let curve_lt = part_1_1::ltb_curve_table_6_4(section);
        let (chi_lt, lateral) = record_ndp_reads(|| part_1_1::chi_lt(lambda_lt, curve_lt));
        let area = [class_reads.clone(), area_reads].concat();
        let w_z_reads = if class == 4 { area.clone() } else { class_reads.clone() };
        let reads = MemberReads { w_y: [class_reads, w_y_reads].concat(), w_z: w_z_reads, area, flexural, lateral };
        let m_b_rd = part_1_1::ltb_resistance_nm(w_y, material.fy, chi_lt, params);
        let combinations = combine_member_actions(document, &member.id);
        if let Some(count) = unexhausted_opposition(document, &member.id) {
            report.push(
                CheckResult::assess(
                    format!("en1993.integrity.members.{}.combinations", member.id),
                    "EN 1993 integrity",
                    ClauseId::new("EN 1990", "6", "6.4.3.2"),
                    subject_member(member, &format!("members[id={}].id", member.id)),
                    loc("Load combinations tried", "Untersuchte Lastkombinationen"),
                )
                .annex(annex)
                .explanation(loc(
                    &format!("{count} load cases of this member work against each other. Every subset is tried for up to {EXHAUSTIVE_ACTIONS}; here only the relief per single effect was, so an interaction could be worse. Merge load cases that act together."),
                    &format!("{count} Lastfälle dieses Bauteils wirken gegeneinander. Bis {EXHAUSTIVE_ACTIONS} werden alle Teilmengen untersucht, hier nur die Entlastung je Einzelschnittgröße; eine Interaktion kann ungünstiger sein. Gemeinsam wirkende Lastfälle zusammenfassen."),
                ))
                .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
                .build(),
            );
        }
        if uls_rows(&combinations).is_empty() {
            let at_the_leg = document.tower_legs.iter().any(|t| t.member_id == member.id && t.actions.iter().any(|a| a.force != 0.0));
            let from_the_frame = document.frame_member_bases.iter().any(|b| b.member_id == member.id && b.basis == semio_s_artifact_norm_en1993_model::MemberForceBasis::FrameDerived);
            let (why, enter) = if from_the_frame {
                (
                    loc("The forces of this member follow from the frame, which gives no design forces, so its resistance is not verified.", "Die Schnittgrößen dieses Bauteils folgen aus dem Rahmen, der keine Bemessungsschnittgrößen liefert, daher ist seine Tragfähigkeit nicht nachgewiesen."),
                    loc("Complete the bars, supports and loads of the frame.", "Stäbe, Lager und Lasten des Rahmens vervollständigen."),
                )
            } else {
                (
                    loc("No action is entered for this member, so its resistance is not verified.", "Für dieses Bauteil ist keine Einwirkung eingegeben, daher ist seine Tragfähigkeit nicht nachgewiesen."),
                    loc("Enter the actions of this member with their load cases.", "Einwirkungen dieses Bauteils mit ihren Lastfällen eingeben."),
                )
            };
            let row = CheckResult::assess(
                format!("en1993.6.2.uls.{}", member.id),
                "DIN EN 1993-1-1",
                ClauseId::new("EN 1993-1-1", "6", "6.2"),
                subject_member(member, &format!("members[id={}].id", member.id)),
                loc("ULS action effects", "Einwirkungen im GZT"),
            )
            .annex(annex);
            report.push(
                if at_the_leg && !from_the_frame {
                    row.not_applicable(loc(
                        "The actions of this member are entered at its tower leg and verified there; it has no member actions of its own.",
                        "Die Einwirkungen dieses Bauteils sind an seinem Turmstiel eingegeben und dort nachgewiesen; eigene Bauteileinwirkungen hat es nicht.",
                    ))
                } else {
                    row.explanation(why).status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis).remedy(Remedy::advisory(subject_member(member, &format!("members[id={}].id", member.id)), enter))
                }
                .build(),
            );
        }
        let from = report.checks.len();
        let mut uls = CheckReport::default();
        check_uls_actions(annex, &mut uls, params, member, section, material, &kind, class, a_res, w_y, w_z, iy, iz, curve_y, curve_z, lambda_y, lambda_z, chi_y, chi_z, n_b_rd_y, n_b_rd_z, n_b_rd, m_cr, lambda_lt, chi_lt, m_b_rd, &combinations, &reads);
        for check in uls.checks {
            let estimated = class4_basis::needs_effective_section(class, &check.id);
            report.push(if estimated { check.citing(&["ndp.en1993.1-1.class4-effective-section"]) } else { check });
        }
        check_sls_deflection(annex, report, member, section, material, w_y, &combinations);
        forgotten_entries::note_zero_actions(report, from, document, &member.id, |_| true);
    }

    check_special_elements(document, annex, params, scope, report);
    vid_checks::check_vids(document, annex, params, scope, report);
    for case in document.cases.iter().filter(|case| scope.admits("cases", &case.id)) {
        report.extend(crate::case_catalogue::evaluate_design_case(&semio_s_plugin_norm_compliance::design_case::DesignCase::from(case), annex));
    }
    stand_ins::apply(report, first, document);
    compare_moment_ratios(document, report, first);
    senseless_values::apply(report, first, document);
    governing_dimensions::raise_both_entries(&mut report.checks[first..], document);
    governing_dimensions::keep_remedies_in_the_strength_table(&mut report.checks[first..]);
    governing_dimensions::keep_recalled_numbers_open(&mut report.checks[first..]);
    let checks = std::mem::take(&mut report.checks);
    *report = CheckReport::default();
    report.extend(checks);
}

/// 📐️ The check families that rest on the end moment ratio ψ of a member and the scope tag that evaluates them.
const MOMENT_RATIO_CHECKS: [(&str, &str); 12] = [
    ("en1993.6.3.2.mb.", "members"),
    ("en1993.6.3.3.inta.", "members"),
    ("en1993.6.3.3.intb.", "members"),
    ("en1993.6.3.2.3.rolled.", "vidMembers"),
    ("en1993.6.3.2.4.cf.", "vidMembers"),
    ("en1993.1-4.5.5.", "memberProperties"),
    ("en1993.1-2.4.2.3.ltb.", "vidFire"),
    ("en1993.1-2.4.2.3.int.", "vidFire"),
    ("en1993.1-1.6.3.2.mcrfe.", "restraints"),
    ("en1993.1-1.6.3.4.general.", "restraints"),
    ("en1993.1-1.6.3.5.lm.", "restraints"),
    ("en1993.1-1.5.2.member.", "frameBars"),
];

/// 📐️ Opens every check that holds with the entered ψ = 0 but not with ψ = 1: a ratio that was forgotten is stored as zero and is favourable.
fn compare_moment_ratios(document: &En1993Snapshot, report: &mut CheckReport, first: usize) {
    let mut twin: Option<(&str, String, Vec<CheckResult>)> = None;
    for index in first..report.checks.len() {
        let check = &report.checks[index];
        let Some((tag, id)) = MOMENT_RATIO_CHECKS.iter().find_map(|(family, tag)| check.id.strip_prefix(family).map(|id| (*tag, if *tag == "members" { check.subject.entity_id.clone() } else { id.to_owned() }))) else { continue };
        if !stand_ins::holds(check) {
            continue;
        }
        let member = match tag {
            "vidFire" => document.fire_exposures.iter().find(|f| f.id == id).map(|f| &f.member_id),
            "restraints" => document.restraints.iter().find(|r| r.id == id).map(|r| &r.member_id),
            "frameBars" => document.frame_bars.iter().find(|b| b.id == id).map(|b| &b.member_id),
            _ => Some(&id),
        };
        let Some(member) = member.and_then(|m| document.members.iter().find(|x| x.id == *m)) else { continue };
        if member.end_moment_ratio_psi != 0.0 || member.moment_diagram == semio_s_artifact_norm_en1993_model::MomentDiagram::Uniform {
            continue;
        }
        if twin.as_ref().is_none_or(|(t, i, _)| *t != tag || *i != id) {
            let mut uniform = document.clone();
            uniform.members.iter_mut().filter(|m| m.id == member.id).for_each(|m| m.end_moment_ratio_psi = 1.0);
            twin = Some((tag, id.clone(), check_entity(&uniform, tag, &id)));
        }
        let fails = twin.as_ref().is_some_and(|(_, _, checks)| checks.iter().any(|t| t.id == report.checks[index].id && !(t.utilization <= 1.0)));
        if fails {
            stand_ins::disclose(&mut report.checks[index], &[stand_ins::moment_ratio(&member.id)]);
        }
    }
}
//#endregion 🔖️ComplianceHelpers
