//! 🚂 Row checks of the rail and dust collections: derailment actions on a railway bridge (EN 1991-2, 6.7.1), the rail load groups of Table 6.11, the footbridge service vehicle (EN 1991-2, 5.6.3) and the dust explosion of a silo (EN 1991-4 with the vent sizing of EN 14491).
//! Every registry value is unverified and cited by the covering check; a row with an input outside the domain is an invalid input without a fallback. The helpers below are shared with the other row checks of the inferences.

extern crate semio_s_artifact_norm_en1991_checks as checks;
extern crate semio_s_artifact_norm_en1991_model as model;

#[path = "🧮️formulas/🦀️.rs"]
pub mod formulas;

#[path = "🧾️input-bounds/🦀️.rs"]
pub mod input_bounds;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

use checks::{assess_covers, assess_covers_with, invalid_input, value_row, Entry, Zero};
use model::{DustExplosion, En1991Snapshot, Footbridge, RailDerailment, RailLoadGroup, StructureKind};
use semio_s_plugin_norm_compliance::incremental_evaluation::Scope;
use semio_s_plugin_norm_compliance::{ActionFactors, AnnexChoice, CheckReport, CheckResult, CheckStatus, ClauseId, DesignSituation, LocalizedCopy, Quantity, QuantityKind, ReliabilityClass, Remedy, SubjectRef};

fn copy(en: &str, de: &str) -> LocalizedCopy { LocalizedCopy::new(en, de) }
fn force(n: f64) -> Quantity { Quantity::new(QuantityKind::Force, n) }
fn length(m: f64) -> Quantity { Quantity::new(QuantityKind::Length, m) }
fn area(m2: f64) -> Quantity { Quantity::new(QuantityKind::Area, m2) }

/// 🚂 Registry id of the LM71 axle and distributed load.
const NDP_LM71: &str = "ndp.en1991.e2-14.1";

/// 🔢 Representative positive values offered as remedy options for a non-positive input.
pub fn positive() -> Vec<String> { vec!["1".into(), "10".into(), "100".into()] }

/// 🔢 The first input of `values` that is not a finite positive number, with its leaf and label.
pub fn first_non_positive<'a>(values: &[(&'a str, f64, (&'a str, &'a str))]) -> Option<(&'a str, f64, (&'a str, &'a str))> { values.iter().copied().find(|(_, v, _)| !(v.is_finite() && *v > 0.0)) }

/// 🕳️ Refuses the first input of `values` that is not a finite positive number, so a demand that would shrink to zero with it is reported instead of passing; returns whether one was refused. `id` and `path` are the prefixes the leaf is appended to.
#[allow(clippy::too_many_arguments)]
pub fn refuse_non_positive(report: &mut CheckReport, annex: AnnexChoice, part: &str, clause: ClauseId, entity: &str, id: &str, path: &str, values: &[(&str, f64, (&str, &str))]) -> bool {
    let Some((leaf, value, label)) = first_non_positive(values) else { return false };
    invalid(report, annex, format!("en1991.input.{id}{leaf}"), part, clause, entity, format!("{path}{leaf}"), label, &value.to_string(), vec!["> 0".into()]);
    true
}

/// ➖️ Refuses the first input of `values` that is negative or not finite where 0 is a possible entry, so no demand is lowered by it; returns whether one was refused. `id` and `path` are the prefixes the leaf is appended to.
#[allow(clippy::too_many_arguments)]
pub fn refuse_negative(report: &mut CheckReport, annex: AnnexChoice, part: &str, clause: ClauseId, entity: &str, id: &str, path: &str, values: &[(&str, f64, (&str, &str))]) -> bool {
    let Some((leaf, value, label)) = values.iter().copied().find(|(_, value, _)| !(value.is_finite() && *value >= 0.0)) else { return false };
    invalid(report, annex, format!("en1991.input.{id}{leaf}"), part, clause, entity, format!("{path}{leaf}"), label, &value.to_string(), vec!["≥ 0".into()]);
    true
}

/// 🚆 Refuses a rail row whose classification factor α is none of the admissible values (EN 1991-2, 6.3.2): its loads are multiples of α; returns whether it was refused.
fn refuse_rail_alpha(document: &En1991Snapshot, annex: AnnexChoice, report: &mut CheckReport, collection: &str, row_id: &str) -> bool {
    let (admissible, _) = semio_s_plugin_norm_compliance::record_ndp_reads(checks::part_2::rail_alphas);
    if admissible.iter().any(|alpha| (alpha - document.rail_alpha).abs() < 1e-9) {
        return false;
    }
    invalid(report, annex, format!("en1991.input.{collection}.{row_id}.railAlpha"), "DIN EN 1991-2", ClauseId::new("EN 1991-2", "§6.3.2", "6.3.2"), row_id, "railAlpha".into(), ("rail classification factor α", "Klassifizierungsbeiwert α der Bahnlasten"), &document.rail_alpha.to_string(), admissible.iter().map(|alpha| alpha.to_string()).collect());
    true
}

/// ❄️ The factors of a roof whose absence would erase or understate its snow load: the exposure and thermal coefficients and the height of a claimed parapet.
pub fn roof_snow_inputs(roof: &model::RoofArea) -> [(&'static str, f64, (&'static str, &'static str)); 3] {
    [("parapetHeight", if roof.has_parapet { roof.parapet_height } else { 1.0 }, ("parapet height (positive)", "Attikahöhe (positiv)")), ("cE", roof.c_e, ("exposure coefficient C_e (positive)", "Umgebungskoeffizient C_e (positiv)")), ("cT", roof.c_t, ("thermal coefficient C_t (positive)", "Temperaturbeiwert C_t (positiv)"))]
}

/// 🏠️ The geometry of a roof whose negative value would lower its snow load: the pitch and the height of the drift obstruction.
pub fn roof_snow_geometry(roof: &model::RoofArea) -> [(&'static str, f64, (&'static str, &'static str)); 2] {
    [("pitchDeg", roof.pitch_deg, ("roof pitch α", "Dachneigung α")), ("driftObstructionHeight", roof.drift_obstruction_height, ("height of the drift obstruction (0 = none)", "Höhe des Verwehungshindernisses (0 = kein Hindernis)"))]
}

/// 🌡️ Refuses a maximum shade air temperature that does not exceed the minimum: the temperature range, and with it the whole thermal action, would vanish; returns whether it was refused.
pub fn refuse_temperature_range(report: &mut CheckReport, annex: AnnexChoice, document: &En1991Snapshot, entity: &str, id: &str) -> bool {
    if document.t_max > document.t_min {
        return false;
    }
    invalid(report, annex, format!("en1991.input.{id}tMax"), "DIN EN 1991-1-5", ClauseId::new("EN 1991-1-5", "§5 / §6.1", "5"), entity, "tMax".into(), ("maximum shade air temperature T_max (above T_min)", "maximale Außenlufttemperatur T_max (über T_min)"), &document.t_max.to_string(), vec![format!("> {}", document.t_min)]);
    true
}

/// 🌡️ The shade air temperatures of the document as entries of a temperature range: 0 °C may be meant or forgotten.
pub fn temperature_entries(document: &En1991Snapshot) -> [Entry; 2] {
    [("tMax", ("Maximum shade air temperature T_max", "Maximale Außenlufttemperatur T_max"), document.t_max), ("tMin", ("Minimum shade air temperature T_min", "Minimale Außenlufttemperatur T_min"), document.t_min)].map(|(leaf, label, value)| Entry::new("", leaf, label, value, Zero::Doubtful))
}

/// 🚫 An invalid-input check on one leaf of a row, with the admissible values as remedy options; silent when the [`input_bounds`] already report the same field.
#[allow(clippy::too_many_arguments)]
pub fn invalid(report: &mut CheckReport, annex: AnnexChoice, id: String, part: &str, clause: ClauseId, entity: &str, path: String, label: (&str, &str), found: &str, admissible: Vec<String>) {
    if !input_bounds::reports(&id, &path, found) {
        push_invalid(report, annex, id, part, clause, entity, path, label, found, admissible);
    }
}

#[allow(clippy::too_many_arguments)]
fn push_invalid(report: &mut CheckReport, annex: AnnexChoice, id: String, part: &str, clause: ClauseId, entity: &str, path: String, label: (&str, &str), found: &str, admissible: Vec<String>) {
    let (label_en, label_de) = label;
    let numeric = found.split(' ').next().is_some_and(|number| number.parse::<f64>().is_ok());
    let found_de = if numeric { semio_s_plugin_norm_compliance::german_number(found) } else { found.to_owned() };
    report.push(invalid_input(&id, part, clause, SubjectRef::new(entity, path, copy(label_en, label_de)), copy(&format!("Known {label_en}"), &format!("Bekannter Wert: {label_de}")), copy(&format!("'{found}' is not an admissible {label_en}; the check is not evaluated with an invented default."), &format!("'{found_de}' ist kein zulässiger Wert für {label_de}; der Nachweis wird nicht mit einem erfundenen Ersatzwert geführt.")), admissible, annex));
}

/// ℹ️ An information check that reports one quantity without a verdict and cites every registry value read since the previous check.
#[allow(clippy::too_many_arguments)]
pub fn info_check(id: String, part: &str, clause: ClauseId, subject: SubjectRef, title: LocalizedCopy, quantity: Quantity, explanation: LocalizedCopy, annex: AnnexChoice) -> CheckResult {
    info_check_on(id, part, clause, subject, title, quantity, explanation, annex, &[])
}

/// 🔖 An information check whose quantity rests on the given registry values besides every one read since the previous check.
#[allow(clippy::too_many_arguments)]
pub fn info_check_on(id: String, part: &str, clause: ClauseId, subject: SubjectRef, title: LocalizedCopy, quantity: Quantity, explanation: LocalizedCopy, annex: AnnexChoice, ndps: &[&str]) -> CheckResult {
    let cited = [ndps, &semio_s_plugin_norm_compliance::drain_ndp_reads()[..]].concat();
    value_row(CheckResult::assess(id, part, clause, subject, title), quantity, annex, &cited).explanation(explanation).build()
}

fn raise(subject: SubjectRef, kind: QuantityKind, label: (&str, &str), unit: &str, scale: f64, current: f64, required: f64) -> Remedy {
    let (c, r) = (current / scale, required / scale);
    Remedy::at_least(subject, Quantity::new(kind, current), Quantity::new(kind, required), copy(&format!("Raise the {} from {c:.3} {unit} to at least {r:.3} {unit}.", label.0), &format!("{} von {} {unit} auf mindestens {} {unit} erhöhen.", label.1, semio_s_plugin_norm_compliance::german_number(format_args!("{c:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{r:.3}")))))
}

fn not_applicable(annex: AnnexChoice, id: String, part: &str, clause: ClauseId, subject: SubjectRef, title: (&str, &str), reason: (&str, &str)) -> CheckResult {
    CheckResult::assess(id, part, clause, subject, copy(title.0, title.1)).not_applicable(copy(reason.0, reason.1)).annex(annex).build()
}

/// 🚂 The row checks of the dust explosions, the rail load groups and the rail derailments, in the order of the units of the incremental evaluation.
pub fn check_rows(document: &En1991Snapshot, annex: AnnexChoice, report: &mut CheckReport, scope: Scope<'_>) {
    for (_, row) in document.dust_explosions.iter().enumerate().filter(|(i, _)| scope.admits("dustExplosions", *i)) { check_dust_explosion(annex, report, row); }
    for (_, row) in document.rail_load_groups.iter().enumerate().filter(|(i, _)| scope.admits("railLoadGroups", *i)) { check_rail_load_group(document, annex, report, row); }
    for (_, row) in document.rail_derailments.iter().enumerate().filter(|(i, _)| scope.admits("railDerailments", *i)) { check_rail_derailment(document, annex, report, row); }
}

/// 💥 One dust explosion: the inputs lie in the validity range of the vent area formula, the vent area covers the area the reduced explosion pressure requires and the pressure ratio p_red / p_max is reported.
fn check_dust_explosion(annex: AnnexChoice, report: &mut CheckReport, row: &DustExplosion) {
    let base = format!("dustExplosions[id={}]", row.id);
    let subject = |leaf: &str| SubjectRef::new(&row.id, &format!("{base}.{leaf}"), copy(&format!("Dust explosion {}", row.id), &format!("Staubexplosion {}", row.id)));
    let clause = || ClauseId::new("EN 1991-4", "EN 14491", "-");
    if !(row.vent_area.is_finite() && row.vent_area > 0.0) {
        invalid(report, annex, format!("en1991.input.dustExplosions.{}.ventArea", row.id), "DIN EN 1991-4", clause(), &row.id, format!("{base}.ventArea"), ("vent area A_v", "Entlastungsfläche A_v"), &row.vent_area.to_string(), positive());
        return;
    }
    if let Some((leaf, (low, high), label)) = formulas::dust_out_of_domain(row.kst, row.p_max, row.volume, row.static_opening_pressure, row.design_pressure) {
        let found = match leaf { "kst" => row.kst, "pMax" => row.p_max, "volume" => row.volume, "staticOpeningPressure" => row.static_opening_pressure, _ => row.design_pressure };
        let options = vec![format!("{low}"), format!("{}", (low + high) / 2.0), format!("{high}")];
        let contradictory = leaf == "designPressure" && row.design_pressure < row.static_opening_pressure;
        if found.is_finite() && found > 0.0 && !contradictory {
            report.push(CheckResult::assess(format!("en1991.4.dust-vent-area.{}", row.id), "DIN EN 1991-4", clause(), subject(leaf), copy("Vent area A_v for the reduced explosion pressure", "Entlastungsfläche A_v für den reduzierten Explosionsdruck"))
                .informative(area(row.vent_area))
                .status(CheckStatus::UnverifiedBasis)
                .annex(annex)
                .explanation(copy(&format!("The vent area formula of EN 14491 covers values of the {} from {low} to {high}; {found} is outside, so the vent area is not verified here.", label.0), &format!("Die Formel für die Entlastungsfläche nach EN 14491 gilt für {} von {} bis {}; {} liegt außerhalb, die Entlastungsfläche ist hier nicht nachgewiesen.", label.1, semio_s_plugin_norm_compliance::german_number(low), semio_s_plugin_norm_compliance::german_number(high), semio_s_plugin_norm_compliance::german_number(found))))
                .remedy(Remedy::one_of(subject(leaf), options, copy(&format!("Correct the {} if it is mistyped; otherwise size the vent area with a method for this range.", label.0), &format!("{} berichtigen, falls falsch eingegeben; sonst die Entlastungsfläche mit einem Verfahren für diesen Bereich bemessen.", label.1))))
                .ndp_reads()
                .build());
            return;
        }
        invalid(report, annex, format!("en1991.input.dustExplosions.{}.{leaf}", row.id), "DIN EN 1991-4", clause(), &row.id, format!("{base}.{leaf}"), label, &found.to_string(), options);
        return;
    }
    let required = formulas::dust_vent_area_m2(row.kst, row.p_max, row.volume, row.static_opening_pressure, row.design_pressure);
    let remedy = (row.vent_area + 1e-9 < required).then(|| raise(subject("ventArea"), QuantityKind::Area, ("vent area", "Entlastungsfläche"), "m²", 1.0, row.vent_area, required));
    report.push(assess_covers(&format!("en1991.4.dust-vent-area.{}", row.id), "DIN EN 1991-4", clause(), subject("ventArea"), copy("Vent area A_v for the reduced explosion pressure", "Entlastungsfläche A_v für den reduzierten Explosionsdruck"), area(row.vent_area), area(required), copy(&format!("A_v,req = [c1 p_max K_St p_red^e1 + c2 (p_stat − 0.1 bar) p_red^e2] V^e3 = {required:.3} m² for K_St = {:.0} bar m/s, p_max = {:.2} bar, V = {:.1} m³, p_stat = {:.2} bar and p_red = {:.2} bar; the provided vent area is {:.3} m².", row.kst, row.p_max / 1e5, row.volume, row.static_opening_pressure / 1e5, row.design_pressure / 1e5, row.vent_area), &format!("A_v,erf = [c1 p_max K_St p_red^e1 + c2 (p_stat − 0,1 bar) p_red^e2] V^e3 = {} m² für K_St = {:.0} bar m/s, p_max = {} bar, V = {} m³, p_stat = {} bar und p_red = {} bar; vorhanden sind {} m².", semio_s_plugin_norm_compliance::german_number(format_args!("{required:.3}")), row.kst, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", row.p_max / 1e5)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", row.volume)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", row.static_opening_pressure / 1e5)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", row.design_pressure / 1e5)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", row.vent_area)))), annex, remedy));
    report.push(info_check(format!("en1991.4.dust-pressure.{}", row.id), "DIN EN 1991-4", clause(), subject("designPressure"), copy("Reduction p_red / p_max of the explosion pressure", "Abminderung p_red / p_max des Explosionsdrucks"), Quantity::new(QuantityKind::Dimensionless, row.design_pressure / row.p_max), copy(&format!("The venting reduces the maximum explosion pressure {:.2} bar to {:.2} bar, a ratio of {:.3}.", row.p_max / 1e5, row.design_pressure / 1e5, row.design_pressure / row.p_max), &format!("Die Entlastung mindert den maximalen Explosionsdruck {} bar auf {} bar, ein Verhältnis von {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", row.p_max / 1e5)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", row.design_pressure / 1e5)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", row.design_pressure / row.p_max)))), annex));
}

/// 🛤️ Names a component factor below that of its load group in Table 6.11, which holds only where the component acts favourably.
fn with_group_factor(mut check: CheckResult, group: &str, entered: f64, table: f64) -> CheckResult {
    if entered + 1e-9 < table {
        check.explanation = copy(
            &format!("{} The entered factor {entered:.2} is below the {table:.2} of Table 6.11 for {group}: allowed only where this component acts favourably, otherwise enter {table:.2}.", check.explanation.en),
            &format!("{} Der eingegebene Faktor {} liegt unter dem Wert {} der Tabelle 6.11 für {group}: nur zulässig, wenn diese Komponente günstig wirkt, sonst {} eingeben.", check.explanation.de, semio_s_plugin_norm_compliance::german_number(format_args!("{entered:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{table:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{table:.2}"))),
        );
    }
    check
}

/// 🛤️ One rail load group of Table 6.11: the group and the component factors are valid, the assumed group actions cover the factored characteristic LM71 axle, LM71 distributed load, longitudinal force and nosing force, and the combination values of EN 1990 are reported.
fn check_rail_load_group(document: &En1991Snapshot, annex: AnnexChoice, report: &mut CheckReport, row: &RailLoadGroup) {
    let base = format!("railLoadGroups[id={}]", row.id);
    let subject = |leaf: &str| SubjectRef::new(&row.id, &format!("{base}.{leaf}"), copy(&format!("Rail load group {}", row.id), &format!("Eisenbahn-Lastgruppe {}", row.id)));
    let clause = || ClauseId::new("EN 1991-2", "Table 6.11", "6.8.2");
    if document.structure_kind != StructureKind::Bridge {
        report.push(not_applicable(annex, format!("en1991.2.rail-group-axle.{}", row.id), "DIN EN 1991-2", clause(), subject("loadGroup"), ("Rail load group", "Eisenbahn-Lastgruppe"), ("Structure kind is building: rail load groups are not applicable.", "Tragwerksart ist Gebäude: Eisenbahn-Lastgruppen sind nicht anwendbar.")));
        return;
    }
    if !formulas::RAIL_GROUPS.contains(&row.load_group.as_str()) {
        invalid(report, annex, format!("en1991.input.railLoadGroups.{}.loadGroup", row.id), "DIN EN 1991-2", clause(), &row.id, format!("{base}.loadGroup"), ("rail load group", "Eisenbahn-Lastgruppe"), &row.load_group, formulas::RAIL_GROUPS.iter().map(|g| g.to_string()).collect());
        return;
    }
    for (leaf, value, label) in [("factorVertical", row.factor_vertical, ("vertical component factor", "Faktor der Vertikalkomponente")), ("factorLongitudinal", row.factor_longitudinal, ("longitudinal component factor", "Faktor der Längskomponente")), ("factorLateral", row.factor_lateral, ("lateral component factor", "Faktor der Querkomponente"))] {
        if !(value.is_finite() && (0.0..=1.0).contains(&value)) {
            invalid(report, annex, format!("en1991.input.railLoadGroups.{}.{leaf}", row.id), "DIN EN 1991-2", clause(), &row.id, format!("{base}.{leaf}"), label, &value.to_string(), vec!["0".into(), "0.5".into(), "1".into()]);
            return;
        }
    }
    if refuse_rail_alpha(document, annex, report, "railLoadGroups", &row.id) {
        return;
    }
    let alpha = document.rail_alpha;
    let group = &row.load_group;
    let (least_vertical, least_longitudinal, least_lateral) = formulas::group_factors(group);
    let axle = row.factor_vertical * checks::part_2::rail_lm71_axle_n(alpha);
    let remedy = (row.assumed_axle_load + 1e-9 < axle).then(|| raise(subject("assumedAxleLoad"), QuantityKind::Force, ("group axle load", "Gruppen-Achslast"), "kN", 1000.0, row.assumed_axle_load, axle));
    report.push(with_group_factor(assess_covers_with(&format!("en1991.2.rail-group-axle.{}", row.id), "DIN EN 1991-2", clause(), subject("assumedAxleLoad"), copy("Group axle load of the LM71", "Gruppen-Achslast des LM71"), force(row.assumed_axle_load), force(axle), copy(&format!("{group}: {:.2} · α Q_vk = {:.2} · {alpha:.2} · 250 kN = {:.1} kN per axle; the assumed group axle load is {:.1} kN.", row.factor_vertical, row.factor_vertical, axle / 1000.0, row.assumed_axle_load / 1000.0), &format!("{group}: {} · α Q_vk = {} · {} · 250 kN = {} kN je Achse; angesetzt sind {} kN.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", row.factor_vertical)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", row.factor_vertical)), semio_s_plugin_norm_compliance::german_number(format_args!("{alpha:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", axle / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", row.assumed_axle_load / 1000.0)))), annex, remedy, &[NDP_LM71], &[Entry::new(&row.id, format!("{base}.factorVertical"), ("Vertical component factor", "Faktor der Vertikalkomponente"), row.factor_vertical, Zero::Doubtful)]), group, row.factor_vertical, least_vertical));
    let udl = row.factor_vertical * formulas::rail_group_udl_n_m(group, alpha);
    let remedy = (row.assumed_udl + 1e-9 < udl).then(|| raise(subject("assumedUdl"), QuantityKind::Force, ("group distributed load", "Gruppen-Streckenlast"), "kN/m", 1000.0, row.assumed_udl, udl));
    report.push(with_group_factor(assess_covers_with(&format!("en1991.2.rail-group-udl.{}", row.id), "DIN EN 1991-2", clause(), subject("assumedUdl"), copy("Group distributed load", "Gruppen-Streckenlast"), force(row.assumed_udl), force(udl), copy(&format!("{group}: {:.2} · q = {:.2} · {:.1} kN/m = {:.1} kN/m (q is α q_vk of LM71, at least 150 kN/m of SW/2 in its groups); the assumed group distributed load is {:.1} kN/m.", row.factor_vertical, row.factor_vertical, formulas::rail_group_udl_n_m(group, alpha) / 1000.0, udl / 1000.0, row.assumed_udl / 1000.0), &format!("{group}: {} · q = {} · {} kN/m = {} kN/m (q ist α q_vk des LM71, in den Gruppen mit SW/2 mindestens 150 kN/m); angesetzt sind {} kN/m.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", row.factor_vertical)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", row.factor_vertical)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", formulas::rail_group_udl_n_m(group, alpha) / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", udl / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", row.assumed_udl / 1000.0)))), annex, remedy, &[NDP_LM71], &[Entry::new(&row.id, format!("{base}.factorVertical"), ("Vertical component factor", "Faktor der Vertikalkomponente"), row.factor_vertical, Zero::Doubtful)]), group, row.factor_vertical, least_vertical));
    if !refuse_non_positive(report, annex, "DIN EN 1991-2", clause(), &row.id, &format!("railLoadGroups.{}.", row.id), "", &[("bridgeSpan", document.bridge_span, ("bridge span L (positive)", "Brückenstützweite L (positiv)"))]) {
        let longitudinal = row.factor_longitudinal * formulas::rail_group_longitudinal_n(group, document.bridge_span, alpha);
        let remedy = (row.assumed_longitudinal + 1e-9 < longitudinal).then(|| raise(subject("assumedLongitudinal"), QuantityKind::Force, ("group longitudinal force", "Gruppen-Längskraft"), "kN", 1000.0, row.assumed_longitudinal, longitudinal));
        report.push(with_group_factor(assess_covers_with(&format!("en1991.2.rail-group-longitudinal.{}", row.id), "DIN EN 1991-2", clause(), subject("assumedLongitudinal"), copy("Group longitudinal force (traction and braking)", "Gruppen-Längskraft (Anfahren und Bremsen)"), force(row.assumed_longitudinal), force(longitudinal), copy(&format!("{group}: {:.2} · max(Q_lak, Q_lbk) = {:.2} · {:.1} kN = {:.1} kN for L = {:.1} m, with α for LM71 and 35 kN/m without α for SW/2; the assumed group longitudinal force is {:.1} kN.", row.factor_longitudinal, row.factor_longitudinal, formulas::rail_group_longitudinal_n(group, document.bridge_span, alpha) / 1000.0, longitudinal / 1000.0, document.bridge_span, row.assumed_longitudinal / 1000.0), &format!("{group}: {} · max(Q_lak, Q_lbk) = {} · {} kN = {} kN für L = {} m, mit α für LM71 und 35 kN/m ohne α für SW/2; angesetzt sind {} kN.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", row.factor_longitudinal)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", row.factor_longitudinal)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", formulas::rail_group_longitudinal_n(group, document.bridge_span, alpha) / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", longitudinal / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", document.bridge_span)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", row.assumed_longitudinal / 1000.0)))), annex, remedy, &[], &[Entry::new(&row.id, format!("{base}.factorLongitudinal"), ("Longitudinal component factor", "Faktor der Längskomponente"), row.factor_longitudinal, Zero::Doubtful)]), group, row.factor_longitudinal, least_longitudinal));
    }
    let lateral = row.factor_lateral * formulas::rail_nosing_n(alpha);
    let remedy = (row.assumed_lateral + 1e-9 < lateral).then(|| raise(subject("assumedLateral"), QuantityKind::Force, ("group lateral force", "Gruppen-Querkraft"), "kN", 1000.0, row.assumed_lateral, lateral));
    report.push(with_group_factor(assess_covers_with(&format!("en1991.2.rail-group-lateral.{}", row.id), "DIN EN 1991-2", clause(), subject("assumedLateral"), copy("Group lateral force (nosing)", "Gruppen-Querkraft (Schlingern)"), force(row.assumed_lateral), force(lateral), copy(&format!("{group}: {:.2} · α Q_sk = {:.2} · {:.2} · 100 kN = {:.1} kN (α not below 1); the assumed group lateral force is {:.1} kN.", row.factor_lateral, row.factor_lateral, alpha.max(1.0), lateral / 1000.0, row.assumed_lateral / 1000.0), &format!("{group}: {} · α Q_sk = {} · {} · 100 kN = {} kN (α nicht unter 1); angesetzt sind {} kN.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", row.factor_lateral)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", row.factor_lateral)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", alpha.max(1.0))), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", lateral / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", row.assumed_lateral / 1000.0)))), annex, remedy, &[], &[Entry::new(&row.id, format!("{base}.factorLateral"), ("Lateral component factor", "Faktor der Querkomponente"), row.factor_lateral, Zero::Doubtful)]), group, row.factor_lateral, least_lateral));
    let Some(psi) = ActionFactors::new(annex, ReliabilityClass::RC2, DesignSituation::Persistent).domain(semio_s_plugin_norm_compliance::action_factors::Domain::Bridge).psi_known("rail_traffic") else { return };
    report.push(info_check_on(format!("en1991.2.rail-group-combination.{}", row.id), "DIN EN 1991-2", clause(), subject("assumedAxleLoad"), copy("Combination values of the group axle load", "Kombinationswerte der Gruppen-Achslast"), force(psi.psi_1 * axle), copy(&format!("{group}: characteristic {:.1} kN, combination ψ₀ Q = {:.1} kN, frequent ψ₁ Q = {:.1} kN, quasi-permanent ψ₂ Q = {:.1} kN per axle (ψ₀/ψ₁/ψ₂ = {:.2}/{:.2}/{:.2} of EN 1990 Table A2.3, unverified).", axle / 1000.0, psi.psi_0 * axle / 1000.0, psi.psi_1 * axle / 1000.0, psi.psi_2 * axle / 1000.0, psi.psi_0, psi.psi_1, psi.psi_2), &format!("{group}: charakteristisch {} kN, Kombination ψ₀ Q = {} kN, häufig ψ₁ Q = {} kN, quasi-ständig ψ₂ Q = {} kN je Achse (ψ₀/ψ₁/ψ₂ = {}/{}/{} nach EN 1990 Tabelle A2.3, ungeprüft).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", axle / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", psi.psi_0 * axle / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", psi.psi_1 * axle / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", psi.psi_2 * axle / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", psi.psi_0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", psi.psi_1)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", psi.psi_2)))), annex, &[NDP_LM71]));
}

/// 🚆 One derailment action on a railway bridge (EN 1991-2, 6.7.1): the design situation is I or II, the assumed line load covers the registry factor of the situation times α q_vk, the loaded length covers the registry length and the offset from the track axis is reported against the registry multiple of the track gauge.
fn check_rail_derailment(document: &En1991Snapshot, annex: AnnexChoice, report: &mut CheckReport, row: &RailDerailment) {
    let base = format!("railDerailments[id={}]", row.id);
    let subject = |leaf: &str| SubjectRef::new(&row.id, &format!("{base}.{leaf}"), copy(&format!("Rail derailment {}", row.id), &format!("Eisenbahn-Entgleisung {}", row.id)));
    let clause = || ClauseId::new("EN 1991-2", "§6.7.1", "6.7.1");
    if document.structure_kind != StructureKind::Bridge {
        report.push(not_applicable(annex, format!("en1991.2.derail-line-load.{}", row.id), "DIN EN 1991-2", clause(), subject("situation"), ("Derailment line load", "Entgleisungs-Linienlast"), ("Structure kind is building: rail bridge derailment is not applicable.", "Tragwerksart ist Gebäude: die Entgleisung auf Eisenbahnbrücken ist nicht anwendbar.")));
        return;
    }
    let Some(line) = formulas::derail_line_load_n_m(&row.situation, document.rail_alpha) else {
        invalid(report, annex, format!("en1991.input.railDerailments.{}.situation", row.id), "DIN EN 1991-2", clause(), &row.id, format!("{base}.situation"), ("design situation (i or ii)", "Bemessungssituation (i oder ii)"), &row.situation, formulas::SITUATIONS.iter().map(|s| s.to_string()).collect());
        return;
    };
    if refuse_rail_alpha(document, annex, report, "railDerailments", &row.id) {
        return;
    }
    if let Some((leaf, value, label)) = first_non_positive(&[("assumedLineLoad", row.assumed_line_load, ("assumed line load", "angesetzte Linienlast")), ("loadedLength", row.loaded_length, ("loaded length", "belastete Länge"))]) {
        invalid(report, annex, format!("en1991.input.railDerailments.{}.{leaf}", row.id), "DIN EN 1991-2", clause(), &row.id, format!("{base}.{leaf}"), label, &value.to_string(), positive());
        return;
    }
    if !(row.offset.is_finite() && row.offset >= 0.0) {
        invalid(report, annex, format!("en1991.input.railDerailments.{}.offset", row.id), "DIN EN 1991-2", clause(), &row.id, format!("{base}.offset"), ("offset from the track axis", "Abstand von der Gleisachse"), &row.offset.to_string(), vec!["0".into(), "1".into(), "2".into()]);
        return;
    }
    let name = if row.situation == "i" { "I" } else { "II" };
    let remedy = (row.assumed_line_load + 1e-9 < line).then(|| raise(subject("assumedLineLoad"), QuantityKind::Force, ("assumed line load", "angesetzte Linienlast"), "kN/m", 1000.0, row.assumed_line_load, line));
    report.push(assess_covers(&format!("en1991.2.derail-line-load.{}", row.id), "DIN EN 1991-2", clause(), subject("assumedLineLoad"), copy("Derailment line load", "Entgleisungs-Linienlast"), force(row.assumed_line_load), force(line), copy(&format!("Design situation {name}: the line load is {:.1} kN/m (1.4 α q_vk of LM71; in situation I four axle loads of 1.4 α 250 kN act in addition and are not part of this row); the assumed line load is {:.1} kN/m.", line / 1000.0, row.assumed_line_load / 1000.0), &format!("Bemessungssituation {name}: die Linienlast beträgt {} kN/m (1,4 α q_vk des LM71; in Situation I wirken zusätzlich vier Achslasten von 1,4 α 250 kN, die nicht Teil dieser Zeile sind); angesetzt sind {} kN/m.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", line / 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", row.assumed_line_load / 1000.0)))), annex, remedy));
    let span = formulas::derail_length_m();
    let remedy = (row.loaded_length + 1e-9 < span).then(|| raise(subject("loadedLength"), QuantityKind::Length, ("loaded length", "belastete Länge"), "m", 1.0, row.loaded_length, span));
    report.push(assess_covers(&format!("en1991.2.derail-length.{}", row.id), "DIN EN 1991-2", clause(), subject("loadedLength"), copy("Loaded length of the derailment line load", "Belastete Länge der Entgleisungs-Linienlast"), length(row.loaded_length), length(span), copy(&format!("The derailment line load acts over {span:.1} m along the track; the assumed loaded length is {:.1} m.", row.loaded_length), &format!("Die Entgleisungs-Linienlast wirkt über {} m entlang des Gleises; angesetzt sind {} m.", semio_s_plugin_norm_compliance::german_number(format_args!("{span:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", row.loaded_length)))), annex, remedy));
    let limit = formulas::derail_offset_limit_m();
    let remedy = (row.offset > limit + 1e-9).then(|| Remedy::at_most(subject("offset"), length(row.offset), length(limit), copy(&format!("Reduce the offset from {:.3} m to at most {limit:.3} m.", row.offset), &format!("Abstand von {} m auf höchstens {} m verringern.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", row.offset)), semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.3}"))))));
    report.push(assess_covers_with(&format!("en1991.2.derail-offset.{}", row.id), "DIN EN 1991-2", clause(), subject("offset"), copy("Offset of the line load from the track axis", "Abstand der Linienlast von der Gleisachse"), length(limit), length(row.offset), copy(&format!("The line load lies {:.2} m from the track axis; the largest offset is {limit:.2} m (registry multiple of the track gauge).", row.offset), &format!("Die Linienlast liegt {} m von der Gleisachse; der größte Abstand beträgt {} m (Registervielfaches der Spurweite).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", row.offset)), semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.2}")))), annex, remedy, &[], &[Entry::new(&row.id, format!("{base}.offset"), ("Offset from the track axis", "Abstand von der Gleisachse"), row.offset, Zero::Doubtful)]));
}

/// 🚐 The service vehicle of one footbridge (EN 1991-2, 5.6.3): without an assumed axle load (0) no check is emitted and none is assumed, otherwise the assumed axle load covers the registry axle load.
pub fn check_footbridge_service(bridge: &Footbridge, annex: AnnexChoice, report: &mut CheckReport) {
    let base = format!("footbridges[id={}]", bridge.id);
    let subject = |leaf: &str| SubjectRef::new(&bridge.id, &format!("{base}.{leaf}"), copy("Footbridge", "Fußgängerbrücke"));
    let clause = || ClauseId::new("EN 1991-2", "§5.6.3", "5.6.3");
    let assumed = bridge.assumed_service_axle;
    if !(assumed.is_finite() && assumed >= 0.0) {
        invalid(report, annex, format!("en1991.input.footbridges.{}.assumedServiceAxle", bridge.id), "DIN EN 1991-2", clause(), &bridge.id, format!("{base}.assumedServiceAxle"), ("service vehicle axle load (0 = none)", "Dienstfahrzeug-Achslast (0 = keine)"), &assumed.to_string(), vec!["0".into(), "40000".into(), "80000".into()]);
        return;
    }
    if assumed == 0.0 {
        return;
    }
    let required = formulas::footbridge_service_axle_n();
    let remedy = (assumed + 1e-9 < required).then(|| raise(subject("assumedServiceAxle"), QuantityKind::Force, ("service vehicle axle load", "Dienstfahrzeug-Achslast"), "kN", 1000.0, assumed, required));
    report.push(assess_covers(&format!("en1991.2.footbridge-service.{}", bridge.id), "DIN EN 1991-2", clause(), subject("assumedServiceAxle"), copy("Service vehicle axle load Q_sv", "Dienstfahrzeug-Achslast Q_sv"), force(assumed), force(required), copy(&format!("The heavier axle of the service vehicle carries {:.0} kN, the other one half of it; the assumed axle load is {:.1} kN.", required / 1000.0, assumed / 1000.0), &format!("Die schwerere Achse des Dienstfahrzeugs trägt {:.0} kN, die andere die Hälfte; angesetzt sind {} kN.", required / 1000.0, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", assumed / 1000.0)))), annex, remedy));
}
