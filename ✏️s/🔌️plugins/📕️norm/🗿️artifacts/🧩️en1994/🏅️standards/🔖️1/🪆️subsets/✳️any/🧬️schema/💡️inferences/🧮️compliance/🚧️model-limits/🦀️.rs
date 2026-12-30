//! 🚧️ Limits of the calculation model: where a beam lies outside what a resistance or stiffness formula covers, the rows that rest on it stay open with the reason. A failure the numbers prove stays a failure.

use super::*;
use semio_s_artifact_norm_en1994_model::{ActionKind, SupportCondition};
use std::collections::BTreeMap;

/// 📏️ The cracked length at each internal support as a share of the span, for which EN 1994-1-1 5.4.2.3 gives a simplified rule.
const CRACKED_FRACTION: f64 = 0.15;
/// 📏️ The smallest ratio of neighbouring spans of that rule.
pub const CRACKED_SPAN_RATIO: f64 = 0.6;
/// 🔗️ The degree of shear connection below which the elastic section of the serviceability checks is not trusted without slip.
const SLIP_FREE_DEGREE: f64 = 0.5;

/// 💪️ Rows that rest on a plastic moment or on the concrete force of plastic theory.
const PLASTIC: &[&str] = &["5.4.2.3.cracked", "6.2.1.3.linear", "6.2.1.4.mkappa", "6.2.1.2.hogging", "6.2.1.construction", "6.2.2.4.vm-sagging", "6.2.2.4.vm", "6.6.3.1.prd", "6.6.2.perstud", "6.6.1.2.etamin", "6.6.6.vlrd", "2.lm1", "1-2.4.3.mfi"];
/// 📐️ Further rows that rest on the full steel section.
const GROSS: &[&str] = &["6.2.1.3.mrd", "6.2.1.reversal", "6.4.ltb", "7.2.2.stress", "7.3.1.deflection", "7.3.1.deflection-variable", "7.4.crack", "7.4.3.tension-stiffening", "2.5.4.1.shear-lag", "1-2.4.3.theta"];
/// ✂️ Rows that rest on the plastic shear resistance of the web.
const SHEAR: &[&str] = &["6.2.2.vpl", "6.2.2.4.vm-sagging", "6.2.2.4.vm", "2.lm1"];
/// 🔩️ Rows that rest on the resistance of the studs.
const STUDS: &[&str] = &["6.2.1.3.mrd", "6.2.1.3.linear", "6.6.3.1.prd", "6.6.2.perstud", "6.6.1.2.etamin", "2.6.8.3.stud"];
/// 🪝️ Rows that rest on the plastic moment of the steel section and the bars over a support.
const HOGGING: &[&str] = &["5.4.2.3.cracked", "6.2.1.2.hogging", "6.2.2.4.vm", "6.4.ltb", "6.4.patch", "1-2.4.3.mfi"];
/// 🔗️ Rows whose resistance assumes full shear connection.
const FULL_CONNECTION: &[&str] = &["5.4.2.3.cracked", "6.2.1.4.mkappa", "6.2.2.4.vm-sagging", "2.lm1"];
/// 💪️ Rows that rest on the plastic sagging moment of the span.
const HIGH_GRADE: &[&str] = &["5.4.2.3.cracked", "6.2.1.3.mrd", "6.2.1.3.linear", "6.2.2.4.vm-sagging", "6.6.3.1.prd", "2.lm1"];
/// 🧵️ Rows that use the composite section without slip.
const NO_SLIP: &[&str] = &["7.2.2.stress", "7.3.1.deflection", "7.3.1.deflection-variable"];
/// 📉️ Rows whose deflection depends on the cracked length.
const DEFLECTION: &[&str] = &["7.3.1.deflection", "7.3.1.deflection-variable"];

/// 📍️ Rows at a support or of a cantilever, where a concentrated force beside mid-span can be worse than at mid-span.
const SUPPORT: &[&str] = &["5.4.2.3.cracked", "6.2.1.2.hogging", "6.2.1.construction", "6.2.1.reversal", "6.4.ltb", "7.3.1.deflection", "7.3.1.deflection-variable", "7.4.crack", "7.4.3.tension-stiffening", "2.5.4.1.shear-lag", "1-2.4.3.theta", "1-2.4.3.mfi"];

/// 📍️ Where a concentrated force without a position is tried before a failing row counts, as shares of the span. Own choice.
const TRIAL_POSITIONS: [f64; 8] = [0.02, 0.125, 0.25, 0.375, 0.625, 0.75, 0.875, 0.98];

/// 📍️ Whether an action is a concentrated force without a position.
fn is_unplaced(kind: ActionKind, f_k_n: f64, q_area_pa: f64, x_m: f64) -> bool {
    kind != ActionKind::Fatigue && f_k_n.abs() > 1.0 && q_area_pa.abs() <= 1e-12 && x_m <= 0.0
}

/// 📍️ The report in which a failure of a member with unplaced forces counts only if it also occurs with these forces at every one of [`TRIAL_POSITIONS`]; a row that holds at one of them is open. `assess` gives the rows of a document.
pub fn placed(document: &En1994Snapshot, report: CheckReport, assess: impl Fn(&En1994Snapshot) -> CheckReport) -> CheckReport {
    let loose = |id: &str| {
        let beam = document.beams.iter().filter(|beam| beam.id == id).any(|beam| beam.actions.iter().any(|a| is_unplaced(a.kind, a.f_k_n, a.q_area_pa, a.x_m)));
        beam || document.slabs.iter().filter(|slab| slab.id == id).any(|slab| slab.actions.iter().any(|a| is_unplaced(a.kind, a.f_k_n, a.q_area_pa, a.x_m)))
    };
    let mut failing: Vec<usize> = (0..report.checks.len()).filter(|index| report.checks[*index].status == CheckStatus::Fail && loose(&report.checks[*index].subject.entity_id)).collect();
    if failing.is_empty() {
        return report;
    }
    let mut checks = report.checks;
    let mut trial = document.clone();
    trial.columns.clear();
    trial.cases.clear();
    trial.beams.retain(|beam| failing.iter().any(|index| checks[*index].subject.entity_id == beam.id));
    trial.slabs.retain(|slab| failing.iter().any(|index| checks[*index].subject.entity_id == slab.id));
    for share in TRIAL_POSITIONS {
        let mut moved = trial.clone();
        for beam in &mut moved.beams {
            let x_m = share * beam.span_m;
            beam.actions.iter_mut().filter(|a| is_unplaced(a.kind, a.f_k_n, a.q_area_pa, a.x_m)).for_each(|a| a.x_m = x_m);
        }
        for slab in &mut moved.slabs {
            let x_m = share * slab.span_m;
            slab.actions.iter_mut().filter(|a| is_unplaced(a.kind, a.f_k_n, a.q_area_pa, a.x_m)).for_each(|a| a.x_m = x_m);
        }
        let holding: std::collections::BTreeSet<String> = assess(&moved).checks.into_iter().filter(|check| matches!(check.status, CheckStatus::Pass | CheckStatus::Warning | CheckStatus::UnverifiedBasis)).map(|check| check.id).collect();
        failing.retain(|index| {
            let check = &mut checks[*index];
            if !holding.contains(&check.id) {
                return true;
            }
            check.status = CheckStatus::UnverifiedBasis;
            check.explanation = lc(
                format!("{} The position of a concentrated force is not entered: with it at mid-span, an own assumption, this row fails, with it at {:.0} % of the span it holds.", check.explanation.en, share * 100.0),
                format!("{} Die Lage einer Einzellast ist nicht eingegeben: In Feldmitte, einer eigenen Annahme, versagt diese Zeile, bei {:.0} % der Stützweite ist sie eingehalten.", check.explanation.de, share * 100.0),
            );
            false
        });
        if failing.is_empty() {
            break;
        }
    }
    let mut settled = CheckReport::default();
    checks.into_iter().for_each(|check| settled.push(check));
    settled
}

/// 📍️ Names the concentrated forces without a position: they count at mid-span, which halves the shear force of a load at a support.
pub fn unplaced_force(actions: &[CharacteristicAction]) -> Option<LocalizedCopy> {
    let ids: Vec<&str> = actions.iter().filter(|a| is_unplaced(a.kind, a.f_k_n, a.q_area_pa, a.x_m)).map(|a| a.id.as_str()).collect();
    (!ids.is_empty()).then(|| {
        let ids = ids.join(", ");
        lc(format!("The position of the concentrated force {ids} is not entered; mid-span is an own assumption that can be too favourable here."), format!("Die Lage der Einzellast {ids} ist nicht eingegeben; Feldmitte ist eine eigene Annahme, die hier zu günstig sein kann."))
    })
}

/// 🚧️ One reason why the model does not cover some rows of a beam.
pub struct Limitation {
    families: &'static [&'static [&'static str]],
    reason: LocalizedCopy,
}

/// 🧭️ How the entered cracked length relates to the 15 % rule of EN 1994-1-1 5.4.2.3.
pub enum CrackedRule {
    NotUsed,
    Holds,
    Broken(LocalizedCopy),
}

/// 🧭️ The 15 % rule for the entered support, spans and cracked length.
pub fn cracked_rule(beam: &CompositeBeam) -> CrackedRule {
    let (own, other) = (beam.span_m, beam.neighbour_span_m());
    let ratio = own.min(other) / own.max(other).max(1e-9);
    if !beam.has_hogging() || beam.cracked_length_fraction <= 1e-9 {
        CrackedRule::NotUsed
    } else if beam.support == SupportCondition::Cantilever {
        CrackedRule::Broken(lc("The 15 % rule covers internal supports of continuous beams; a cantilever is cracked over its whole length, which this model does not follow.", "Die 15-%-Regel gilt für Innenstützen von Durchlaufträgern; ein Kragarm ist auf ganzer Länge gerissen, was dieses Modell nicht abbildet."))
    } else if ratio < CRACKED_SPAN_RATIO {
        CrackedRule::Broken(lc(format!("The span ratio {ratio:.2} is below {CRACKED_SPAN_RATIO}, so the 15 % rule does not apply; the cracked length has to come from the moment envelope, which this model does not do."), format!("Das Stützweitenverhältnis {} liegt unter {}, daher gilt die 15-%-Regel nicht; die gerissene Länge ist aus der Momentenumhüllenden zu bestimmen, was dieses Modell nicht leistet.", semio_s_plugin_norm_compliance::german_number(format_args!("{ratio:.2}")), semio_s_plugin_norm_compliance::german_number(CRACKED_SPAN_RATIO))))
    } else if (beam.cracked_length_fraction - CRACKED_FRACTION).abs() > 1e-3 {
        CrackedRule::Broken(lc(format!("The entered cracked length of {:.0} % is not that of the 15 % rule, and nothing here confirms it.", beam.cracked_length_fraction * 100.0), format!("Die eingegebene gerissene Länge von {:.0} % ist nicht die der 15-%-Regel, und nichts bestätigt sie hier.", beam.cracked_length_fraction * 100.0)))
    } else {
        CrackedRule::Holds
    }
}

/// 📐️ The depth of the plastic axis of the span with full shear connection as a share of the composite depth.
fn sagging_axis(document: &En1994Snapshot, beam: &CompositeBeam) -> f64 {
    let (p, half, section) = (AnnexParams::for_annex(document.annex), beam.spacing_m / 2.0, part_1_1::isection(&beam.steel));
    let width = cat::effective_width_m(cat::equivalent_span_m(beam.support, beam.span_m, false), 0.0, half, half, false);
    cat::plastic_full(&section, document.steel_f_y_pa / p.gamma_m0, beam.slab_thickness_m, width, part_1_1::concrete_height_m(beam), cat::fcc_beam_pa(beam.concrete_f_ck_pa, p.gamma_c)).y_na_m / (beam.slab_thickness_m + section.h).max(1e-9)
}

/// 🔗️ The degree of shear connection of the designed span.
fn connection_degree(document: &En1994Snapshot, beam: &CompositeBeam) -> f64 {
    let half = beam.spacing_m / 2.0;
    let width = cat::effective_width_m(cat::equivalent_span_m(beam.support, beam.span_m, false), 0.0, half, half, false);
    let full = part_1_1::n_cf_n(beam, width, document.steel_f_y_pa, document.annex);
    part_1_1::degree_from_capacity(part_studs::of(beam, &document.studs, document.annex).span_capacity_n(&part_studs::support_forces(beam, document.steel_f_y_pa, document.annex)), full.max(1.0))
}

/// 🚧️ Every limit of the model the beam exceeds.
fn of_beam(document: &En1994Snapshot, beam_in: &CompositeBeam) -> Vec<Limitation> {
    let mut beam = beam_in.clone();
    beam.steel = SteelSection::resolve(&beam.steel);
    let own = with_plate_strength(document, &beam);
    let document = &*own;
    let f_y = document.steel_f_y_pa;
    let mut found = Vec::new();
    let mut add = |families: &'static [&'static [&'static str]], reason: LocalizedCopy| found.push(Limitation { families, reason });

    if let Some(reason) = beyond_plates(beam.steel.thickest_plate_m()) {
        add(&[PLASTIC, GROSS, SHEAR, HOGGING], reason);
    }
    let materials = cat::material_scope(beam.concrete_f_ck_pa, part_1_1::plate_yield_pa(&beam.steel, 0.0, f_y), 0.0);
    if !materials.in_scope {
        add(&[PLASTIC, GROSS, SHEAR, STUDS], lc(format!("Not covered: {}.", materials.violation), format!("Nicht gedeckt: {}.", materials.violation_de)));
    }
    let studs = cat::material_scope(30e6, 355e6, document.studs.iter().filter(|s| s.beam_id == beam.id).map(|s| s.f_u_pa).fold(0.0, f64::max));
    if !studs.in_scope {
        add(&[STUDS], lc(format!("Not covered: {}.", studs.violation), format!("Nicht gedeckt: {}.", studs.violation_de)));
    }
    let (hp, b0) = (beam.sheeting.height_m, beam.sheeting.rib_width_m);
    if hp > 1e-9 && !beam.sheeting.ribs_parallel_to_beam && (hp > 0.085 + 1e-9 || b0 < hp - 1e-9) {
        add(
            &[STUDS],
            lc(
                format!("The reduction k_t of the stud resistance holds for ribs up to 85 mm high and at least as wide as high (6.6.4.2, recalled); entered are h_p = {:.0} mm and b_0 = {:.0} mm.", hp * 1e3, b0 * 1e3),
                format!("Die Abminderung k_t der Bolzentragfähigkeit gilt für Rippen bis 85 mm Höhe, die mindestens so breit wie hoch sind (6.6.4.2, nicht mit der gedruckten Norm verglichen); eingegeben sind h_p = {:.0} mm und b_0 = {:.0} mm.", hp * 1e3, b0 * 1e3),
            ),
        );
    }
    let axis = sagging_axis(document, &beam);
    if f_y > cat::USUAL_GRADE_PA && axis > cat::HIGH_GRADE_AXIS[1] {
        add(
            &[HIGH_GRADE],
            lc(
                format!("For S420 and S460 the plastic moment is defined only up to a plastic axis at 0.40 of the composite depth (6.2.1.2(2), recalled); here it lies at {axis:.2}."),
                format!("Für S420 und S460 ist das plastische Moment nur bis zu einer Nulllinie bei 0,40 der Verbundhöhe definiert (6.2.1.2(2), nicht mit der gedruckten Norm verglichen); hier liegt sie bei {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{axis:.2}"))),
            ),
        );
    }
    let class = part_1_1::section_class(&beam.steel, f_y);
    if class > 3 {
        add(&[PLASTIC, GROSS], lc("The steel section is of class 4: local buckling reduces it to an effective section, which is not implemented.", "Der Stahlquerschnitt hat Klasse 4: Lokales Beulen reduziert ihn auf einen wirksamen Querschnitt, der nicht umgesetzt ist."));
    } else if class == 3 {
        add(&[PLASTIC], lc("The steel section is of class 3, so it cannot reach the plastic moment this row uses.", "Der Stahlquerschnitt hat Klasse 3 und erreicht das plastische Moment dieser Zeile nicht."));
    }
    if beam.has_hogging() && class <= 2 {
        let (over, share) = part_1_1::web_class_over_support(&beam, f_y, part_studs::support_forces(&beam, f_y, document.annex).largest_n());
        if over > 2 {
            add(
                &[HOGGING],
                lc(
                    format!("Over the support the slab bars push {:.0} % of the web into compression, so the web is of class {over} there and the section cannot reach the plastic moment this row uses (EN 1993-1-1, Table 5.2).", share * 100.0),
                    format!("Über der Stütze drückt die Plattenbewehrung {:.0} % des Stegs, daher hat der Steg dort Klasse {over}, und der Querschnitt erreicht das plastische Moment dieser Zeile nicht (EN 1993-1-1, Tabelle 5.2).", share * 100.0),
                ),
            );
        }
    }
    if let Some((welded, holes)) = part_studs::fixing_matters(&document.studs, &beam) {
        let number = semio_s_plugin_norm_compliance::german_number;
        add(
            &[STUDS],
            lc(
                format!("The studs are counted as welded through the sheeting (k_t up to {welded:.2}); the document does not say so, and in cut holes at most {holes:.2} counts (Table 6.2)."),
                format!("Die Bolzen gelten als durch das Blech geschweißt (k_t bis {}); das steht nicht im Dokument, und in gestanzten Löchern zählt höchstens {} (Tabelle 6.2).", number(format_args!("{welded:.2}")), number(format_args!("{holes:.2}"))),
            ),
        );
    }
    let sharp = if beam_in.steel.r_m > 0.0 { class } else { part_1_1::section_class(&SteelSection { r_m: 0.0, ..beam.steel.clone() }, f_y) };
    if sharp > class && sharp > 2 {
        let families: &'static [&'static [&'static str]] = if sharp > 3 { &[PLASTIC, GROSS] } else { &[PLASTIC] };
        let radius = beam.steel.root_radius_m() * 1e3;
        add(families, lc(format!("The root radius is not entered; {radius:.0} mm follow from the entered area. Without fillets the section is of class {sharp} instead of {class}."), format!("Der Ausrundungsradius ist nicht eingegeben; {radius:.0} mm folgen aus der eingegebenen Fläche. Ohne Ausrundung hat der Querschnitt Klasse {sharp} statt {class}.")));
    }
    if part_1_1::shear_buckling_util(&beam.steel, f_y) > 1.0 {
        add(&[SHEAR], lc("The web is so slender that it can buckle in shear; the resistance V_b,Rd of EN 1993-1-5 is not implemented.", "Der Steg ist so schlank, dass er unter Schub beulen kann; der Widerstand V_b,Rd nach EN 1993-1-5 ist nicht umgesetzt."));
    }
    let degree = connection_degree(document, &beam);
    if degree < 1.0 - 1e-9 {
        add(&[FULL_CONNECTION], lc(format!("The resistance assumes full shear connection, but the degree of shear connection is {degree:.2}."), format!("Der Widerstand setzt vollständige Verdübelung voraus, der Verdübelungsgrad beträgt aber {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{degree:.2}")))));
    }
    if degree < SLIP_FREE_DEGREE {
        add(&[NO_SLIP], lc(format!("The degree of shear connection is {degree:.2}; the slip in the joint is not in this model."), format!("Der Verdübelungsgrad beträgt {}; der Schlupf in der Verbundfuge ist in diesem Modell nicht enthalten.", semio_s_plugin_norm_compliance::german_number(format_args!("{degree:.2}")))));
    }
    if let Some(reason) = unplaced_force(&beam.actions) {
        add(if beam.has_hogging() { &[SHEAR, SUPPORT] } else { &[SHEAR] }, reason);
    }
    match cracked_rule(&beam) {
        CrackedRule::Broken(reason) => add(&[&["5.4.2.3.cracked"], DEFLECTION], reason),
        CrackedRule::NotUsed if beam.has_hogging() => add(&[DEFLECTION], lc("The cracked length is 0, so the deflection leaves out the cracked concrete at the supports.", "Die gerissene Länge ist 0, daher lässt die Durchbiegung den gerissenen Beton an den Stützen weg.")),
        _ => {}
    }
    let (asked, counted) = (cat::requested_lanes(beam.bridge_lanes, beam.spacing_m), cat::notional_lanes(beam.bridge_lanes, beam.spacing_m));
    if asked > counted {
        add(&[&["2.lm1"]], lc(format!("Outside the range of our model: {asked} lanes are entered or fit on the girder spacing, but only {counted} are counted."), format!("Außerhalb des Bereichs unseres Modells: {asked} Fahrstreifen sind eingegeben oder passen auf den Trägerabstand, gerechnet wird aber nur mit {counted}.")));
    }
    if beam.support != SupportCondition::SimplySupported {
        add(&[&["2.lm1"]], lc("The traffic load is placed on a simple span; support moments of this beam are not in the model.", "Die Verkehrslast steht auf einem Einfeldträger; Stützmomente dieses Trägers sind nicht im Modell."));
    }
    found
}

/// 🔓️ The check left open for `reasons`; a failure, an informative and a not applicable row stay as they are.
pub fn opened<'a>(mut check: CheckResult, reasons: impl IntoIterator<Item = &'a LocalizedCopy>) -> CheckResult {
    if matches!(check.status, CheckStatus::Pass | CheckStatus::Warning | CheckStatus::UnverifiedBasis) {
        for reason in reasons {
            check.status = CheckStatus::UnverifiedBasis;
            check.explanation = lc(format!("{} {}", check.explanation.en, reason.en), format!("{} {}", check.explanation.de, reason.de));
        }
    }
    check
}

/// 📌️ The check left open for `assumption`; a failure stays a failure and names the assumption as well.
pub fn resting_on(mut check: CheckResult, assumption: &LocalizedCopy) -> CheckResult {
    if check.status == CheckStatus::Fail {
        check.explanation = lc(format!("{} {}", check.explanation.en, assumption.en), format!("{} {}", check.explanation.de, assumption.de));
        check
    } else {
        opened(check, [assumption])
    }
}

/// 🚧️ The report in which every row beyond the model of its beam is open.
pub fn hold(document: &En1994Snapshot, checks: Vec<CheckResult>) -> CheckReport {
    let mut known: BTreeMap<String, Vec<Limitation>> = BTreeMap::new();
    let mut report = CheckReport::default();
    for check in checks {
        let member = check.subject.entity_id.clone();
        let family = check.id.strip_prefix("en1994.").and_then(|rest| rest.strip_suffix(member.as_str())).and_then(|rest| rest.strip_suffix('.')).unwrap_or_default().to_owned();
        if ![PLASTIC, GROSS, SHEAR, STUDS, HOGGING].iter().any(|families| families.contains(&family.as_str())) {
            report.push(check);
            continue;
        }
        let limitations = known.entry(member.clone()).or_insert_with(|| semio_s_plugin_norm_compliance::record_ndp_reads(|| document.beams.iter().filter(|beam| beam.id == member).flat_map(|beam| of_beam(document, beam)).collect()).0);
        report.push(opened(check, limitations.iter().filter(|l| l.families.iter().any(|families| families.contains(&family.as_str()))).map(|l| &l.reason)));
    }
    report
}
