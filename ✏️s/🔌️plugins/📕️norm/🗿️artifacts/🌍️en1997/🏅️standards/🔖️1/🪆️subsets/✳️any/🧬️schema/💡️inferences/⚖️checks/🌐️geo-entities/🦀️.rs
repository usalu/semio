//! 🌐️ Checks of the snapshot entities that drive the catalogue: ground anchors (ANC-01…04), embedded walls (RW-07, and RW-12 with the groundwater table), pile groups (PILE-06), laboratory series (GI-10…12 and the characteristic lower bound GI-17), the water regime of a layer (HYD-01) and the piping at the foot of an embedded wall (HYD-02, HYD-03 with the finite-difference flow net). Each entity becomes one catalogue case; its results are retargeted to the entity row so the editor selects, highlights and re-evaluates it like any other row.

use super::*;
use crate::stand_ins::{self, standing_on_rows};
use crate::catalogue::{StandIn, evaluate_outcomes, evaluate_standalone, outcomes_to_results, water_unit_weight, Case, Outcome, R};

pub fn case(doc: &En1997Snapshot, id: &str) -> Case {
    Case::new(id, doc.annex).with_s("approach", doc.design_approach.as_str()).with_s("situation", doc.design_situation.as_str()).with_n("gamma_w", water_unit_weight(doc.annex))
}

/// 🎚️ The input a failing catalogue result of one entity is sized on: `check` is `<entry>.<key>` of the result id, `path` the field written, `raise` the direction that lowers the utilisation, `current` its stored value (SI).
pub struct Lever<'a> {
    pub check: &'a str,
    pub path: String,
    pub kind: QuantityKind,
    pub raise: bool,
    pub current: f64,
    pub en: &'a str,
    pub de: &'a str,
}

/// 🩹 Re-addresses the catalogue results of one entity row: a catalogue remedy names no field, so a failing result gains the sizing remedy of its [`Lever`] (first-order, utilisation scales linearly) and, without one, an advisory on the row.
pub fn retarget_levers(mut results: Vec<CheckResult>, collection: &str, id: &str, en: &str, de: &str, levers: &[Lever<'_>]) -> Vec<CheckResult> {
    let subject = SubjectRef::new(id, format!("{collection}[id={id}]"), loc(en, de));
    for result in &mut results {
        result.subject = subject.clone();
        let (sized, entries): (Vec<Remedy>, Vec<Remedy>) = std::mem::take(&mut result.remedies).into_iter().partition(|remedy| remedy.target.path.starts_with("catalogue["));
        let entries = entries.into_iter().map(|remedy| Remedy { target: SubjectRef::new(id, remedy.target.path, loc(en, de)), ..remedy });
        let Some(first) = sized.first() else {
            result.remedies = entries.collect();
            continue;
        };
        let action = first.action.clone();
        let lever = levers.iter().find(|lever| result.id.contains(&format!("{}.", lever.check)) && result.utilization.is_finite() && result.utilization > 1.0);
        result.remedies = vec![match lever {
            Some(lever) => {
                let required = if lever.raise { lever.current * result.utilization } else { lever.current / result.utilization };
                let target = SubjectRef::new(id, lever.path.clone(), loc(lever.en, lever.de));
                let (current, required_quantity) = (Quantity::new(lever.kind, lever.current), Quantity::new(lever.kind, required));
                let action = if lever.raise {
                    loc(&format!("Raise {} to at least {required:.4} (first-order estimate, utilisation scales linearly).", lever.en), &format!("{} auf mindestens {} erhöhen (Näherung erster Ordnung, Ausnutzung linear skaliert).", lever.de, semio_s_plugin_norm_compliance::german_number(format_args!("{required:.4}"))))
                } else {
                    loc(&format!("Lower {} to at most {required:.4} (first-order estimate, utilisation scales linearly).", lever.en), &format!("{} auf höchstens {} verringern (Näherung erster Ordnung, Ausnutzung linear skaliert).", lever.de, semio_s_plugin_norm_compliance::german_number(format_args!("{required:.4}"))))
                };
                if lever.raise { Remedy::at_least(target, current, required_quantity, action) } else { Remedy::at_most(target, current, required_quantity, action) }
            }
            None => Remedy::advisory(subject.clone(), action),
        }];
        result.remedies.extend(entries);
    }
    results
}

/// 🧪️ Whether the friction angle φ′ of a layer follows its derived characteristic basis, so that writing the stated φ′ changes no check.
pub fn phi_is_derived(doc: &En1997Snapshot, layer_id: &str) -> bool {
    use semio_s_artifact_norm_en1997_model::{CharacteristicParameter, ParameterBasis};
    doc.characteristic_bases.iter().any(|b| b.layer_id == layer_id && b.parameter == CharacteristicParameter::FrictionAngle && b.basis == ParameterBasis::Derived)
}

/// 🎚️ The levers of the friction-angle verifications of a laboratory series: the friction angle φ′ of the layer it tests, none while φ′ follows a derived basis.
fn phi_levers_for(doc: &En1997Snapshot, layer: Option<&SoilLayer>) -> Vec<Lever<'static>> {
    layer.filter(|layer| !phi_is_derived(doc, &layer.id)).map_or_else(Vec::new, |layer| {
        ["gi-11.phi_layer", "gi-12.phi_layer", "gi-17.phi_assumed"]
            .into_iter()
            .map(|check| Lever { check, path: format!("layers[id={}].phiPrimeDeg", layer.id), kind: QuantityKind::Dimensionless, raise: false, current: layer.phi_prime_deg, en: "the layer friction angle φ′", de: "den Schichtreibungswinkel φ′" })
            .collect()
    })
}

pub fn retarget(results: Vec<CheckResult>, collection: &str, id: &str, en: &str, de: &str) -> Vec<CheckResult> {
    retarget_levers(results, collection, id, en, de, &[])
}

/// ⚓️ The correlation factor ξ_a an anchor row uses in place of an entry that is 0 or below the registered smallest one.
fn test_factor_stand_in(anchor: &semio_s_artifact_norm_en1997_model::Anchor) -> Option<crate::catalogue::StandIn> {
    let smallest = crate::catalogue::cited("8.anchor.xi-a").0;
    let (value_en, value_de) = (format!("{smallest:.2}, the smallest value of the registry"), format!("{}, dem kleinsten Wert des Registers", semio_s_plugin_norm_compliance::german_number(format_args!("{smallest:.2}"))));
    if anchor.test_factor <= 0.0 {
        return Some(stand_ins::missing_entry(id_path("anchors", &anchor.id, "testFactor"), ("correlation factor ξ_a of the suitability tests", "Streuungsfaktor ξ_a der Eignungsprüfungen"), (&value_en, &value_de), ("the most favourable value, unverified", "der günstigste Wert, nicht bestätigt")));
    }
    (anchor.test_factor < smallest).then(|| stand_ins::shown(("a correlation factor ξ_a of at least the registered one", "ein Streuungsfaktor ξ_a, der mindestens den Registerwert erreicht"), (&value_en, &value_de), ("the smaller entry is not used", "die kleinere Eingabe wird nicht verwendet")))
}

/// 🕳️ Marks the comparisons `keys` (every comparison when empty) as resting on an entry the document cannot check: kept, they are an unverified basis with `note`; exceeded, they still fail.
fn rest_on_entry(outcomes: &mut [Outcome], keys: &[&str], note: &LocalizedCopy) {
    for outcome in outcomes.iter_mut().filter(|outcome| keys.is_empty() || keys.contains(&outcome.key.as_str())) {
        outcome.unchecked = Some(note.clone());
    }
}

fn evaluate(entry: &str, case: &Case, extend: impl FnOnce(&mut Vec<Outcome>)) -> Vec<CheckResult> {
    let mut outcomes: R = evaluate_standalone(entry, case);
    if let Ok(list) = outcomes.as_mut() {
        extend(list);
    }
    outcomes_to_results(entry, case, outcomes)
}

fn link_check(doc: &En1997Snapshot, collection: &str, id: &str, en: &str, de: &str, target: &str, field: &str, options: Vec<String>) -> CheckResult {
    let subject = SubjectRef::new(id, format!("{collection}[id={id}].{field}"), loc(en, de));
    let ok = options.iter().any(|option| option == target);
    let (name_en, name_de) = semio_s_artifact_norm_en1997_model::field_labels::named(&format!("{collection}[].{field}"));
    let mut check = CheckResult::assess(format!("en1997.link.{collection}.{field}.{id}"), "DIN EN 1997-1", ClauseId::new("EN 1997-1", "2", "2.4.3"), subject.clone(), loc(&format!("{en}: {name_en}"), &format!("{de}: {name_de}")))
        .annex(doc.annex)
        .explanation(loc(&format!("{name_en} = '{target}' must name an existing row."), &format!("{name_de} = '{target}' muss eine vorhandene Zeile benennen.")));
    check = if ok {
        check.status(CheckStatus::Pass)
    } else {
        check.status(CheckStatus::Fail).remedy(Remedy::one_of(subject, options, loc(&format!("Choose an existing row: {name_en}."), &format!("Eine vorhandene Zeile wählen: {name_de}."))))
    };
    check.build()
}

pub fn check_anchors(doc: &En1997Snapshot, report: &mut CheckReport, scope: Scope<'_>) {
    for (_, anchor) in doc.anchors.iter().enumerate().filter(|(index, _)| scope.admits("anchors", *index)) {
        let (en, de) = (format!("Anchor {}", anchor.id), format!("Anker {}", anchor.id));
        report.push(link_check(doc, "anchors", &anchor.id, &en, &de, &anchor.wall_id, "wallId", doc.embedded_walls.iter().map(|w| w.id.clone()).collect()));
        let owner = missing_inputs::Owner { collection: "anchors", id: &anchor.id, en: en.clone(), de: de.clone(), annex: doc.annex };
        if anchor.design_force <= 0.0 {
            report.extend([("ANC-01", "pullout"), ("ANC-02", "pullout"), ("ANC-03", "a_d"), ("ANC-04", "tendon")].into_iter().filter_map(|(entry, key)| owner.missing(owner.catalogued(entry, key), CheckStatus::UnverifiedBasis, &[owner.need("designForce", "design anchor force A_d", "Bemessungsankerkraft A_d", false)])));
            continue;
        }
        let force_entered = loc(
            "The design anchor force is entered and not checked: the anchor spacing to compare it with the support force of the wall is not entered.",
            "Die Bemessungsankerkraft ist eingegeben und nicht geprüft: Der Ankerabstand für den Vergleich mit der Stützkraft der Wand ist nicht eingegeben.",
        );
        let force_keys = |key: &'static str| if anchor.spacing.is_some_and(|spacing| spacing > 0.0) { "" } else { key };
        let mut suitability = case(doc, &anchor.id).with_n("xi_a", anchor.test_factor).with_n("a_d", anchor.design_force);
        for (k, test) in anchor.tests.iter().enumerate() {
            suitability = suitability.with_n(&format!("ra{}", k + 1), test.pull_out_resistance);
        }
        report.extend(retarget_levers(evaluate("ANC-01", &suitability, |outcomes| {
            rest_on_entry(outcomes, &[force_keys("pullout")], &force_entered);
            outcomes.iter_mut().for_each(|row| row.stand_ins.extend(test_factor_stand_in(anchor)));
        }), "anchors", &anchor.id, &en, &de, &[Lever { check: "anc-01.pullout", path: format!("anchors[id={}].designForce", anchor.id), kind: QuantityKind::Force, raise: false, current: anchor.design_force, en: "the design force", de: "die Bemessungskraft" }]));
        let pullout = owner.catalogued("ANC-02", "pullout");
        if anchor.bond_stress == 0.0 && !anchor.tests.is_empty() {
            report.push(owner.none(pullout, "No bond stress is entered: the suitability tests verify the pull-out resistance (ANC-01).", "Keine Verbundspannung eingegeben: Die Eignungsprüfungen weisen den Herausziehwiderstand nach (ANC-01)."));
        } else if let Some(open) = owner.missing(pullout, CheckStatus::UnverifiedBasis, &[
            owner.need("bondStress", "bond stress τ_f", "Verbundspannung τ_f", anchor.bond_stress > 0.0),
            owner.need("fixedLength", "fixed length L_f", "Verpresslänge L_f", anchor.fixed_length > 0.0),
            owner.need("fixedDiameter", "fixed diameter D", "Verpresskörperdurchmesser D", anchor.fixed_diameter > 0.0),
        ]) {
            report.push(open);
        } else {
            let empirical = case(doc, &anchor.id).with_n("d", anchor.fixed_diameter).with_n("l_f", anchor.fixed_length).with_n("tau_f", anchor.bond_stress).with_n("a_d", anchor.design_force);
            report.extend(retarget_levers(evaluate("ANC-02", &empirical, |outcomes| rest_on_entry(outcomes, &[force_keys("pullout")], &force_entered)), "anchors", &anchor.id, &en, &de, &[Lever { check: "anc-02.pullout", path: format!("anchors[id={}].fixedLength", anchor.id), kind: QuantityKind::Length, raise: true, current: anchor.fixed_length, en: "the fixed length", de: "die Verpresslänge" }]));
        }
        let theta = anchor.inclination_deg;
        let horizontal = anchor.design_force * theta.to_radians().cos();
        let force = case(doc, &anchor.id).with_n("e_h_d", horizontal).with_n("theta_deg", theta).with_n("a_k", horizontal / theta.to_radians().cos());
        report.extend(retarget(evaluate("ANC-03", &force, |outcomes| {
            standing_on_rows(outcomes, &["proof", "lock_off"], &[stand_ins::shown(("characteristic anchor force A_k", "charakteristische Ankerkraft A_k"), ("the design anchor force A_d", "der Bemessungsankerkraft A_d"), ("not below A_k, so the test loads are not too small; own assumption", "nicht kleiner als A_k, daher sind die Prüflasten nicht zu klein; eigene Annahme"))]);
            let anchored = anchor.spacing.is_some_and(|spacing| spacing > 0.0 && anchored_wall_rows(doc, anchor, spacing, outcomes));
            if !anchored {
                let gap = StandIn {
                    note: loc("", ""),
                    open: Some(loc(
                        &format!("The result is not verified, because this entry is missing or its wall gives no support force: horizontal anchor spacing ({}). Without it the design force is not compared with the wall and the lower slip plane (Kranz) is not checked.", anchor.id),
                        &format!("Das Ergebnis ist nicht nachgewiesen, weil diese Eingabe fehlt oder die Wand keine Stützkraft ergibt: horizontaler Ankerabstand ({}). Ohne ihn wird die Bemessungskraft nicht mit der Wand verglichen, und die tiefe Gleitfuge (Kranz) ist nicht geprüft.", anchor.id),
                    )),
                    entry: anchor.spacing.is_none().then(|| (format!("anchors[id={}]", anchor.id), loc("horizontal anchor spacing", "horizontaler Ankerabstand"))),
                };
                standing_on_rows(outcomes, &["a_d"], &[gap]);
            }
        }), "anchors", &anchor.id, &en, &de));
        let tendon = case(doc, &anchor.id).with_n("a_d", anchor.design_force).with_n("p_t_k", anchor.tendon_yield_force).with_n("l_min", anchor.min_free_length).with_n("l_free", anchor.free_length).with_s("tendon", anchor.tendon.as_str());
        report.extend(retarget_levers(evaluate("ANC-04", &tendon, |outcomes| {
            rest_on_entry(outcomes, &[force_keys("tendon")], &force_entered);
            standing_on_rows(outcomes, &["tendon"], &[stand_ins::shown(("partial factor of the tendon γ_s", "Teilsicherheitsbeiwert des Zugglieds γ_s"), ("the cited registry value", "dem angegebenen Registerwert"), ("source and status are those of the cited row", "Quelle und Status siehe angegebene Zeile"))]);
            if anchor.min_free_length <= 0.0 {
                standing_on_rows(outcomes, &["free_length"], &[stand_ins::shown(("minimum free length", "Mindestfreispiellänge"), ("the cited registry value of the tendon type", "dem angegebenen Registerwert der Zugliedart"), ("source and status are those of the cited row", "Quelle und Status siehe angegebene Zeile"))]);
            }
        }), "anchors", &anchor.id, &en, &de, &[Lever { check: "anc-04.tendon", path: format!("anchors[id={}].tendonYieldForce", anchor.id), kind: QuantityKind::Force, raise: true, current: anchor.tendon_yield_force, en: "the tendon yield force", de: "die Zuggliedstreckgrenzkraft" }, Lever { check: "anc-04.free_length", path: format!("anchors[id={}].freeLength", anchor.id), kind: QuantityKind::Length, raise: true, current: anchor.free_length, en: "the free length", de: "die freie Länge" }]));
    }
}

/// 🧱️ The input of RW-07 for one embedded wall.
fn wall_case(doc: &En1997Snapshot, wall: &semio_s_artifact_norm_en1997_model::EmbeddedWall) -> Case {
    let mut c = case(doc, &wall.id)
        .with_n("h", wall.retained_height)
        .with_n("gamma", wall.backfill_gamma)
        .with_n("phi_deg", wall.phi_deg)
        .with_n("delta_a_deg", wall.delta_active_deg)
        .with_n("delta_p_deg", wall.delta_passive_deg)
        .with_n("q", wall.surcharge)
        .with_s("kind", if wall.kind == semio_s_artifact_norm_en1997_model::EmbeddedWallKind::Cantilever { "cantilever" } else { "free_earth" });
    if wall.kind != semio_s_artifact_norm_en1997_model::EmbeddedWallKind::Cantilever {
        c = c.with_n("prop_depth", wall.prop_depth);
    }
    if wall.undrained_strength > 0.0 {
        c = c.with_n("cu_k", wall.undrained_strength).with_n("nc", 5.14);
    }
    c
}

/// ⚓️ Support force of the wall per metre: the larger one of the wall in dry ground (RW-07) and with the groundwater of the document (RW-12); `None` for a wall without prop or without equilibrium.
fn support_force(doc: &En1997Snapshot, wall: &semio_s_artifact_norm_en1997_model::EmbeddedWall) -> Option<f64> {
    let dry = wall_case(doc, wall);
    let force = |entry: &str, input: &Case| evaluate_outcomes(entry, input).ok().and_then(|rows| rows.into_iter().find(|row| row.key == "prop_force")).map(|row| row.capacity);
    let wet = (doc.groundwater_level < wall.retained_height + wall.embedment).then(|| layer_at(&doc.layers, wall.retained_height + 0.5 * wall.embedment)).flatten().and_then(|_| force("RW-12", &with_groundwater(doc, wall, &dry)));
    force("RW-07", &dry).into_iter().chain(wet).reduce(f64::max)
}

/// 💧️ The input of RW-12: `input` with the groundwater of the document. The method knows one unit weight γ′ in the water; the smallest one between the groundwater and the foot gives the largest embedment and support force, because it takes more from the passive side than from the active one. What heavier layers above the excavation level weigh more joins the surcharge.
fn with_groundwater(doc: &En1997Snapshot, wall: &semio_s_artifact_norm_en1997_model::EmbeddedWall, input: &Case) -> Case {
    let (level, foot) = (doc.groundwater_level.max(0.0), wall.retained_height + wall.embedment);
    let lightest = lightest_layer(&doc.layers, level, foot).map_or(0.0, |layer| layer.gamma_prime);
    let heavier: f64 = doc.layers.iter().map(|layer| (layer.gamma_prime - lightest).max(0.0) * (layer.depth_bottom.min(wall.retained_height) - layer.depth_top.max(level)).max(0.0)).sum();
    input.clone().with_s("water_table", "level").with_n("gamma_sat", lightest + water_unit_weight(doc.annex)).with_n("q", wall.surcharge + heavier).with_n("z_w", level).with_n("z_wf", wall.retained_height.max(doc.groundwater_level)).with_n("t_provided", wall.embedment)
}

/// ⚓️ The rows an anchor spacing makes possible: the support force of the wall on one anchor against its design force, and the lower slip plane after Kranz from the middle of the fixed length to the foot of the wall, per metre of wall.
fn anchored_wall_rows(doc: &En1997Snapshot, anchor: &semio_s_artifact_norm_en1997_model::Anchor, spacing: f64, outcomes: &mut Vec<Outcome>) -> bool {
    let Some(wall) = doc.embedded_walls.iter().find(|wall| wall.id == anchor.wall_id) else { return false };
    let Some(support) = support_force(doc, wall) else { return false };
    let theta = anchor.inclination_deg.to_radians();
    outcomes.insert(0, Outcome::force("support_force", "Support force of the wall per anchor vs entered design force", "Stützkraft der Wand je Anker gegen eingegebene Bemessungskraft", support * spacing / theta.cos(), anchor.design_force));
    let reach = anchor.free_length + 0.5 * anchor.fixed_length;
    let (foot, middle) = (wall.retained_height + wall.embedment, anchor.head_depth + reach * theta.sin());
    let kah = crate::catalogue::walls_and_anchors::horizontal_coefficients(wall.phi_deg, wall.delta_active_deg, wall.delta_passive_deg).0;
    let earth = |depth: f64| kah * (0.5 * wall.backfill_gamma * depth * depth + wall.surcharge * depth);
    let plane = case(doc, &anchor.id)
        .with_n("e_h_d", anchor.design_force * theta.cos() / spacing)
        .with_n("theta_deg", anchor.inclination_deg)
        .with_n("a_k", anchor.design_force / spacing)
        .with_n("t_w", foot)
        .with_n("z_m", middle)
        .with_n("x_m", reach * theta.cos())
        .with_n("e1", earth(foot))
        .with_n("e2", earth(middle))
        .with_n("gamma", wall.backfill_gamma)
        .with_n("phi_deg", wall.phi_deg)
        .with_n("q", wall.surcharge);
    let unread = stand_ins::method_gap(("the rule of Kranz for the lower slip plane has not been read in a standard yet", "die Regel von Kranz für die tiefe Gleitfuge noch in keiner Norm nachgelesen ist"));
    match evaluate_outcomes("ANC-03", &plane) {
        Ok(rows) => outcomes.extend(rows.into_iter().filter(|row| matches!(row.key.as_str(), "kranz" | "a_kranz")).map(|mut row| {
            row.stand_ins.push(unread.clone());
            row
        })),
        Err(_) => standing_on_rows(outcomes, &["a_d"], &[stand_ins::method_gap(("the lower slip plane of the anchor (Kranz) is not checked: the geometry gives no equilibrium", "die tiefe Gleitfuge des Ankers (Kranz) nicht geprüft ist: Die Geometrie ergibt kein Gleichgewicht"))]),
    }
    true
}

pub fn check_embedded_walls(doc: &En1997Snapshot, report: &mut CheckReport, scope: Scope<'_>) {
    for (_, wall) in doc.embedded_walls.iter().enumerate().filter(|(index, _)| scope.admits("embeddedWalls", *index)) {
        let (en, de) = (format!("Embedded wall {}", wall.id), format!("Eingebettete Wand {}", wall.id));
        let c = wall_case(doc, wall);
        if wall.embedment > 1e-6 && wall.phi_deg > 0.0 {
            entity_catalogue_cases::embedded_passive_catalogue(doc, wall, report);
        }
        let provided = wall.embedment;
        let soil_entered = loc(
            "The soil values of the wall (γ, φ′, wall friction, c_u) are entered and not checked: the document does not name the soil layers they stand for.",
            "Die Bodenkennwerte der Wand (γ, φ′, Wandreibung, c_u) sind eingegeben und nicht geprüft: Das Dokument nennt die zugehörigen Bodenschichten nicht.",
        );
        report.extend(retarget_levers(
            evaluate("RW-07", &c, |outcomes| {
                if let Some(required) = outcomes.iter().find(|o| o.key == "t_design").map(|o| o.capacity) {
                    outcomes.insert(0, Outcome::length("embedment", "Required embedment t vs provided", "Erforderliche Einbindetiefe t gegen vorhandene", required, provided));
                }
                rest_on_entry(outcomes, &[], &soil_entered);
                standing_on_rows(outcomes, &["basal_heave"], &[stand_ins::shown(("bearing factor N_c of the basal heave", "Tragfähigkeitsbeiwert N_c der Sohlhebung"), ("5.14 = π + 2", "5,14 = π + 2"), ("EN 1997-1 Annex D.3 for a strip in plan, lowest value for a level base, unverified", "EN 1997-1 Anhang D.3 für den Streifen, kleinster Wert für eine ebene Sohle, nicht bestätigt"))]);
            }),
            "embeddedWalls",
            &wall.id,
            &en,
            &de,
            &[Lever { check: "rw-07.embedment", path: format!("embeddedWalls[id={}].embedment", wall.id), kind: QuantityKind::Length, raise: true, current: provided, en: "the embedment", de: "die Einbindetiefe" }],
        ));
        if wall.embedment > 1e-6 && doc.groundwater_level < wall.retained_height + wall.embedment {
            let owner = missing_inputs::Owner { collection: "embeddedWalls", id: &wall.id, en: en.clone(), de: de.clone(), annex: doc.annex };
            report.extend(missing_inputs::ground_gap(doc, &owner, wall.retained_height + 0.5 * wall.embedment));
            if !doc.layers.is_empty() {
                let wet = with_groundwater(doc, wall, &c);
                report.extend(retarget_levers(evaluate("RW-12", &wet, |outcomes| {
                    rest_on_entry(outcomes, &[], &soil_entered);
                    standing_on_rows(outcomes, &["embedment"], &[stand_ins::shown(("water level in front of the wall", "Wasserspiegel vor der Wand"), ("the dredge level, or the groundwater where that is lower", "der Baugrubensohle oder dem tieferen Grundwasserspiegel"), ("cautious, the lowest level the water can have", "vorsichtig, der tiefste mögliche Wasserstand")), stand_ins::shown(("unit weight γ′ of the soil in the water", "Wichte γ′ des Bodens im Wasser"), ("the smallest one of the layers down to the foot", "der kleinsten der Schichten bis zum Fuß"), ("cautious, it gives the largest embedment", "vorsichtig, sie ergibt die größte Einbindetiefe"))]);
                }), "embeddedWalls", &wall.id, &en, &de, &[Lever { check: "rw-12.embedment", path: format!("embeddedWalls[id={}].embedment", wall.id), kind: QuantityKind::Length, raise: true, current: wall.embedment, en: "the embedment", de: "die Einbindetiefe" }]));
            }
        }
        let head = wall.retained_height - doc.groundwater_level;
        if head > 1e-6 && wall.embedment > 1e-6 {
            if let Some(layer) = layer_at(&doc.layers, wall.retained_height + 0.5 * wall.embedment) {
                let lightest = lightest_layer(&doc.layers, wall.retained_height, wall.retained_height + wall.embedment).unwrap_or(layer);
                let piping = case(doc, &wall.id).with_n("delta_h", head).with_n("gamma_prime", lightest.gamma_prime).with_n("d_embed", wall.embedment);
                report.extend(retarget(evaluate("HYD-02", &piping, |_| {}), "embeddedWalls", &wall.id, &en, &de));
                let (known, assumed) = (ground_derivation::reached_depth(doc) - wall.retained_height, 2.0 * wall.embedment);
                let flow = piping.clone().with_n("t_layer", known.max(assumed)).with_n("cells", 8.0);
                let mut flow_values = vec![stand_ins::shown(("mesh of the flow net", "Netz des Strömungsnetzes"), ("8 cells over the embedment", "8 Zellen über die Einbindetiefe"), ("numerical setting of this program", "numerische Einstellung dieses Programms"))];
                if known < assumed {
                    flow_values.push(stand_ins::missing_entry("layers".into(), ("ground down to twice the embedment below the dredge level, as soil layers or soundings", "Baugrund bis zur doppelten Einbindetiefe unter der Baugrubensohle, als Schichten oder Erkundungen"), (&format!("a permeable layer of {assumed:.2} m"), &format!("einer durchlässigen Schicht von {} m", semio_s_plugin_norm_compliance::german_number(format_args!("{assumed:.2}")))), ("own assumption without a source", "eigene Annahme ohne Quelle")));
                }
                report.extend(retarget(evaluate("HYD-03", &flow, |outcomes| outcomes.iter_mut().for_each(|row| row.stand_ins.extend_from_slice(&flow_values))), "embeddedWalls", &wall.id, &en, &de));
                entity_catalogue_cases::drawdown_catalogue(doc, wall, head, report);
            }
        }
    }
}

pub fn check_pile_groups(doc: &En1997Snapshot, report: &mut CheckReport, scope: Scope<'_>) {
    for (_, group) in doc.pile_groups.iter().enumerate().filter(|(index, _)| scope.admits("pileGroups", *index)) {
        let (en, de) = (format!("Pile group {}", group.id), format!("Pfahlgruppe {}", group.id));
        report.push(link_check(doc, "pileGroups", &group.id, &en, &de, &group.pile_id, "pileId", doc.piles.iter().map(|p| p.id.clone()).collect()));
        let mut c = case(doc, &group.id)
            .with_n("m", f64::from(group.rows))
            .with_n("n", f64::from(group.columns))
            .with_n("s", group.spacing)
            .with_n("sx", group.spacing)
            .with_n("sy", group.spacing)
            .with_n("v", group.cap_vertical)
            .with_n("mx", group.cap_moment_x)
            .with_n("my", group.cap_moment_y)
            .with_n("r_c_d", group.single_resistance);
        if let Some(pile) = doc.piles.iter().find(|p| p.id == group.pile_id) {
            let d = pile.diameter;
            c = c
                .with_n("d", d)
                .with_n("block_b", (f64::from(group.columns) - 1.0) * group.spacing + d)
                .with_n("block_l", (f64::from(group.rows) - 1.0) * group.spacing + d)
                .with_n("cu_h_sum", group.shaft_cohesion_sum)
                .with_n("cu_b", group.base_cohesion)
                .with_n("nc", group.block_bearing_factor.unwrap_or(9.0));
        }
        let computed = doc.piles.iter().find(|p| p.id == group.pile_id).map(|pile| (pile, single_pile_resistance(doc, pile)));
        let entered_governs = computed.is_none_or(|(_, resistance)| group.single_resistance <= resistance);
        let lever = Lever { check: "pile-06.max_pile", path: format!("pileGroups[id={}].singleResistance", group.id), kind: QuantityKind::Force, raise: true, current: group.single_resistance, en: "the single pile resistance", de: "den Einzelpfahlwiderstand" };
        let n_min = evaluate_outcomes("PILE-06", &c).ok().and_then(|outcomes| outcomes.into_iter().find(|o| o.key == "n_min").map(|o| o.capacity)).unwrap_or(0.0);
        let cohesion_entered = loc(
            "The cohesion values of the pile group are entered and not checked: the document does not name the soil layers along the block.",
            "Die Kohäsionswerte der Pfahlgruppe sind eingegeben und nicht geprüft: Das Dokument nennt die Bodenschichten entlang des Blocks nicht.",
        );
        let cap_loaded = group.cap_vertical != 0.0;
        let results = evaluate("PILE-06", &c, |outcomes| {
            rest_on_entry(outcomes, &["block"], &cohesion_entered);
            if group.block_bearing_factor.is_none() {
                standing_on_rows(outcomes, &["block", "r_block_d"], &[stand_ins::missing_entry(format!("pileGroups[id={}]", group.id), ("bearing factor N_c of the block base", "Tragfähigkeitsbeiwert N_c der Blocksohle"), ("9.0", "9,0"), ("own assumption, source not yet found, favourable for a shallow block", "eigene Annahme, Quelle noch nicht gefunden, günstig für einen flachen Block"))]);
            }
            for (outcome, (pile, resistance)) in outcomes.iter_mut().filter(|outcome| outcome.key == "max_pile").zip(computed) {
                outcome.capacity = outcome.capacity.min(resistance);
                let steps = |name: &str| format!("{name}: N = {:.0} kN, R_c,d = min({:.0} kN [{}], {:.0} kN [{}]) = {:.0} kN", outcome.demand / 1000.0, group.single_resistance / 1000.0, group.id, resistance / 1000.0, pile.id, outcome.capacity / 1000.0);
                outcome.steps = loc(&steps(&outcome.en), &steps(&outcome.de));
            }
            outcomes.retain(|outcome| cap_loaded || outcome.key != "max_pile" || !semio_s_plugin_norm_compliance::within_limit(outcome.utilization()));
        });
        let owner = missing_inputs::Owner { collection: "pileGroups", id: &group.id, en: en.clone(), de: de.clone(), annex: doc.annex };
        for key in ["max_pile", "block"] {
            let load = owner.need("capVertical", "vertical load V_d on the pile cap", "Vertikallast V_d auf der Pfahlkopfplatte", cap_loaded || results.iter().any(|row| row.id.starts_with(&format!("en1997.pile-06.{key}."))));
            report.extend(owner.missing(owner.catalogued("PILE-06", key), CheckStatus::UnverifiedBasis, &[load]));
        }
        report.extend(retarget_levers(results, "pileGroups", &group.id, &en, &de, if entered_governs { std::slice::from_ref(&lever) } else { &[] }));
        if let Some(pile) = doc.piles.iter().find(|p| p.id == group.pile_id).filter(|_| n_min < 0.0) {
            report.push(group_tension_check(doc, group, pile, -n_min, &en, &de));
        }
    }
}

/// 🪵️ Design compression resistance R_c,d [N] of one pile, computed from its profiles and unit resistances in the design situation of the document; the resistance entered on a group never exceeds it.
pub fn single_pile_resistance(doc: &En1997Snapshot, pile: &semio_s_artifact_norm_en1997_model::Pile) -> f64 {
    let approach = parse_design_approach(doc.design_approach.as_str());
    let p = resolve_params(approach, doc.annex, doc.design_situation.as_str());
    pile_design_resistance(pile, approach, &p).r_c_d / f64::from(pile.count.max(1))
}

/// 🪝️ The pile of a group that the cap moments lift: its design tension against the shaft resistance in tension of the referenced pile (EN 1997-1 7.6.3).
fn group_tension_check(doc: &En1997Snapshot, group: &semio_s_artifact_norm_en1997_model::PileGroup, pile: &semio_s_artifact_norm_en1997_model::Pile, tension: f64, en: &str, de: &str) -> CheckResult {
    let approach = parse_design_approach(doc.design_approach.as_str());
    let p = resolve_params(approach, doc.annex, doc.design_situation.as_str());
    let (state, xi_ids) = semio_s_plugin_norm_compliance::record_ndp_reads(|| pile_design_resistance(pile, approach, &p));
    let resistance = (state.r_s_k / p.gamma_st).max(1.0);
    let mut check = CheckResult::assess(
        format!("en1997.pile-06.tension.{}", group.id),
        "EN 1997-1",
        ClauseId::new("EN 1997-1", "7", "7.6.3"),
        subject_entity(&group.id, &id_path("pileGroups", &group.id, "spacing"), en, de),
        loc("Tension of the lifted pile of the group", "Zug des abgehobenen Pfahls der Gruppe"),
    )
    .utilization(Quantity::new(QuantityKind::Force, tension), Quantity::new(QuantityKind::Force, resistance))
    .annex(doc.annex)
    .explanation(loc(
        &format!("The cap moments lift a pile: T_d={:.0} kN vs R_t,d={:.0} kN of pile {}.", tension / 1000.0, resistance / 1000.0, pile.id),
        &format!("Die Kopfmomente heben einen Pfahl ab: T_d={:.0} kN gegen R_t,d={:.0} kN des Pfahls {}.", tension / 1000.0, resistance / 1000.0, pile.id),
    ));
    if tension > resistance {
        check = check.remedy(Remedy::at_least(
            subject_entity(&group.id, &id_path("pileGroups", &group.id, "spacing"), en, de),
            Quantity::length_m(group.spacing),
            Quantity::length_m(group.spacing * tension / resistance),
            loc("Widen the pile spacing to lower the tension from the cap moments.", "Pfahlabstand vergrößern, um den Zug aus den Kopfmomenten zu senken."),
        ));
    }
    check.ndps(&factor_ndp_ids(doc.annex)).ndps(&xi_ids).build()
}

/// 🕳️ Why a strength below the regression line of its laboratory series is not verified.
const MEAN_REASON: (&str, &str) = (
    "the regression gives the mean strength of the series, and a characteristic value has to lie on the safe side of it by an amount this comparison does not check",
    "die Regression die mittlere Festigkeit der Reihe liefert und ein charakteristischer Wert um ein Maß auf der sicheren Seite davon liegen muss, das dieser Vergleich nicht prüft",
);

pub fn check_lab_tests(doc: &En1997Snapshot, report: &mut CheckReport, scope: Scope<'_>) {
    for (_, test) in doc.lab_tests.iter().enumerate().filter(|(index, _)| scope.admits("labTests", *index)) {
        let (en, de) = (format!("Laboratory test {}", test.id), format!("Laborversuch {}", test.id));
        report.push(link_check(doc, "labTests", &test.id, &en, &de, &test.layer_id, "layerId", doc.layers.iter().map(|l| l.id.clone()).collect()));
        let layer = doc.layers.iter().find(|l| l.id == test.layer_id);
        let phi_levers = phi_levers_for(doc, layer);
        let mut c = case(doc, &test.id);
        let (entry, x_key, y_key) = match test.kind {
            semio_s_artifact_norm_en1997_model::LabTestKind::Triaxial => ("GI-11", "p", "q"),
            semio_s_artifact_norm_en1997_model::LabTestKind::Oedometer => ("GI-10", "", ""),
            _ => ("GI-12", "sigma", "tau"),
        };
        if entry == "GI-10" {
            let (h, t90) = (test.drainage_height, test.consolidation_time);
            let _ = semio_s_plugin_norm_compliance::drain_ndp_reads();
            if h == 0.0 && t90 == 0.0 {
                let owner = missing_inputs::Owner { collection: "labTests", id: &test.id, en: en.clone(), de: de.clone(), annex: doc.annex };
                report.push(owner.none(owner.catalogued("GI-10", "cv"), "No time-settlement reading: no coefficient of consolidation to determine.", "Keine Zeit-Setzungs-Ablesung: kein Konsolidierungsbeiwert zu ermitteln."));
                if let Some(layer) = layer {
                    entity_catalogue_cases::lab_settlement_catalogue(doc, test, layer, report);
                }
                continue;
            }
            let outcomes: R = if h > 0.0 && t90 > 0.0 {
                Ok(vec![
                    Outcome::number("e0", "Initial void ratio e₀", "Anfangsporenzahl e₀", test.void_ratio),
                    Outcome::pascal("sigma1", "Preload stress σ₁", "Vorbelastung σ₁", test.preload_stress),
                    Outcome::number("cv", "Coefficient of consolidation c_v = T90·H²/t90", "Konsolidierungsbeiwert c_v = T90·H²/t90", crate::catalogue::settlement::t90_factor() * h * h / t90),
                ])
            } else {
                Err(semio_s_plugin_norm_compliance::Refusal::new("input.out-of-range", &["h_dr", "t90"], "Both must be greater than 0: {label}", "Beide müssen größer als 0 sein: {label}"))
            };
            report.extend(retarget(outcomes_to_results("GI-10", &c, outcomes), "labTests", &test.id, &en, &de));
            if let Some(layer) = layer {
                entity_catalogue_cases::lab_settlement_catalogue(doc, test, layer, report);
            }
            continue;
        }
        for (k, point) in test.points.iter().enumerate() {
            c = c.with_n(&format!("{x_key}{}", k + 1), point.normal_stress).with_n(&format!("{y_key}{}", k + 1), point.shear_stress);
        }
        let layer_values = layer.map(|l| (l.phi_prime_deg, l.cohesion_effective));
        let mut series = case(doc, &test.id).with_s("kind", if entry == "GI-11" { "triaxial" } else { "shear" });
        for (k, point) in test.points.iter().enumerate() {
            series = series.with_n(&format!("{x_key}{}", k + 1), point.normal_stress).with_n(&format!("{y_key}{}", k + 1), point.shear_stress);
        }
        if let Some((layer_phi, layer_c)) = layer_values {
            series = series.with_n("phi_assumed_deg", layer_phi).with_n("c_assumed", layer_c);
        }
        let readings: Vec<missing_inputs::Need> = test.points.iter().flat_map(|point| [("normalStress", "normal stress of the test point", "Normalspannung des Versuchspunkts", point.normal_stress), ("shearStress", "shear stress of the test point", "Schubspannung des Versuchspunkts", point.shear_stress)].map(|(field, en, de, value)| missing_inputs::Need { path: format!("labTests[id={}].points[id={}].{field}", test.id, point.id), en, de, given: value != 0.0 })).collect();
        let idle: Vec<LocalizedCopy> = readings.iter().filter(|need| !need.given).map(missing_inputs::Need::named).chain(layer.map(missing_inputs::layer_strength).filter(|strength| !strength.given).map(|strength| strength.named())).collect();
        let listed = |text: fn(&LocalizedCopy) -> &str| idle.iter().map(text).collect::<Vec<_>>().join(", ");
        let point_open = loc(
            &format!("The comparison rests on an entry of 0 ({}), so the strength of the series is not verified: enter the value or remove the point.", listed(|name| &name.en)),
            &format!("Der Vergleich beruht auf einer Eingabe von 0 ({}), daher ist die Festigkeit der Reihe nicht nachgewiesen: Wert eingeben oder Punkt entfernen.", listed(|name| &name.de)),
        );
        let rest_on_points = |outcomes: &mut Vec<Outcome>, keys: &[&str]| {
            if !idle.is_empty() {
                rest_on_entry(outcomes, keys, &point_open);
            }
        };
        let owner = missing_inputs::Owner { collection: "labTests", id: &test.id, en: en.clone(), de: de.clone(), annex: doc.annex };
        let unread = evaluate_outcomes("GI-17", &series).is_err().then(|| owner.missing(owner.catalogued("GI-17", "phi_assumed"), CheckStatus::UnverifiedBasis, &readings)).flatten();
        report.extend(match unread {
            Some(open) => vec![open],
            None => retarget_levers(evaluate("GI-17", &series, |outcomes| rest_on_points(outcomes, &["phi_assumed", "c_assumed"])), "labTests", &test.id, &en, &de, &phi_levers),
        });
        report.extend(retarget_levers(
            evaluate(entry, &c, |outcomes| {
                let lab = |key: &str| outcomes.iter().find(|o| o.key == key).map(|o| o.capacity);
                if let (Some((layer_phi, layer_c)), Some(lab_phi), Some(lab_c)) = (layer_values, lab("phi_deg"), lab("c")) {
                    outcomes.insert(0, Outcome::ratio("c_layer", "Layer c′ vs laboratory c′", "Schicht-c′ gegen Labor-c′", layer_c, lab_c.max(0.0)).unsourced(MEAN_REASON.0, MEAN_REASON.1));
                    outcomes.insert(0, Outcome::ratio("phi_layer", "Layer φ′ vs laboratory φ′", "Schicht-φ′ gegen Labor-φ′", layer_phi.max(0.0), lab_phi).unsourced(MEAN_REASON.0, MEAN_REASON.1));
                }
                rest_on_points(outcomes, &["phi_layer", "c_layer"]);
            }),
            "labTests",
            &test.id,
            &en,
            &de,
            &phi_levers,
        ));
    }
}

pub fn check_layer_waters(doc: &En1997Snapshot, report: &mut CheckReport, scope: Scope<'_>) {
    for (_, water) in doc.layer_waters.iter().enumerate().filter(|(index, _)| scope.admits("layerWaters", *index)) {
        let (en, de) = (format!("Layer water {}", water.id), format!("Schichtwasser {}", water.id));
        report.push(link_check(doc, "layerWaters", &water.id, &en, &de, &water.layer_id, "layerId", doc.layers.iter().map(|l| l.id.clone()).collect()));
        let Some(layer) = doc.layers.iter().find(|l| l.id == water.layer_id) else { continue };
        entity_catalogue_cases::well_catalogue(doc, water, layer, report);
        if water.head_difference == 0.0 {
            let owner = missing_inputs::Owner { collection: "layerWaters", id: &water.id, en: en.clone(), de: de.clone(), annex: doc.annex };
            report.extend(owner.zero_or_forgotten(owner.catalogued("HYD-01", "heave"), &[owner.need("headDifference", "head difference Δh", "Potentialdifferenz Δh", false)]));
            continue;
        }
        let c = case(doc, &water.id).with_n("delta_h", water.head_difference).with_n("l_flow", water.flow_length).with_n("gamma_prime", layer.gamma_prime);
        let mid = 0.5 * (layer.depth_top + layer.depth_bottom);
        let pore = water_unit_weight(doc.annex) * (mid - water.piezometric_depth);
        report.extend(retarget_levers(
            evaluate("HYD-01", &c, |outcomes| {
                outcomes.push(Outcome::pascal("u_mid", "Pore pressure at layer mid-depth u = γw·(z − z_piezometric)", "Porenwasserdruck in Schichtmitte u = γw·(z − z_Standrohr)", pore.max(0.0)));
                outcomes.push(Outcome::number("k", "Layer permeability k (m/s)", "Schichtdurchlässigkeit k (m/s)", water.permeability));
            }),
            "layerWaters",
            &water.id,
            &en,
            &de,
            &[Lever { check: "hyd-01.heave", path: format!("layerWaters[id={}].headDifference", water.id), kind: QuantityKind::Length, raise: false, current: water.head_difference, en: "the head difference", de: "die Potentialdifferenz" }],
        ));
    }
}
