//! 🕸️ Frame model check of EN 1993-1-1 5.2.1: the elastic critical load factor α_cr of a general planar frame from the mechanics-kernel eigenvalue problem and the analysis mode it requires. See [EN 1993-1-1](https://eurocodes.jrc.ec.europa.eu/).

use super::*;
use crate::clauses::global;
use semio_s_artifact_norm_en1993_frame_eigen as frame_eigen;
use semio_s_artifact_norm_en1993_model::{FrameBar, FrameNodeSupport};

fn subject(bar: &FrameBar, field: &str, en: &str, de: &str) -> SubjectRef {
    SubjectRef::new(&bar.id, format!("frameBars[id={}].{field}", bar.id), loc(en, de))
}

/// 🔗️ The registry rows behind the rotational springs of the semi-rigid bar ends of the frame; empty for a frame without them.
pub(super) fn spring_reads(document: &En1993Snapshot) -> Vec<&'static str> {
    let semi_rigid = |bar: &FrameBar| [bar.release_start, bar.release_end].contains(&semio_s_artifact_norm_en1993_model::FrameBarRelease::SemiRigid);
    let spring = |bar: &FrameBar| document.joints.iter().filter(|joint| joint.member_id == bar.member_id).find_map(|joint| joint_row_model::joint_secant(document, joint));
    record_ndp_reads(|| document.frame_bars.iter().filter(|bar| semi_rigid(bar)).filter_map(spring).count()).1
}

fn finish(report: &mut CheckReport, annex: AnnexChoice, id: String, subject: SubjectRef, title: LocalizedCopy, explanation: LocalizedCopy, build: impl FnOnce(semio_s_plugin_norm_compliance::CheckBuilder) -> semio_s_plugin_norm_compliance::CheckBuilder) {
    let base = CheckResult::assess(id, "DIN EN 1993-1-1", ClauseId::new("EN 1993-1-1", "5", "5.2.1"), subject, title).annex(annex).explanation(explanation);
    report.push(build(base).build());
}

fn upsize(b: semio_s_plugin_norm_compliance::CheckBuilder, member: &semio_s_artifact_norm_en1993_model::SteelMember, section: &semio_s_artifact_norm_en1993_model::SteelSection, eta: f64) -> semio_s_plugin_norm_compliance::CheckBuilder {
    if eta <= 1.0 {
        return b;
    }
    let k = if eta.is_finite() { eta } else { 2.0 };
    let options = next_section_options(section, section.area * k, section.w_pl_y * k);
    if options.is_empty() {
        return b.remedy(Remedy::at_least(
            SubjectRef::new(&member.id, format!("sections[id={}].area", section.id), loc("Section area", "Querschnittsfläche")),
            area_m2(section.area),
            area_m2(section.area * k),
            loc(&format!("Increase the section area to at least {:.1} cm² or reduce the frame loads.", section.area * k * 1e4), &format!("Querschnittsfläche auf mindestens {} cm² erhöhen oder die Rahmenlasten verringern.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", section.area * k * 1e4)))),
        ));
    }
    b.remedy(Remedy::one_of(
        SubjectRef::new(&member.id, format!("members[id={}].sectionId", member.id), loc("Section", "Querschnitt")),
        options.clone(),
        loc(&format!("Upsize the section: {}.", options.join(", ")), &format!("Querschnitt vergrößern: {}.", options.join(", "))),
    ))
}

fn titles() -> (LocalizedCopy, LocalizedCopy) {
    (loc("Elastic critical load factor α_cr of the frame", "Elastischer Verzweigungslastfaktor α_cr des Rahmens"), loc("Frame model", "Rahmenmodell"))
}

fn plastic_analysis(document: &En1993Snapshot) -> bool {
    document.members.iter().any(|m| m.analysis == semio_s_artifact_norm_en1993_model::AnalysisKind::Plastic && document.frame_bars.iter().any(|b| b.member_id == m.id))
}

fn solved(annex: AnnexChoice, bar: &FrameBar, eigen: &frame_eigen::FrameEigen, document: &En1993Snapshot, second_order_checked: bool, report: &mut CheckReport) {
    let (title, _) = titles();
    let sway = eigen.sway();
    let alpha = eigen.governing();
    let plastic = plastic_analysis(document);
    let limit = global::alpha_cr_limit(plastic);
    let mode = global::analysis_mode(alpha, plastic);
    let amplification = amplification_text(alpha);
    let (mode_en, mode_de) = match mode {
        global::AnalysisMode::FirstOrder => ("first-order analysis", "Berechnung nach Theorie I. Ordnung"),
        global::AnalysisMode::AmplifiedFirstOrder => ("first-order analysis with amplified sway moments", "Theorie I. Ordnung mit vergrößerten Horizontalmomenten"),
        global::AnalysisMode::SecondOrder => ("second-order analysis", "Berechnung nach Theorie II. Ordnung"),
    };
    let (kind_en, kind_de) = if sway.is_some() { ("sway mode", "Verschiebungsform") } else { ("lowest mode (no sway mode among the first eight)", "niedrigste Form (keine Verschiebungsform unter den ersten acht)") };
    let (kind_limit, kind_limit_de) = if plastic { ("plastic", "plastische") } else { ("elastic", "elastische") };
    let required = global::alpha_cr_required(alpha, plastic, second_order_checked);
    let (verdict, verdict_de) = match (required, mode) {
        (None, _) => (" The second-order checks of the bars decide.", " Maßgebend sind die Nachweise der Stäbe nach Theorie II. Ordnung."),
        (_, global::AnalysisMode::FirstOrder) => ("", ""),
        _ => (" First-order analysis alone is not sufficient (5.2.1(3)).", " Theorie I. Ordnung allein genügt nicht (5.2.1(3))."),
    };
    let explanation = loc(
        &format!("Kernel eigenvalue of {} nodes and {} bars: α_cr={alpha:.2} ({kind_en}), lowest of all modes {:.2}; {kind_limit} limit {limit:.0}; amplification 1/(1-1/α_cr)={amplification}; required: {mode_en}. Out-of-plane degrees of freedom are restrained. The self-weight of the bars is not generated: enter it as a permanent load.{verdict}", document.frame_nodes.len(), document.frame_bars.len(), eigen.lowest()),
        &format!("Kern-Eigenwert mit {} Knoten und {} Stäben: α_cr={} ({kind_de}), niedrigster Wert aller Formen {}; {kind_limit_de} Grenze {limit:.0}; Vergrößerung 1/(1-1/α_cr)={}; erforderlich: {mode_de}. Die Freiheitsgrade aus der Ebene sind gehalten. Das Eigengewicht der Stäbe wird nicht erzeugt: als ständige Last eingeben.{verdict_de}", document.frame_nodes.len(), document.frame_bars.len(), semio_s_plugin_norm_compliance::german_number(format_args!("{alpha:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", eigen.lowest())), semio_s_plugin_norm_compliance::german_number(&amplification)),
    );
    let action_ndps = frame_envelope::governing_loads(document).map_or_else(|_| Vec::new(), |set| set.ndps);
    let heaviest = document.frame_nodes.iter().filter(|n| n.load_z != 0.0).min_by(|a, b| a.load_z.total_cmp(&b.load_z));
    finish(report, annex, format!("en1993.1-1.5.2.frame.{}", bar.id), subject(bar, "memberId", "Steel member", "Stahlbauteil"), title, explanation, |b| {
        let b = b.ndps(global::alpha_cr_ids(alpha, plastic)).ndps(&action_ndps).ndps(&spring_reads(document));
        let Some(required) = required else { return b.informative(dimensionless(alpha)) };
        let b = b.minimum(dimensionless(alpha), dimensionless(required));
        if alpha >= required {
            return b;
        }
        let Some(node) = heaviest else { return b };
        let allowed = node.load_z * alpha / required;
        b.remedy(Remedy::at_least(
            SubjectRef::new(&node.id, format!("frameNodes[id={}].loadZ", node.id), loc("Design load in z", "Bemessungslast in z")),
            force_n(node.load_z),
            force_n(allowed),
            loc(&format!("Reduce the vertical design load of node '{}' to {:.0} kN (all loads scale with α_cr/{required:.0}) or stiffen the frame.", node.id, allowed / 1e3), &format!("Vertikale Bemessungslast des Knotens '{}' auf {:.0} kN verringern (alle Lasten skalieren mit α_cr/{required:.0}) oder den Rahmen aussteifen.", node.id, allowed / 1e3)),
        ))
    });
}

/// 🚫️ The verdict of a frame without a solution: no equilibrium fails, no compression leaves nothing to check, everything else stays unverified.
fn without_solution(b: semio_s_plugin_norm_compliance::CheckBuilder, bar: &FrameBar, fault: &frame_eigen::FrameFault) -> semio_s_plugin_norm_compliance::CheckBuilder {
    use semio_s_plugin_norm_compliance::CheckStatus;
    match fault.kind {
        frame_eigen::FaultKind::NoCompression => b.not_applicable(loc(&fault.en, &fault.de)),
        frame_eigen::FaultKind::Unsolved => b.status(CheckStatus::UnverifiedBasis),
        frame_eigen::FaultKind::NoEquilibrium => b.status(CheckStatus::Fail).remedy(Remedy::advisory(subject(bar, "memberId", "Steel member", "Stahlbauteil"), loc("Reduce the frame loads or choose stiffer sections.", "Rahmenlasten verringern oder steifere Querschnitte wählen."))),
    }
}

fn failed(annex: AnnexChoice, bar: &FrameBar, fault: frame_eigen::FrameFault, report: &mut CheckReport) {
    let (title, _) = titles();
    finish(report, annex, format!("en1993.1-1.5.2.frame.{}", bar.id), subject(bar, "memberId", "Steel member", "Stahlbauteil"), title, loc(&fault.en, &fault.de), |b| without_solution(b, bar, &fault));
}

fn fixity_remedy(fixity: frame_eigen::Fixity) -> Remedy {
    match fixity {
        frame_eigen::Fixity::Support { node, current, options } => {
            let names = |name: fn(FrameNodeSupport) -> String, or: &str| options.iter().map(|o| name(*o)).collect::<Vec<_>>().join(or);
            let (en, de) = (
                format!("Change the support of joint '{node}' from “{}” to {}.", choice_en(current), names(|o| format!("“{}”", choice_en(o)), " or ")),
                format!("Lagerung des Knotens '{node}' von „{}“ ändern in {}.", choice_de(current), names(|o| format!("„{}“", choice_de(o)), " oder ")),
            );
            let options: Vec<String> = options.iter().map(|o| format!("{o:?}")).collect();
            Remedy::one_of(SubjectRef::new(&node, format!("frameNodes[id={node}].support"), loc("Support", "Lagerung")), options, loc(&en, &de))
        }
        frame_eigen::Fixity::RigidEnd { bar, at_start } => {
            let (leaf, end, end_de) = if at_start { ("releaseStart", "start", "Anfang") } else { ("releaseEnd", "end", "Ende") };
            Remedy::one_of(
                SubjectRef::new(&bar, format!("frameBars[id={bar}].{leaf}"), loc("Bar end connection", "Anschluss des Stabendes")),
                vec!["Rigid".into()],
                loc(&format!("Or connect the {end} of bar '{bar}' rigidly instead of with a hinge."), &format!("Oder das {end_de} von Stab '{bar}' biegesteif statt gelenkig anschließen.")),
            )
        }
    }
}

/// ⛓️ A mechanism fails outright because no equilibrium exists; the row names the joint that moves, its direction and the changes that hold it.
fn mechanism_row(document: &En1993Snapshot, annex: AnnexChoice, bar: &FrameBar, mechanism: &frame_eigen::Mechanism, report: &mut CheckReport) {
    let (title, _) = titles();
    let node = &mechanism.node;
    let (direction, direction_de) = match mechanism.direction {
        frame_eigen::Direction::Horizontal => ("horizontally", "horizontal"),
        frame_eigen::Direction::Vertical => ("vertically", "vertikal"),
    };
    let subject = SubjectRef::new(node, format!("frameNodes[id={node}].support"), loc("Support", "Lagerung"));
    let explanation = loc(
        &format!("The frame is a mechanism: joint '{node}' moves {direction} without any bar being strained, so no equilibrium exists. A support or a rigid connection is missing."),
        &format!("Der Rahmen ist kinematisch: Knoten '{node}' verschiebt sich {direction_de}, ohne dass ein Stab verformt wird, daher gibt es kein Gleichgewicht. Es fehlt ein Lager oder ein biegesteifer Anschluss."),
    );
    let mut remedies: Vec<Remedy> = frame_eigen::fixities(document, mechanism).into_iter().map(fixity_remedy).collect();
    if remedies.is_empty() {
        remedies.push(Remedy::advisory(subject.clone(), loc(&format!("No single change holds the frame: hold joint '{node}' {direction} and check again for further motions."), &format!("Keine einzelne Änderung hält den Rahmen: Knoten '{node}' {direction_de} halten und danach weitere Verschiebungen prüfen."))));
    }
    finish(report, annex, format!("en1993.1-1.5.2.frame.{}", bar.id), subject, title, explanation, |b| remedies.into_iter().fold(b.status(semio_s_plugin_norm_compliance::CheckStatus::Fail), |b, r| b.remedy(r)));
}

fn interaction(section: &semio_s_artifact_norm_en1993_model::SteelSection, fy: f64, params: AnnexParams, effects: frame_eigen::BarEffects) -> (f64, u8) {
    let class = part_1_1::section_class_rolled_i(section, fy);
    let area = if class == 4 { part_1_1::effective_area_class4(section, fy) } else { section.area };
    let n_pl = part_1_1::axial_resistance_n(area, fy, params);
    let v_rd = part_1_1::shear_resistance_n(section.shear_area_z, fy, params);
    let m_y = part_1_1::shear_reduced_m_y_rd(section, part_1_1::bending_modulus_y(section, class, fy), fy, effects.v, v_rd, params);
    let n_pl = n_pl * (1.0 - (1.0 - crate::clauses::resistance::beside_shear(effects.v, v_rd)) * section.shear_area_z / section.area).max(0.01);
    let m_z = part_1_1::bending_resistance_nm(part_1_1::bending_modulus_z(section, class, fy), fy, class, params);
    (part_1_1::section_mn_eta(section, effects.n, effects.m, 0.0, n_pl, m_y, m_z, class), class)
}

struct Bow {
    bar: String,
    length: f64,
    curve: &'static str,
    ratio: f64,
    n_ed: f64,
}

impl Bow {
    fn e0(&self) -> f64 {
        self.ratio * self.length
    }

    fn q(&self) -> f64 {
        global::bow_equivalent_load(self.n_ed, self.e0(), self.length)
    }
}

struct Derivation {
    height: f64,
    columns: usize,
    phi: f64,
    sway: Vec<(String, f64)>,
    exempt: usize,
    bows: Vec<Bow>,
}

fn bar_length(document: &En1993Snapshot, bar: &FrameBar) -> f64 {
    let at = |id: &str| document.frame_nodes.iter().find(|n| n.id == id).map_or((0.0, 0.0), |n| (n.x, n.z));
    let (a, b) = (at(&bar.start_node_id), at(&bar.end_node_id));
    (b.0 - a.0).hypot(b.1 - a.1)
}

fn curve_of(curve: part_1_1::BucklingCurve) -> (usize, &'static str) {
    match curve {
        part_1_1::BucklingCurve::A0 => (0, "a0"),
        part_1_1::BucklingCurve::A => (1, "a"),
        part_1_1::BucklingCurve::B => (2, "b"),
        part_1_1::BucklingCurve::C => (3, "c"),
        part_1_1::BucklingCurve::D => (4, "d"),
    }
}

fn derive(document: &En1993Snapshot, node_loads: &frame_eigen::FrameLoads, base: &frame_eigen::SecondOrder) -> Derivation {
    let frame_envelope::Sway { height, columns, phi, forces: sway, storeys } = frame_envelope::sway_imperfection(document, node_loads, base);
    let exempt = storeys.iter().filter(|s| s.exempt).count();
    let bows = document
        .frame_bars
        .iter()
        .filter(|b| !(b.release_start == semio_s_artifact_norm_en1993_model::FrameBarRelease::Pinned && b.release_end == semio_s_artifact_norm_en1993_model::FrameBarRelease::Pinned))
        .filter_map(|bar| {
            let member = document.members.iter().find(|m| m.id == bar.member_id)?;
            let (section, material) = (find_section(document, &member.section_id)?, find_material(document, &member.material_id)?);
            let forces = base.bar(&bar.id)?;
            let n_ed = -frame_eigen::BarForces::compressed(forces.first, &forces.first_profile).n;
            let length = bar_length(document, bar);
            let l_cr = if member.buckling_length_y > 0.0 { member.buckling_length_y } else { length };
            let lambda = part_1_1::lambda_bar(l_cr, part_1_1::radius_of_gyration(section.iy, section.area), material.e_modulus, material.fy);
            let (index, curve) = curve_of(part_1_1::buckling_curve_rolled_i(section, 'y', material.fy));
            (n_ed > 0.0 && length > 0.0 && global::bow_must_be_included(lambda, section.area, material.fy, n_ed)).then(|| Bow { bar: bar.id.clone(), length, curve, ratio: global::bow_ratio(index, false), n_ed })
        })
        .collect();
    Derivation { height, columns, phi, sway, exempt, bows }
}

fn imperfections(d: &Derivation, sway_sign: f64, bow_sign: f64, with_bow: bool) -> frame_eigen::Imperfections {
    frame_eigen::Imperfections {
        sway: d.sway.iter().map(|(n, f)| (n.clone(), sway_sign * f)).collect(),
        bow: if with_bow { d.bows.iter().map(|b| (b.bar.clone(), bow_sign * b.q())).collect() } else { Vec::new() },
    }
}

/// 🔁️ The second-order results of all sign variants of the sway and, with `with_bow`, the bow imperfection (5.3.2(10)).
fn variants(document: &En1993Snapshot, loads: &frame_eigen::FrameLoads, d: &Derivation, with_bow: bool) -> Result<Vec<frame_eigen::SecondOrder>, frame_eigen::FrameFault> {
    let sways: &[f64] = if d.sway.is_empty() { &[1.0] } else { &[1.0, -1.0] };
    let bows: &[f64] = if with_bow && !d.bows.is_empty() { &[1.0, -1.0] } else { &[1.0] };
    sways.iter().flat_map(|sway| bows.iter().map(move |bow| (*sway, *bow))).map(|(sway, bow)| joint_frame::solve_with_imperfections(document, loads, &imperfections(d, sway, bow, with_bow))).collect()
}

/// 🧮️ The second-order results of one ultimate combination with its imperfections: `full` with sway and bow for the sections, `sway` with the sway alone for the member checks of 6.3.
struct SecondOrderSet {
    set: frame_envelope::LoadSet,
    derived: Derivation,
    full: Vec<frame_eigen::SecondOrder>,
    sway: Vec<frame_eigen::SecondOrder>,
}

fn second_order_sets(document: &En1993Snapshot) -> Result<Vec<SecondOrderSet>, frame_eigen::FrameFault> {
    frame_envelope::load_sets(document)?
        .into_iter()
        .map(|set| {
            let base = joint_frame::solve_with_imperfections(document, &set.loads, &frame_eigen::Imperfections::default())?;
            let derived = derive(document, &set.loads, &base);
            let full = variants(document, &set.loads, &derived, true)?;
            let sway = if derived.bows.is_empty() { full.clone() } else { variants(document, &set.loads, &derived, false)? };
            Ok(SecondOrderSet { set, derived, full, sway })
        })
        .collect()
}

fn worst<'a, T>(sets: &'a [SecondOrderSet], results: impl Fn(&'a SecondOrderSet) -> &'a [frame_eigen::SecondOrder], rate: impl Fn(&'a frame_eigen::SecondOrder) -> Option<(f64, T)>) -> Option<(&'a SecondOrderSet, &'a frame_eigen::SecondOrder, f64, T)> {
    let rated = sets.iter().flat_map(|s| results(s).iter().map(move |r| (s, r))).filter_map(|(s, r)| rate(r).map(|(eta, detail)| (s, r, eta, detail)));
    rated.fold(None, |best: Option<(&SecondOrderSet, &frame_eigen::SecondOrder, f64, T)>, own| if best.as_ref().is_none_or(|b| own.2 > b.2) { Some(own) } else { best })
}

/// 🔍️ The factor 1/(1-1/α_cr) with the decimal point, a dash when first-order analysis has none.
fn amplification_text(alpha: f64) -> String {
    global::amplification(alpha).map_or("-".to_string(), |k| format!("{k:.3}"))
}

fn imperfection_text(d: &Derivation) -> (String, String) {
    let bows = |curve: &str, number: fn(String) -> String| d.bows.iter().map(|b| format!("{}: e0=L/{:.0}={} mm ({curve} {})", b.bar, 1.0 / b.ratio, number(format!("{:.1}", b.e0() * 1e3)), b.curve)).collect::<Vec<_>>().join("; ");
    let (en_bows, de_bows) = if d.bows.is_empty() { ("no bow imperfection required (5.3.2(6))".to_string(), "keine Vorkrümmung erforderlich (5.3.2(6))".to_string()) } else { (format!("bow imperfections {}, equivalent load 8·N·e0/L² (formula unverified)", bows("curve", |number| number)), format!("Vorkrümmungen {}, Ersatzlast 8·N·e0/L² (Formel ungeprüft)", bows("Knicklinie", |number| semio_s_plugin_norm_compliance::german_number(number)))) };
    if d.phi > 0.0 {
        (
            format!("sway imperfection φ={:.3e}=1/{:.0} (h={:.2} m, m={}, α_h and α_m of 5.3.2(3)) as horizontal forces φ·V at {} nodes in the unfavourable direction (ndp.en1993.1-1.phi0; {} storeys exempt by H_Ed ≥ 0.15 V_Ed, 5.3.2(4)), {en_bows}", d.phi, 1.0 / d.phi, d.height, d.columns, d.sway.len(), d.exempt),
            format!("Schiefstellung φ={}=1/{:.0} (h={} m, m={}, α_h und α_m nach 5.3.2(3)) als Horizontalkräfte φ·V an {} Knoten in ungünstiger Richtung (ndp.en1993.1-1.phi0; {} Geschosse durch H_Ed ≥ 0,15 V_Ed ausgenommen, 5.3.2(4)), {de_bows}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3e}", d.phi)), 1.0 / d.phi, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", d.height)), d.columns, d.sway.len(), d.exempt),
        )
    } else {
        (format!("no compressed column: no sway imperfection, {en_bows}"), format!("keine gedrückte Stütze: keine Schiefstellung, {de_bows}"))
    }
}

fn member_buckling(document: &En1993Snapshot, bar: &FrameBar, params: AnnexParams, effects: frame_eigen::BarEffects) -> Option<(f64, String, String)> {
    use crate::clauses::stability as st;
    let member = document.members.iter().find(|m| m.id == bar.member_id)?;
    let kind = member_kind(member.member_type.as_str());
    let n_ed = -effects.n;
    if n_ed <= 0.0 || !(kind_allows_member_interaction(&kind) || effects.m != 0.0) {
        return None;
    }
    let (section, material) = (find_section(document, &member.section_id)?, find_material(document, &member.material_id)?);
    if part_1_1::hollow_route_open(section) {
        return None;
    }
    let class = part_1_1::section_class_rolled_i(section, material.fy);
    let a_res = if class == 4 { part_1_1::effective_area_class4(section, material.fy) } else { section.area };
    let w_y = part_1_1::bending_modulus_y(section, class, material.fy);
    let w_z = if class == 4 { section.w_el_z * (a_res / section.area.max(1e-12)).min(1.0) } else if class <= 2 { section.w_pl_z } else { section.w_el_z };
    let length = bar_length(document, bar);
    let (l_y, l_z) = (if member.buckling_length_y > 0.0 { member.buckling_length_y } else { length }, if member.buckling_length_z > 0.0 { member.buckling_length_z } else { length });
    let reduction = (a_res / section.area.max(1e-12)).min(1.0).sqrt();
    let lambda_y = part_1_1::lambda_bar(l_y, part_1_1::radius_of_gyration(section.iy, section.area), material.e_modulus, material.fy) * reduction;
    let lambda_z = part_1_1::lambda_bar(l_z, part_1_1::radius_of_gyration(section.iz, section.area), material.e_modulus, material.fy) * reduction;
    let chi_y = part_1_1::chi(lambda_y, part_1_1::buckling_curve_rolled_i(section, 'y', material.fy));
    let chi_z = part_1_1::chi(lambda_z, part_1_1::buckling_curve_rolled_i(section, 'z', material.fy));
    let m_cr = member_m_cr(member, section, material, member.ltb_length.max(member.ltb_restraint_spacing));
    let chi_lt = part_1_1::chi_lt(part_1_1::lambda_lt(w_y, material.fy, m_cr), part_1_1::ltb_curve_table_6_4(section));
    let cm = match member.moment_diagram {
        semio_s_artifact_norm_en1993_model::MomentDiagram::Uniform => 1.0,
        semio_s_artifact_norm_en1993_model::MomentDiagram::Parabolic => st::cm_distributed(0.0, member.end_moment_ratio_psi),
        _ => st::cm_linear(member.end_moment_ratio_psi),
    };
    let (cm_y, cm_z) = sway_moment_factors(member, length, cm);
    let r = st::interaction_annex_b(&st::InteractionInput {
        n_ed,
        my_ed: effects.m,
        mz_ed: 0.0,
        n_rk: a_res * material.fy,
        my_rk: w_y * material.fy,
        mz_rk: w_z * material.fy,
        chi_y,
        chi_z,
        chi_lt,
        lambda_y,
        lambda_z,
        cmy: cm_y,
        cmz: cm_z,
        cm_lt: cm,
        class,
        susceptible_torsion: true,
        rhs: false,
        gm1: params.gamma_m1,
        delta_my: if class == 4 { n_ed * part_1_1::e_n_y_class4(section, material.fy).abs() } else { 0.0 },
        delta_mz: 0.0,
    });
    let text = format!("N_Ed={:.1} kN, M_y,Ed={:.2} kNm, χ_y={chi_y:.3}, χ_z={chi_z:.3}, χ_LT={chi_lt:.3}, k_yy={:.3}, k_zy={:.3}, η(6.61)={:.3}, η(6.62)={:.3}, L_cr,y={l_y:.2} m, L_cr,z={l_z:.2} m", n_ed / 1e3, effects.m / 1e3, r.kyy, r.kzy, r.eta_61, r.eta_62);
    let text_de = format!("N_Ed={} kN, M_y,Ed={} kNm, χ_y={}, χ_z={}, χ_LT={}, k_yy={}, k_zy={}, η(6.61)={}, η(6.62)={}, L_cr,y={} m, L_cr,z={} m", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_ed / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", effects.m / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{chi_y:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{chi_z:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{chi_lt:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", r.kyy)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", r.kzy)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", r.eta_61)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", r.eta_62)), semio_s_plugin_norm_compliance::german_number(format_args!("{l_y:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{l_z:.2}")));
    Some((r.eta_61.max(r.eta_62), text, text_de))
}

fn second_order_rows(document: &En1993Snapshot, annex: AnnexChoice, alpha: f64, report: &mut CheckReport) -> bool {
    let params = AnnexParams::for_choice(annex);
    let fault_row = |fault: frame_eigen::FrameFault, report: &mut CheckReport| {
        let Some(bar) = document.frame_bars.first() else { return };
        finish(report, annex, format!("en1993.1-1.5.2.second-order.{}", bar.id), subject(bar, "memberId", "Steel member", "Stahlbauteil"), loc("Second-order internal forces of the frame", "Schnittgrößen des Rahmens nach Theorie II. Ordnung"), loc(&fault.en, &fault.de), |b| without_solution(b, bar, &fault));
    };
    let sets = match second_order_sets(document) {
        Ok(sets) => sets,
        Err(fault) => {
            fault_row(fault, report);
            return false;
        }
    };
    let converged = sets.iter().all(|s| s.full.iter().all(|r| r.converged));
    let mut checked_bars = 0;
    let springs = spring_reads(document);
    let combination_text = |id: &str| if document.frame_actions.is_empty() { (String::new(), String::new()) } else { (format!(" under the EN 1990 combination '{id}' that governs this bar (Eq. 6.10 under every annex; where the annex also offers 6.10a/b, Eq. 6.10 is the safe side)"), format!(" unter der für diesen Stab maßgebenden Kombination '{id}' nach EN 1990 (Gl. 6.10 bei jedem Anhang; wo der Anhang auch 6.10a/b anbietet, liegt Gl. 6.10 auf der sicheren Seite)")) };
    for bar in &document.frame_bars {
        let Some(member) = document.members.iter().find(|m| m.id == bar.member_id) else { continue };
        let (Some(section), Some(material)) = (find_section(document, &member.section_id), find_material(document, &member.material_id)) else { continue };
        let Some((SecondOrderSet { set, derived, .. }, full, eta, (forces, class, section_reads))) = worst(&sets, |s| &s.full, |r| {
            let forces = r.bar(&bar.id)?;
            let ((eta, class), reads) = record_ndp_reads(|| interaction(section, material.fy, params, forces.second));
            Some((eta, (forces, class, reads)))
        }) else {
            continue;
        };
        let (combination_en, combination_de) = combination_text(&set.id);
        let (imperfection_en, imperfection_de) = imperfection_text(derived);
        let (eta_first, _) = interaction(section, material.fy, params, forces.first);
        let amplification = forces.moment_amplification();
        let estimate = amplification_text(alpha);
        let state = if full.converged { format!("{} iterations", full.iterations) } else { format!("not converged after {} iterations", full.iterations) };
        let state_de = if full.converged { format!("{} Iterationen", full.iterations) } else { format!("nach {} Iterationen nicht konvergiert", full.iterations) };
        let explanation = loc(
            &format!("Method 5.2.2(3)c: second-order frame analysis{combination_en} of the kernel (P-Δ and P-δ, eight elements per bar, {state}) with global and local imperfections ({imperfection_en}; the direction with the largest utilisation of this bar): N_Ed={:.1} kN, M_y,Ed={:.2} kNm (first order {:.2} kNm, amplification {amplification:.3}; 1/(1-1/α_cr)={estimate}), class {class}; section interaction η={eta:.3} (first order without imperfections {eta_first:.3}). Applies because α_cr={alpha:.2} is below the elastic limit {:.0}; the member buckling check of 6.3 on the same forces is the row 'member' of this bar.", forces.second.n / 1e3, forces.second.m / 1e3, forces.first.m / 1e3, global::alpha_cr_limit(false)),
            &format!("Verfahren 5.2.2(3)c: Rahmenberechnung nach Theorie II. Ordnung{combination_de} mit dem Kern (P-Δ und P-δ, acht Elemente je Stab, {state_de}) mit globalen und lokalen Imperfektionen ({imperfection_de}; Richtung mit der größten Ausnutzung dieses Stabs): N_Ed={} kN, M_y,Ed={} kNm (Theorie I. Ordnung {} kNm, Vergrößerung {}; 1/(1-1/α_cr)={}), Klasse {class}; Querschnittsinteraktion η={} (Theorie I. Ordnung ohne Imperfektionen {}). Gilt, weil α_cr={} unter der elastischen Grenze {:.0} liegt; der Stabilitätsnachweis nach 6.3 mit denselben Schnittgrößen ist die Zeile 'member' dieses Stabs.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", forces.second.n / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", forces.second.m / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", forces.first.m / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{amplification:.3}")), semio_s_plugin_norm_compliance::german_number(&estimate), semio_s_plugin_norm_compliance::german_number(format_args!("{eta:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{eta_first:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{alpha:.2}")), global::alpha_cr_limit(false)),
        );
        finish(report, annex, format!("en1993.1-1.5.2.second-order.{}", bar.id), subject(bar, "memberId", "Steel member", "Stahlbauteil"), loc("Cross-section resistance under the second-order internal forces of the frame with imperfections", "Querschnittstragfähigkeit unter den Schnittgrößen des Rahmens nach Theorie II. Ordnung mit Imperfektionen"), explanation, |b| upsize(b.ndp(AnnexParams::GAMMA_M0).ndps(&section_reads).ndps(&springs).ndp("ndp.en1993.1-1.phi0").ndps(&set.ndps).utilization(dimensionless(eta), dimensionless(1.0)), member, section, eta));
        checked_bars += 1;
        let Some((SecondOrderSet { set, derived, .. }, _, eta_63, (text, text_de, member_reads))) = worst(&sets, |s| &s.sway, |r| {
            let forces = r.bar(&bar.id)?;
            let effects = frame_eigen::BarForces::compressed(forces.second, &forces.second_profile);
            let (rated, reads) = record_ndp_reads(|| member_buckling(document, bar, params, effects));
            rated.map(|(eta, en, de)| (eta, (en, de, reads)))
        }) else { continue };
        let (combination_en, combination_de) = combination_text(&set.id);
        let (imperfection_en, imperfection_de) = imperfection_text(derived);
        let explanation = loc(
            &format!("Method 5.2.2(3)b: second-order forces{combination_en} with the global imperfection only ({imperfection_en}); the member stability check 6.3.3 (Annex B interaction, equations 6.61 and 6.62) on the amplified forces with the member buckling lengths (non-sway): {text}."),
            &format!("Verfahren 5.2.2(3)b: Schnittgrößen nach Theorie II. Ordnung{combination_de} nur mit der globalen Imperfektion ({imperfection_de}); Stabilitätsnachweis 6.3.3 (Interaktion nach Anhang B, Gleichungen 6.61 und 6.62) mit den vergrößerten Schnittgrößen und den Knicklängen des Bauteils (unverschieblich): {text_de}."),
        );
        let subject = subject(bar, "memberId", "Steel member", "Stahlbauteil");
        let title = loc("Member buckling resistance under the second-order internal forces of the frame", "Bauteilstabilität unter den Schnittgrößen des Rahmens nach Theorie II. Ordnung");
        let base = CheckResult::assess(format!("en1993.1-1.5.2.member.{}", bar.id), "DIN EN 1993-1-1", ClauseId::new("EN 1993-1-1", "6", "6.3.3"), subject, title).annex(annex).explanation(explanation);
        let (member, section) = (document.members.iter().find(|m| m.id == bar.member_id), document.members.iter().find(|m| m.id == bar.member_id).and_then(|m| find_section(document, &m.section_id)));
        let checked = base.ndp(AnnexParams::GAMMA_M1).ndp("ndp.en1993.1-1.phi0").ndps(&member_reads).ndps(&springs).ndps(&set.ndps).utilization(dimensionless(eta_63), dimensionless(1.0));
        report.push(match (member, section) {
            (Some(member), Some(section)) => upsize(checked, member, section, eta_63),
            _ => checked,
        }.build());
    }
    converged && checked_bars == document.frame_bars.len()
}

/// 🕸️ Appends one α_cr check of the frame model, anchored on the first bar of the document, and, when α_cr is below the limit of Eq. 5.1 for the analysis type of its members, the second-order checks of every bar with the imperfections of EN 1993-1-1 5.3.2: the cross-section rows (5.2.2(3)c) and the member stability rows of 6.3.3 (5.2.2(3)b).
pub fn check_frames(document: &En1993Snapshot, annex: AnnexChoice, scope: Scope<'_>, report: &mut CheckReport) {
    let Some(bar) = document.frame_bars.first().filter(|b| scope.admits("frameBars", &b.id)) else { return };
    if let Some(mechanism) = frame_eigen::mechanism(document) {
        mechanism_row(document, annex, bar, &mechanism, report);
        return;
    }
    match joint_frame::solve(document) {
        Ok(eigen) => {
            let (alpha, plastic) = (eigen.governing(), plastic_analysis(document));
            let mut rows = CheckReport::default();
            let checked = alpha < global::alpha_cr_limit(plastic) && second_order_rows(document, annex, alpha, &mut rows);
            solved(annex, bar, &eigen, document, checked && !plastic, report);
            report.extend(rows.checks);
        }
        Err(fault) => failed(annex, bar, fault, report),
    }
}
