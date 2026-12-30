//! ©️ EN 1994 compliance report: En1994Snapshot → CheckReport for beams, columns, slabs, fire (EN 1994-1-2) and bridges (EN 1994-2).

use semio_s_artifact_norm_en1994_checks::catalogue::registry_rows as rows;
use semio_s_artifact_norm_en1994_checks::{case_catalogue, catalogue as cat, names, part_1_1, part_1_2, part_2, part_column, part_en1990, part_slab, part_studs, AnnexParams};
use semio_s_artifact_norm_en1994_model::{CharacteristicAction, CompositeBeam, CompositeColumn, CompositeSlab, En1994Snapshot, SteelSection, Stud};
use semio_s_plugin_norm_compliance::incremental_evaluation::Scope;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckBuilder, CheckReport, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, Remedy, SubjectRef, UnitId};

#[path = "🏗️beams/🦀️.rs"]
mod beams;

#[path = "➕️extensions/🦀️.rs"]
mod extensions;


pub use semio_s_artifact_norm_en1994_compliance_shared::inputs::{input_bounds, InputBound};
use semio_s_artifact_norm_en1994_compliance_shared::*;
use semio_s_artifact_norm_en1994_compliance_fire as fire_and_bridge;

#[path = "🧱️slabs/🦀️.rs"]
mod slabs;

fn push_dual_source_action_check(report: &mut CheckReport, annex: AnnexChoice, member_id: &str, path: &str, action: &CharacteristicAction) {
    let fatigue_load = action.kind == semio_s_artifact_norm_en1994_model::ActionKind::Fatigue && (action.q_area_pa.abs() > 1e-12 || action.f_k_n.abs() > 1e-12);
    let dual = action.kind != semio_s_artifact_norm_en1994_model::ActionKind::Fatigue && action.q_area_pa.abs() > 1e-12 && action.f_k_n.abs() > 1e-12;
    let bad = dual || fatigue_load;
    let leaf = if action.f_k_n.abs() > 1e-12 || action.kind == semio_s_artifact_norm_en1994_model::ActionKind::Fatigue { "fKN" } else { "qAreaPa" };
    let subject = SubjectRef::new(member_id, format!("{path}.{leaf}"), lc(format!("Action {}", action.id), format!("Einwirkung {}", action.id)));
    let mut chk = head(annex, format!("en1994.action.single-source.{member_id}.{}", action.id), "1990", "6.1", subject, "Single characteristic load source", "Eine charakteristische Lastquelle")
        .informative(if action.kind == semio_s_artifact_norm_en1994_model::ActionKind::Fatigue { stress(action.delta_sigma_k_pa) } else if action.f_k_n.abs() > 1e-12 { force(action.f_k_n) } else { stress(action.q_area_pa) })
        .explanation(lc(
            if fatigue_load { format!("Fatigue action {} must not carry an area load or a point force; use Δσ_k/Δτ_k only.", action.id) } else if dual { format!("Action {} sets both an area load and a point force; keep exactly one characteristic source.", action.id) } else { format!("Action {} uses a single characteristic source (area or point force).", action.id) },
            if fatigue_load { format!("Ermüdungseinwirkung {} darf weder Flächenlast noch Einzellast tragen; nur Δσ_k/Δτ_k.", action.id) } else if dual { format!("Einwirkung {} setzt Flächenlast und Einzellast; genau eine charakteristische Quelle belassen.", action.id) } else { format!("Einwirkung {} nutzt eine charakteristische Quelle (Fläche oder Einzellast).", action.id) },
        ));
    if bad {
        chk = chk.utilization(dim(2.0), dim(1.0)).status(CheckStatus::Fail).remedy(Remedy::at_most(SubjectRef::new(member_id, format!("{path}.fKN"), lc(format!("Action {}", action.id), format!("Einwirkung {}", action.id))), force(action.f_k_n), force(0.0), lc("Clear the conflicting force field.", "Konfliktierende Kraftgröße löschen.")));
    }
    let at_action = |leaf: &str| SubjectRef::new(member_id, format!("{path}.{leaf}"), lc(format!("Action {}", action.id), format!("Einwirkung {}", action.id)));
    if action.kind == semio_s_artifact_norm_en1994_model::ActionKind::Fatigue {
        if !bad && action.delta_sigma_k_pa.abs() < 1.0 && action.delta_tau_k_pa.abs() < 1.0 {
            chk = chk.evidence_only(CheckStatus::UnverifiedBasis).explanation(lc(format!("Fatigue action {} has no stress range (Δσ_k and Δτ_k are 0) and enters no check.", action.id), format!("Ermüdungseinwirkung {} hat keine Schwingbreite (Δσ_k und Δτ_k sind 0) und geht in keinen Nachweis ein.", action.id)));
            chk = inputs::open(chk, true, at_action, &[inputs::Gap::new("deltaSigmaKPa", "stress range Δσ", "Spannungsschwingbreite Δσ"), inputs::Gap::new("deltaTauKPa", "shear stress range Δτ", "Schubspannungsschwingbreite Δτ")]);
        }
    } else if action.q_area_pa.abs() <= 1e-12 && action.f_k_n.abs() <= 1e-12 {
        chk = chk.evidence_only(CheckStatus::UnverifiedBasis).explanation(lc(format!("Action {} carries no load (area load and point force are 0) and adds nothing to any combination. Enter one of the two values or remove the action.", action.id), format!("Einwirkung {} hat keine Last (Flächenlast und Einzellast sind 0) und trägt zu keiner Kombination bei. Einen der beiden Werte eingeben oder die Einwirkung entfernen.", action.id)));
        chk = inputs::open(chk, true, at_action, &[inputs::Gap::new("qAreaPa", "area load q", "Flächenlast q"), inputs::Gap::new("fKN", "point force F", "Einzellast F")]);
    }
    report.push(chk.build());
}

/// ©️ Complete EN 1994 assessment of one snapshot: every member check, then fire and bridge checks.
pub fn evaluate(document: &En1994Snapshot) -> CheckReport {
    evaluate_scoped(document, Scope::All)
}

/// 🧹️ Drops the NDP reads logged outside any check, so the next check reports only its own reads whatever ran before it on this thread.
fn discard_ndp_reads() {
    let _ = semio_s_plugin_norm_compliance::drain_ndp_reads();
}

/// 🎯️ The evaluation restricted to `scope`: the parts `empty`, `fire-rating`, `bridge-kind` (verdicts) or one row of `beams`, `columns`, `slabs`, `cases`, `fireBeams`, `fireSlabs`, `fireColumns`, `bridgeBeams`; the ordered concatenation of the units in [`En1994Units`] is [`evaluate`].
pub fn evaluate_scoped(document: &En1994Snapshot, scope: Scope<'_>) -> CheckReport {
    model_limits::placed(document, model_limits::hold(document, assemble(document, scope).checks), |moved| assemble(moved, Scope::All))
}

/// 🧱️ The rows of `scope` as the formulas give them, before [`model_limits::hold`].
fn assemble(document: &En1994Snapshot, scope: Scope<'_>) -> CheckReport {
    let mut report = CheckReport::default();
    let annex = document.annex;
    discard_ndp_reads();
    if document.beams.is_empty() && document.columns.is_empty() && document.slabs.is_empty() {
        if scope.part("empty") {
            report.push(head(annex, "en1994.subject.empty".into(), "1994-1-1", "1", SubjectRef::whole(lc("Composite structure", "Verbundtragwerk")), "Subject presence", "Gegenstand vorhanden").not_applicable(lc("No beams, columns or slabs to assess.", "Keine Träger, Stützen oder Decken zur Bewertung.")).build());
        }
        report.extend(case_catalogue::evaluate_design_cases(annex, &document.cases, scope).checks);
        return report;
    }
    for (_, beam) in document.beams.iter().enumerate().filter(|(index, _)| scope.admits("beams", *index)) {
        discard_ndp_reads();
        inputs::beam_inputs(&mut report, document, beam);
        let own = with_plate_strength(document, beam);
        let document = &*own;
        beams::evaluate_beam(&mut report, document, beam);
        extensions::beam_extensions(&mut report, document, beam);
        for action in &beam.actions {
            push_dual_source_action_check(&mut report, annex, &beam.id, &format!("beams[id={}].actions[id={}]", beam.id, action.id), action);
        }
    }
    for (_, col) in document.columns.iter().enumerate().filter(|(index, _)| scope.admits("columns", *index)) {
        discard_ndp_reads();
        inputs::column_inputs(&mut report, document, col);
        let own = part_column::with_plate_strength(col);
        let col = &*own;
        columns::evaluate_column(&mut report, document, col);
        extensions::column_extensions(&mut report, document, col);
    }
    for (_, slab) in document.slabs.iter().enumerate().filter(|(index, _)| scope.admits("slabs", *index)) {
        discard_ndp_reads();
        inputs::slab_inputs(&mut report, document, slab);
        slabs::evaluate_slab(&mut report, document, slab);
        for action in &slab.actions {
            push_dual_source_action_check(&mut report, annex, &slab.id, &format!("slabs[id={}].actions[id={}]", slab.id, action.id), &CharacteristicAction::from(action));
        }
    }
    discard_ndp_reads();
    fire_and_bridge::evaluate_fire(&mut report, document, scope);
    discard_ndp_reads();
    fire_and_bridge::evaluate_bridge(&mut report, document, scope);
    discard_ndp_reads();
    report.extend(case_catalogue::evaluate_design_cases(annex, &document.cases, scope).checks);
    report
}
