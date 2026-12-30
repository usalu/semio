//! ⚓️ EN 1992 anchor evaluation: EN 1990 combination of anchor actions and the EN 1992-4 resistances.

use super::*;
use crate::member_evaluation::missing_inputs::{idle_action, idle_fields, missing_input, no_load, noted, unread_action, unread_fields, zero_note};

/// 🏋️ The characteristic (N, V) of one anchor action in N: line and point sources add to N_k, M_k acts as a force couple over h_ef, the magnitudes of T_k over c1 and of the punching shear add to V_k in its direction.
fn characteristic_anchor_effects(anchor: &Anchor, a: &LoadCaseActions) -> [f64; 7] {
    use semio_s_artifact_norm_en1992_model::ActionSource as Source;
    let source = match a.source {
        Source::Udl => a.g_k_line.abs() + a.q_k_line.abs(),
        Source::Point => a.point_force.abs(),
        Source::External => 0.0,
    };
    let couple = if anchor.h_ef > 0.0 { a.m_k.abs() / anchor.h_ef } else { 0.0 };
    let twist = if anchor.c1 > 0.0 { a.t_k.abs() / anchor.c1 } else { 0.0 };
    [0.0, a.n_k + source + couple, a.v_k + (twist + a.v_k_punch.abs()).copysign(a.v_k), 0.0, 0.0, 0.0, 0.0]
}

/// ⚖️ The EN 1990 combinations of an anchor (see [`combine`]) as design N_Ed and V_Ed.
pub fn combine_anchor_actions(anchor: &Anchor, factors: &semio_s_plugin_norm_compliance::ActionFactors) -> Vec<DesignEffects> {
    combine(&CharacteristicActions::of(&anchor.actions, |a| characteristic_anchor_effects(anchor, a)), factors)
}

/// 🧱 The concrete failures whose resistance grows with the edge distance: without one they are calculated as if no edge were near, an upper bound.
const EDGE_BOUND: [&str; 3] = ["en1992-4.cone.", "en1992-4.splitting.", "en1992-4.pryout."];

/// 🧱 The concrete failures that have no resistance without an edge distance.
const EDGE_NEEDED: [&str; 2] = ["en1992-4.edge.", "en1992-4.interaction."];

/// 🧱 What the concrete checks of an anchor assume, because the document has no field for it, in English and German.
const FAR_EDGES: (&str, &str) = (
    " Assumed because the document has no field for them: a second edge distance c2 out of reach and a member thickness h of 2 h_ef; no compliant verdict. Verify both separately.",
    " Angenommen, weil das Dokument dafür kein Feld hat: ein zweiter Randabstand c2 außer Reichweite und eine Bauteildicke h von 2 h_ef; kein Konformitätsnachweis. Beides gesondert nachweisen.",
);

/// 🔩 What the pull-out row assumes without a head larger than the shaft, in English and German.
const HEAD_ASSUMED: (&str, &str) = (
    " No head larger than the shaft is entered, so a head of 2 d is assumed; no compliant verdict.",
    " Es ist kein Kopf eingegeben, der größer als der Schaft ist, daher ist ein Kopf von 2 d angenommen; kein Konformitätsnachweis.",
);

/// 🧱 A concrete check under [`FAR_EDGES`]: it stays open while it holds and keeps its failure.
fn open_edges(check: CheckBuilder, utilisation: f64) -> CheckBuilder {
    if within_limit(utilisation) { check.status(CheckStatus::UnverifiedBasis) } else { check }
}

/// 📚 The registry row of the γ_c that the combination is held against.
fn gamma_c_row(effect: &DesignEffects) -> &'static str {
    if effect.is_accidental() { "ndp.en1992.m-01.gamma-c-accidental" } else { "ndp.en1992.m-01.gamma-c-persistent" }
}

#[path = "🩹️minimal-remedies/🦀️.rs"]
mod minimal_remedies;

/// ⚓️ Evaluate anchors with EN 1990-combined characteristic actions + EN 1992-4 resistances: tension checks take the largest N_Ed, shear checks the largest |V_Ed| and the interaction the worst coincident pair of the ultimate and accidental combinations, concrete failure with the γ_c of the situation of each combination and steel failure with the persistent γ_Ms, for which the registry has no accidental row (safe side); every failing check carries the minimal one-click remedies of [`minimal_remedies`].
pub fn evaluate_anchor(doc: &En1992Snapshot, anchor: &Anchor) -> Vec<CheckResult> {
    let mut results = evaluate_anchor_unsolved(doc, anchor);
    minimal_remedies::attach_minimal_remedies(doc, anchor, &mut results);
    results
}

/// ⚓️ The anchor checks without the solved remedies; the remedy search re-evaluates through this.
pub fn evaluate_anchor_unsolved(doc: &En1992Snapshot, anchor: &Anchor) -> Vec<CheckResult> {
    comparable(anchor_rows(doc, anchor))
}

fn anchor_rows(doc: &En1992Snapshot, anchor: &Anchor) -> Vec<CheckResult> {
    effort::add(effort::EVALUATION);
    let annex = doc.annex;
    let label = l(
        &format!("{} — Anchor {}", doc.title, anchor.id),
        &format!("{} — Dübel {}", doc.title, anchor.id),
    );
    let mut out = bound_failures(annex, &anchor.id, &label, anchor_input_bounds(anchor));
    if !out.is_empty() {
        return out;
    }
    let reads = |action: &LoadCaseActions, field: &str| {
        use semio_s_artifact_norm_en1992_model::ActionSource as Source;
        match field {
            "gKLine" | "qKLine" => action.source == Source::Udl,
            "pointForce" => action.source == Source::Point,
            _ => true,
        }
    };
    let unread = |action: &LoadCaseActions| unread_fields(action, |field| reads(action, field));
    let idle = |action: &LoadCaseActions| idle_fields(action, |field| reads(action, field)).filter(|_| unread(action).is_empty());
    if anchor.actions.iter().all(|action| idle(action).is_some()) {
        let target = SubjectRef::new(&anchor.id, format!("anchors[id={}].actions", anchor.id), label);
        out.push(no_load(CheckResult::assess(format!("en1992-4.no-load.{}", anchor.id), part_4(), ClauseId::new("EN 1992-4", "§7", "7"), target.clone(), l("Anchor actions", "Dübeleinwirkungen")).annex(annex), target));
        return out;
    }
    let effects = combine_anchor_actions(anchor, &record_ndp_reads(|| doc.action_factors()).0);
    let subject = |field: &str| SubjectRef::new(&anchor.id, format!("anchors[id={}].{field}", anchor.id), label.clone());
    let levers: [(bool, &str, LocalizedCopy, LocalizedCopy); 2] = [
        (anchor.h_ef <= 0.0 && anchor.actions.iter().any(|a| a.m_k != 0.0), "hEf", l("A moment is entered but the embedment depth is not (h_ef = 0), so the moment gives no tension force.", "Ein Moment ist angegeben, die Verankerungstiefe aber nicht (h_ef = 0), daher ergibt das Moment keine Zugkraft."), l("Enter the effective embedment depth.", "Wirksame Verankerungstiefe angeben.")),
        (anchor.c1 <= 0.0 && anchor.actions.iter().any(|a| a.t_k != 0.0), "c1", l("A torsional moment is entered but the edge distance is not (c_1 = 0), so the moment gives no shear force.", "Ein Torsionsmoment ist angegeben, der Randabstand aber nicht (c_1 = 0), daher ergibt das Moment keine Querkraft."), l("Enter the edge distance.", "Randabstand angeben.")),
    ];
    for (missing, field, reason, action) in levers {
        if missing {
            let check = CheckResult::assess(format!("en1992-4.lever-{field}.{}", anchor.id), part_4(), ClauseId::new("EN 1992-4", "§7", "7"), subject(field), l("Anchor lever arm", "Hebelarm des Dübels")).annex(annex);
            out.push(missing_input(check, CheckStatus::Fail, subject(field), reason, action));
        }
    }
    for action in &anchor.actions {
        let field = |leaf: &str| subject(&format!("actions[id={}].{leaf}", action.id));
        let check = CheckResult::assess(format!("en1992-4.unread-action.{}.{}", anchor.id, action.id), part_4(), ClauseId::new("EN 1992-4", "§7", "7"), field("source"), l("Action values in the combinations", "Einwirkungswerte in den Kombinationen")).annex(annex);
        match idle(action) {
            Some(fields) => out.push(idle_action(check, field, action, &fields)),
            None => out.extend(unread_action(check, field, action, &unread(action))),
        }
    }
    if out.iter().any(|row| row.status == CheckStatus::Fail) {
        return out;
    }
    let (no_pull, no_push) = (zero_note(&anchor.actions, "nK", reads), zero_note(&anchor.actions, "vK", reads));
    let far = l(FAR_EDGES.0, FAR_EDGES.1);
    let (far_pull, far_push) = (noted(&no_pull, far.clone()), noted(&no_push, far.clone()));
    let factor = |e: &DesignEffects| record_ndp_reads(|| part_4::gamma_mc(annex, e.is_accidental())).0;
    let (Some(tension), Some(shear)) = (governing_design(&effects, |e| e.n_ed), governing_design(&effects, |e| e.v_ed.abs())) else { return out };
    let (Some(pull), Some(push)) = (governing_design(&effects, |e| e.n_ed * factor(e)), governing_design(&effects, |e| e.v_ed.abs() * factor(e))) else { return out };
    let (n_ed, v_ed) = (tension.n_ed.max(0.0), shear.v_ed.abs());

    let n_rd_s = part_4::steel_resistance_n(anchor.a_s, anchor.f_uk, anchor.f_yk);
    let s = CheckResult::assess(format!("en1992-4.steel.{}", anchor.id), part_4(), ClauseId::new("EN 1992-4", "§7.2.1.4", "7.2.1.4"), SubjectRef::new(&anchor.id, format!("anchors[id={}].aS", anchor.id), label.clone()), l("Anchor steel tension", "Dübel Stahlzugtragfähigkeit")).remedies_attached_by("attach_minimal_remedies")
        .utilization(force_n(n_ed), force_n(n_rd_s.max(1.0)))
        .annex(annex)
        .explanation(noted(&no_pull, l(
            &format!("Anchor steel: N_Ed={:.1} kN ≤ N_Rd,s={:.1} kN ({})", n_ed / 1e3, n_rd_s / 1e3, tension.combination_id),
            &format!("Dübel Stahlzug: N_Ed={} kN ≤ N_Rd,s={} kN ({})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_rd_s / 1e3)), tension.combination_id),
        )));
    out.push(ndps(s.ndps(&tension.reads), &[]).build());

    if let Some(sls) = governing_by(&effects, "sls_qp", |e| e.n_ed) {
        let n_sls = sls.n_ed.max(0.0);
        let ss = CheckResult::assess(format!("en1992-4.steel.sls.{}", anchor.id), part_4(), ClauseId::new("EN 1992-4", "§7.2.1.4", "7.2.1.4"), SubjectRef::new(&anchor.id, format!("anchors[id={}].actions", anchor.id), label.clone()), l("Anchor tension SLS (ψ₂)", "Dübel Zugkraft GZG (ψ₂)"))
            .informative(force_n(n_sls))
            .annex(annex)
            .explanation(noted(&no_pull, l(
                &format!("Anchor SLS: N_Ed,qp={:.1} kN ({}). No limit of the standard is known for this force; the steel is verified in the ultimate limit state.", n_sls / 1e3, sls.combination_id),
                &format!("Dübel GZG: N_Ed,qp={} kN ({}). Für diese Kraft ist keine Grenze der Norm bekannt; der Stahl wird im Grenzzustand der Tragfähigkeit nachgewiesen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_sls / 1e3)), sls.combination_id),
            )));
        out.push(ndps(ss.ndps(&sls.reads), &[]).build());
    }

    let (n_ed, v_ed_steel, v_ed) = (pull.n_ed.max(0.0), v_ed, push.v_ed.abs());
    let n_rd_c = part_4::cone_resistance_n(annex, anchor.f_ck, anchor.h_ef, anchor.cracked, anchor.c1, pull.is_accidental());
    let c = CheckResult::assess(format!("en1992-4.cone.{}", anchor.id), part_4(), ClauseId::new("EN 1992-4", "§7.2.1.5", "7.2.1.5"), SubjectRef::new(&anchor.id, format!("anchors[id={}].hEf", anchor.id), label.clone()), l("Concrete cone", "Betonausbruchkegel")).remedies_attached_by("attach_minimal_remedies")
        .utilization(force_n(n_ed), force_n(n_rd_c.max(1.0)))
        .field("anchor-cone", vec![Station::ratio_of(&[0.0, 0.0], force_n(n_ed), force_n(n_rd_c.max(1.0)))])
        .annex(annex)
        .explanation(noted(&far_pull, l(
            &format!("Concrete cone: N_Ed={:.1} kN ≤ N_Rd,c={:.1} kN ({})", n_ed / 1e3, n_rd_c / 1e3, pull.combination_id),
            &format!("Betonausbruchkegel: N_Ed={} kN ≤ N_Rd,c={} kN ({})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_rd_c / 1e3)), pull.combination_id),
        )));
    let c = open_edges(c, n_ed / n_rd_c.max(1.0));
    out.push(ndps(c.ndps(&pull.reads).ndp(gamma_c_row(pull)), &[]).build());

    let n_rd_p = part_4::pullout_resistance_n(annex, anchor.d, anchor.head_diameter, anchor.f_ck, anchor.cracked, pull.is_accidental());
    let p = CheckResult::assess(format!("en1992-4.pullout.{}", anchor.id), part_4(), ClauseId::new("EN 1992-4", "§7.2.1.6", "7.2.1.6"), SubjectRef::new(&anchor.id, format!("anchors[id={}].aS", anchor.id), label.clone()), l("Pull-out", "Herausziehen")).remedies_attached_by("attach_minimal_remedies")
        .utilization(force_n(n_ed), force_n(n_rd_p.max(1.0)))
        .annex(annex)
        .explanation(noted(&if anchor.head_diameter > anchor.d { no_pull.clone() } else { noted(&no_pull, l(HEAD_ASSUMED.0, HEAD_ASSUMED.1)) }, l(
            &format!("Pull-out: N_Ed={:.1} kN ≤ N_Rd,p={:.1} kN ({})", n_ed / 1e3, n_rd_p / 1e3, pull.combination_id),
            &format!("Herausziehen: N_Ed={} kN ≤ N_Rd,p={} kN ({})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_rd_p / 1e3)), pull.combination_id),
        )));
    let head_entered = anchor.head_diameter > anchor.d;
    let p = if head_entered || !within_limit(n_ed / n_rd_p.max(1.0)) { p } else { p.status(CheckStatus::UnverifiedBasis).remedy(Remedy::advisory(subject("headDiameter"), l("Enter the head diameter.", "Kopfdurchmesser eingeben."))) };
    out.push(ndps(p.ndps(&pull.reads).ndp(gamma_c_row(pull)), &["ndp.en1992.fa-04.1"]).build());

    let n_rd_sp = part_4::splitting_resistance_n(annex, anchor.f_ck, anchor.h_ef, anchor.c1, anchor.d, anchor.head_diameter, anchor.cracked, pull.is_accidental());
    let sp = CheckResult::assess(format!("en1992-4.splitting.{}", anchor.id), part_4(), ClauseId::new("EN 1992-4", "§7.2.1.7", "7.2.1.7"), SubjectRef::new(&anchor.id, format!("anchors[id={}].c1", anchor.id), label.clone()), l("Splitting", "Spalten")).remedies_attached_by("attach_minimal_remedies")
        .utilization(force_n(n_ed), force_n(n_rd_sp.max(1.0)))
        .annex(annex)
        .explanation(noted(&far_pull, l(
            &format!("Splitting: N_Ed={:.1} kN ≤ N_Rd,sp={:.1} kN ({})", n_ed / 1e3, n_rd_sp / 1e3, pull.combination_id),
            &format!("Spalten: N_Ed={} kN ≤ N_Rd,sp={} kN ({})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_rd_sp / 1e3)), pull.combination_id),
        )));
    let sp = open_edges(sp, n_ed / n_rd_sp.max(1.0));
    out.push(ndps(sp.ndps(&pull.reads).ndp(gamma_c_row(pull)), &[]).build());

    if let Some(n_rd_cb) = part_4::blowout_resistance_n(annex, anchor.f_ck, anchor.h_ef, anchor.c1, anchor.d, anchor.head_diameter, pull.is_accidental()) {
        let cb = CheckResult::assess(format!("en1992-4.blowout.{}", anchor.id), part_4(), ClauseId::new("EN 1992-4", "§7.2.1.8", "7.2.1.8"), subject("c1"), l("Side-face blow-out", "Seitlicher Betonausbruch")).remedies_attached_by("attach_minimal_remedies")
            .utilization(force_n(n_ed), force_n(n_rd_cb.max(1.0)))
            .annex(annex)
            .explanation(noted(&far_pull, l(
                &format!("Blow-out (c1 ≤ 0.5 h_ef): N_Ed={:.1} kN ≤ N_Rd,cb={:.1} kN ({})", n_ed / 1e3, n_rd_cb / 1e3, pull.combination_id),
                &format!("Seitlicher Ausbruch (c1 ≤ 0,5 h_ef): N_Ed={} kN ≤ N_Rd,cb={} kN ({})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_rd_cb / 1e3)), pull.combination_id),
            )));
        let cb = open_edges(cb, n_ed / n_rd_cb.max(1.0));
        out.push(ndps(cb.ndps(&pull.reads).ndp(gamma_c_row(pull)), &[]).build());
    }

    let n_rd_pr = part_4::pryout_resistance_n(annex, anchor.f_ck, anchor.h_ef, anchor.cracked, anchor.c1, push.is_accidental());
    let pr = CheckResult::assess(format!("en1992-4.pryout.{}", anchor.id), part_4(), ClauseId::new("EN 1992-4", "§7.2.2.4", "7.2.2.4"), SubjectRef::new(&anchor.id, format!("anchors[id={}].hEf", anchor.id), label.clone()), l("Pry-out", "Hebelausbruch")).remedies_attached_by("attach_minimal_remedies")
        .utilization(force_n(v_ed), force_n(n_rd_pr.max(1.0)))
        .annex(annex)
        .explanation(noted(&far_push, l(
            &format!("Pry-out: V_Ed={:.1} kN ≤ V_Rd,cp={:.1} kN ({})", v_ed / 1e3, n_rd_pr / 1e3, push.combination_id),
            &format!("Hebelausbruch: V_Ed={} kN ≤ V_Rd,cp={} kN ({})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_rd_pr / 1e3)), push.combination_id),
        )));
    let pr = open_edges(pr, v_ed / n_rd_pr.max(1.0));
    out.push(ndps(pr.ndps(&push.reads).ndp(gamma_c_row(push)), &["ndp.en1992.fa-03.1"]).build());

    let v_rd = part_4::edge_resistance_n(annex, anchor.d, anchor.h_ef, anchor.f_ck, anchor.c1, anchor.cracked, push.is_accidental());
    let e = CheckResult::assess(format!("en1992-4.edge.{}", anchor.id), part_4(), ClauseId::new("EN 1992-4", "§7.2.2.5", "7.2.2.5"), SubjectRef::new(&anchor.id, format!("anchors[id={}].c1", anchor.id), label.clone()), l("Edge breakout shear", "Randausbruch Querkraft")).remedies_attached_by("attach_minimal_remedies")
        .utilization(force_n(v_ed), force_n(v_rd.max(1.0)))
        .annex(annex)
        .explanation(noted(&far_push, l(
            &format!("Edge shear: V_Ed={:.1} kN ≤ V_Rd,c={:.1} kN ({})", v_ed / 1e3, v_rd / 1e3, push.combination_id),
            &format!("Randausbruch Querkraft: V_Ed={} kN ≤ V_Rd,c={} kN ({})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_rd / 1e3)), push.combination_id),
        )));
    let e = open_edges(e, v_ed / v_rd.max(1.0));
    out.push(ndps(e.ndps(&push.reads).ndp(gamma_c_row(push)), &["ndp.en1992.fa-03.1"]).build());

    let v_ed = v_ed_steel;
    let v_rd_s = part_4::steel_shear_resistance_n(anchor.a_s, anchor.f_uk, anchor.f_yk);
    let vs = CheckResult::assess(format!("en1992-4.steel-shear.{}", anchor.id), part_4(), ClauseId::new("EN 1992-4", "§7.2.2.3", "7.2.2.3"), SubjectRef::new(&anchor.id, format!("anchors[id={}].aS", anchor.id), label.clone()), l("Anchor steel shear", "Dübel Stahlversagen Querkraft")).remedies_attached_by("attach_minimal_remedies")
        .utilization(force_n(v_ed), force_n(v_rd_s.max(1.0)))
        .annex(annex)
        .explanation(noted(&no_push, l(
            &format!("Steel shear: V_Ed={:.1} kN ≤ V_Rd,s={:.1} kN (0.5 A_s f_uk/γ_Ms,V; {})", v_ed / 1e3, v_rd_s / 1e3, shear.combination_id),
            &format!("Stahlquerkraft: V_Ed={} kN ≤ V_Rd,s={} kN (0,5 A_s f_uk/γ_Ms,V; {})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_rd_s / 1e3)), shear.combination_id),
        )));
    out.push(ndps(vs.ndps(&shear.reads), &[]).build());

    let interaction = |e: &DesignEffects| {
        let (n, v, accidental) = (e.n_ed.max(0.0), e.v_ed.abs(), e.is_accidental());
        let n_rd = part_4::cone_resistance_n(annex, anchor.f_ck, anchor.h_ef, anchor.cracked, anchor.c1, accidental).min(part_4::pullout_resistance_n(annex, anchor.d, anchor.head_diameter, anchor.f_ck, anchor.cracked, accidental)).min(part_4::splitting_resistance_n(annex, anchor.f_ck, anchor.h_ef, anchor.c1, anchor.d, anchor.head_diameter, anchor.cracked, accidental)).min(part_4::blowout_resistance_n(annex, anchor.f_ck, anchor.h_ef, anchor.c1, anchor.d, anchor.head_diameter, accidental).unwrap_or(f64::INFINITY));
        let v_rd = part_4::edge_resistance_n(annex, anchor.d, anchor.h_ef, anchor.f_ck, anchor.c1, anchor.cracked, accidental).min(part_4::pryout_resistance_n(annex, anchor.f_ck, anchor.h_ef, anchor.cracked, anchor.c1, accidental));
        part_4::interaction_utilization(annex, n, n_rd, v, v_rd).max(part_4::steel_interaction_utilization(annex, n, n_rd_s, v, v_rd_s))
    };
    let both = record_ndp_reads(|| governing_design(&effects, interaction)).0.unwrap_or(tension);
    let (inter, n_both, v_both) = (interaction(both), both.n_ed.max(0.0), both.v_ed.abs());
    let (concrete, steel) = (ndp(annex, "ndp.en1992.anchor-interaction-concrete"), ndp(annex, "ndp.en1992.anchor-interaction-steel"));
    let (concrete_de, steel_de) = (concrete.to_string().replace('.', ","), steel.to_string().replace('.', ","));
    let ix = CheckResult::assess(format!("en1992-4.interaction.{}", anchor.id), part_4(), ClauseId::new("EN 1992-4", "§7.2.3", "7.2.3"), SubjectRef::new(&anchor.id, format!("anchors[id={}]", anchor.id), label.clone()), l("Tension–shear interaction", "Zug–Querkraft-Interaktion")).remedies_attached_by("attach_minimal_remedies")
        .utilization(Quantity::new(QuantityKind::Dimensionless, inter), Quantity::new(QuantityKind::Dimensionless, 1.0))
        .annex(annex)
        .explanation(noted(&far, l(
            &format!("Interaction: (N/N_Rd)^{concrete}+(V/V_Rd)^{concrete} and steel (N/N_Rd,s)^{steel}+(V/V_Rd,s)^{steel}: {:.3} ≤ 1 (N_Ed={:.1} kN, V_Ed={:.1} kN, {})", inter, n_both / 1e3, v_both / 1e3, both.combination_id),
            &format!("Interaktion: (N/N_Rd)^{concrete_de}+(V/V_Rd)^{concrete_de} und Stahl (N/N_Rd,s)^{steel_de}+(V/V_Rd,s)^{steel_de}: {} ≤ 1 (N_Ed={} kN, V_Ed={} kN, {})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", inter)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_both / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_both / 1e3)), both.combination_id),
        )));
    let ix = open_edges(ix, inter);
    out.push(ndps(ix.ndps(&both.reads), &["ndp.en1992.fa-03.1"]).build());
    if anchor.c1 <= 0.0 {
        let of = |row: &CheckResult, ids: &[&str]| ids.iter().any(|id| row.id.starts_with(id));
        out.retain(|row| !of(row, &EDGE_NEEDED) && (row.status == CheckStatus::Fail || !of(row, &EDGE_BOUND)));
        let check = CheckResult::assess(format!("en1992-4.edge-distance.{}", anchor.id), part_4(), ClauseId::new("EN 1992-4", "§7.2", "7.2"), subject("c1"), l("Edge distance of the anchor", "Randabstand des Dübels")).annex(annex);
        out.push(missing_input(check, CheckStatus::UnverifiedBasis, subject("c1"), l("The edge distance is not entered (c_1 = 0); the concrete failures that depend on it are not verified, only those that fail even without a near edge are shown.", "Der Randabstand ist nicht angegeben (c_1 = 0); die davon abhängigen Betonversagensarten sind nicht nachgewiesen, gezeigt werden nur die, die auch ohne nahen Rand nicht erfüllt sind."), l("Enter the edge distance.", "Randabstand angeben.")));
    }
    out
}
