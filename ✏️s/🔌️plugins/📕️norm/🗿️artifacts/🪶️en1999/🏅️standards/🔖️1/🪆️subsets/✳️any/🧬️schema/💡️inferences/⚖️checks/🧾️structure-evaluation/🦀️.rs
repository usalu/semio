//! 🧾️ EN 1999 structure evaluation: the duplicate-id check and `evaluate_structure`, which runs every clause check over a whole snapshot.

use super::*;
use super::{outline_checks, weld_run_checks};

//#region 🔖️ComplianceHelpers
/// 📋️ Exhaustive evaluate for the aluminium-structure subject.
fn push_duplicate_id_fails(report: &mut CheckReport, annex: AnnexChoice, list_path: &str, label_en: &str, label_de: &str, ids: impl IntoIterator<Item = String>) {
    use std::collections::{BTreeMap, BTreeSet};
    let id_list: Vec<String> = ids.into_iter().collect();
    let occupied: BTreeSet<&str> = id_list.iter().map(|s| s.as_str()).collect();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for id in &id_list {
        *counts.entry(id.clone()).or_default() += 1;
    }
    for (id, n) in counts {
        if n < 2 { continue; }
        let mut options = Vec::new();
        for suffix in ["-2", "-b", "-unique"] {
            let candidate = format!("{id}{suffix}");
            if !occupied.contains(candidate.as_str()) {
                options.push(candidate);
            }
            if options.len() >= 2 { break; }
        }
        if options.is_empty() {
            options.push(format!("{id}-renamed"));
        }
        let free = options[0].clone();
        let subject = SubjectRef::new(&id, format!("{list_path}[id={id}].id"), loc(label_en, label_de));
        report.push(
            CheckResult::assess(
                format!("en1999.ref.duplicate.{list_path}.{id}"),
                "DIN EN 1999-1-1",
                ClauseId::new("EN 1999-1-1", "§1", "1"),
                subject.clone(),
                loc("Unique entity id", "Eindeutige Entitäts-Id"),
            )
            .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
            .explanation(loc(
                &format!("Duplicate {label_en} id '{id}' appears {n} times; each entity id must be unique."),
                &format!("Die {label_de}-Id '{id}' ist {n}-fach vergeben; jede Entitäts-Id muss eindeutig sein."),
            ))
            .annex(annex)
            .remedy(Remedy::one_of(
                subject,
                options,
                loc(
                    &format!("Rename the duplicated '{id}' entry to a free id such as '{free}'."),
                    &format!("Den doppelten Eintrag '{id}' auf eine freie Id wie '{free}' umbenennen."),
                ),
            ))
            .build(),
        );
    }
}

fn detail_fail(report: &mut CheckReport, annex: AnnexChoice, id: String, owner: &str, path: String, title: (&str, &str), en: String, de: String, options: Vec<String>) {
    let subject = SubjectRef::new(owner, path, loc(title.0, title.1));
    report.push(
        CheckResult::assess(id, "DIN EN 1999-1-1", ClauseId::new("EN 1999-1-1", "§6.1.6", "6.1.6"), subject.clone(), loc(title.0, title.1))
            .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
            .explanation(loc(&en, &de))
            .annex(annex)
            .remedy(Remedy::one_of(subject, options, loc("Pick a supported value.", "Unterstützten Wert wählen.")))
            .build(),
    );
}

/// 🔥 Says when an action of kind `fire` enters no combination: only the fire check of a member that a fire scenario names carries it.
fn push_uncovered_fire_actions(report: &mut CheckReport, annex: AnnexChoice, collection: &str, owner: &str, actions: &[semio_s_artifact_norm_en1999_model::MemberAction]) {
    for action in actions.iter().filter(|a| a.kind == semio_s_artifact_norm_en1999_model::ActionKind::Fire) {
        let subject = SubjectRef::new(owner, format!("{collection}[id={owner}].actions[id={}].kind", action.id), loc("Fire action", "Brandeinwirkung"));
        report.push(
            CheckResult::assess(format!("en1999.1-2.fire-action.{owner}.{}", action.id), "DIN EN 1990", ClauseId::new("EN 1990", "§6.4.3.3", "6.4.3.3"), subject, loc("Fire action without a fire check", "Brandeinwirkung ohne Brandnachweis"))
                .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
                .explanation(loc(
                    &format!("The fire action '{}' of '{owner}' enters no combination: fire is checked for members that a fire scenario names.", action.id),
                    &format!("Die Brandeinwirkung '{}' von '{owner}' geht in keine Kombination ein: der Brandnachweis gilt für Bauteile, die ein Brandszenario nennt.", action.id),
                ))
                .annex(annex)
                .build(),
        );
    }
}

/// 📝 The clause a missing input belongs to: the part and the clause.
struct InputRule { part: &'static str, clause: ClauseId }

/// 🕳️ Refuses a zero or missing input that would take a demand or a whole check out of the report; the remedy names the field and proposes no value.
#[allow(clippy::too_many_arguments)]
fn push_zero_input(report: &mut CheckReport, annex: AnnexChoice, rule: InputRule, collection: &str, owner: &str, tag: &str, field: &str, value: f64, effect: (&str, &str)) {
    if value > 0.0 { return; }
    let title = loc("Required positive input", "Erforderliche positive Eingabe");
    let path = format!("{collection}[id={owner}].{field}");
    let (name, name_de) = field_name(&path);
    let subject = SubjectRef::new(owner, path, title.clone());
    report.push(
        CheckResult::assess(format!("en1999.ref.input.{tag}.{owner}"), rule.part, rule.clause, subject.clone(), title)
            .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
            .explanation(loc(
                &format!("'{name}' of '{owner}' is {value}, so {}.", effect.0),
                &format!("'{name_de}' von '{owner}' ist {}, daher {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{value}")), effect.1),
            ))
            .annex(annex)
            .remedy(Remedy::advisory(subject, loc(&format!("Enter '{name}' with a value above zero."), &format!("'{name_de}' mit einem Wert über null eingeben."))))
            .build(),
    );
}

/// 📏️ Refuses a value above the upper bound of its schema field; zero and below belong to [`push_zero_input`].
fn push_input_above(report: &mut CheckReport, annex: AnnexChoice, rule: InputRule, collection: &str, owner: &str, bound: InputBound) {
    if bound.value <= bound.maximum || bound.value.is_nan() { return; }
    let title = loc("Input above its upper bound", "Eingabe über ihrer Obergrenze");
    let path = format!("{collection}[id={owner}].{}", bound.field);
    let (name, name_de) = field_name(&path);
    let subject = SubjectRef::new(owner, path, title.clone());
    report.push(
        CheckResult::assess(format!("en1999.ref.input.{}.{owner}", bound.field), rule.part, rule.clause, subject.clone(), title)
            .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
            .explanation(loc(
                &format!("'{name}' of '{owner}' is {}, more than the allowed {}.", bound.value, bound.maximum),
                &format!("'{name_de}' von '{owner}' ist {}, mehr als die zulässigen {}.", semio_s_plugin_norm_compliance::german_number(bound.value), semio_s_plugin_norm_compliance::german_number(bound.maximum)),
            ))
            .annex(annex)
            .remedy(bound_remedy(&bound, subject))
            .build(),
    );
}

/// 🚧️ Leaves an entry open that is larger than the largest value our model computes; the bound belongs to the model, not to the standard, and the row names the field.
fn push_beyond_model(report: &mut CheckReport, annex: AnnexChoice, rule: InputRule, owner: &str, tag: &str, path: String, entered: f64, largest: f64, unit: &str) {
    if !(entered > largest) { return; }
    let title = loc("Entry outside the range of our model", "Eingabe außerhalb des Bereichs unseres Modells");
    let (name, name_de) = field_name(&path);
    let subject = SubjectRef::new(owner, path, title.clone());
    report.push(
        CheckResult::assess(format!("en1999.ref.input.{tag}.{owner}"), rule.part, rule.clause, subject.clone(), title)
            .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
            .explanation(loc(
                &format!("'{name}' of '{owner}' is {entered}{unit}, outside the range of our model, which computes up to {largest}{unit}. This is not a limit of the standard. The checks that depend on it are not computed."),
                &format!("'{name_de}' von '{owner}' ist {}{unit} und liegt außerhalb des Bereichs unseres Modells, das bis {}{unit} rechnet. Das ist keine Grenze der Norm. Die davon abhängigen Nachweise werden nicht berechnet.", semio_s_plugin_norm_compliance::german_number(format_args!("{entered}")), semio_s_plugin_norm_compliance::german_number(format_args!("{largest}"))),
            ))
            .annex(annex)
            .remedy(Remedy::advisory(subject, loc(&format!("Enter at most {largest}{unit}, or verify separately."), &format!("Höchstens {}{unit} eingeben oder gesondert nachweisen.", semio_s_plugin_norm_compliance::german_number(format_args!("{largest}"))))))
            .build(),
    );
}

/// ❔ Names an entry of zero that may be meant or forgotten and that favours a check: the basis stays unverified and the text says what the zero does.
fn zero_to_confirm(annex: AnnexChoice, rule: InputRule, owner: &str, tail: &str, path: String, effect: (&str, &str)) -> CheckResult {
    let title = loc("Entry of zero to confirm", "Eingabe von null zu bestätigen");
    let (name, name_de) = field_name(&path);
    let subject = SubjectRef::new(owner, path, title.clone());
    CheckResult::assess(format!("en1999.ref.input.{tail}"), rule.part, rule.clause, subject.clone(), title)
        .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
        .explanation(loc(
            &format!("'{name}' of '{owner}' is 0, so {}. Zero may be meant or forgotten.", effect.0),
            &format!("'{name_de}' von '{owner}' ist 0, daher {}. Null kann gemeint oder vergessen sein.", effect.1),
        ))
        .annex(annex)
        .remedy(Remedy::advisory(subject, loc(&format!("Enter '{name}', or verify separately that zero is meant."), &format!("'{name_de}' eingeben oder gesondert nachweisen, dass null gemeint ist."))))
        .build()
}

/// ❔ Names an action of `owner` without any value: the basis stays unverified, because the value may be forgotten.
fn action_without_value(annex: AnnexChoice, collection: &str, owner: &str, action: &str) -> CheckResult {
    let title = loc("Action without a value to confirm", "Einwirkung ohne Wert zu bestätigen");
    let subject = SubjectRef::new(owner, format!("{collection}[id={owner}].actions[id={action}]"), title.clone());
    CheckResult::assess(format!("en1999.ref.input.action.{owner}.{action}"), "DIN EN 1990", ClauseId::new("EN 1990", "§6.4.3", "6.4.3"), subject.clone(), title)
        .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
        .explanation(loc(
            &format!("The action '{action}' of '{owner}' has no value other than zero, so it adds nothing to any combination. The value may be forgotten."),
            &format!("Die Einwirkung '{action}' von '{owner}' hat keinen Wert ungleich null und trägt daher zu keiner Kombination bei. Der Wert kann vergessen sein."),
        ))
        .annex(annex)
        .remedy(Remedy::advisory(subject, loc(&format!("Enter the values of the action '{action}', or remove it."), &format!("Die Werte der Einwirkung '{action}' eingeben oder sie entfernen."))))
        .build()
}

/// 🪶️ Keeps the document open while a plate is thinner than the wall of its section: the members are calculated with the thinner value, the transverse web loads and stiffeners with the wall of the section.
fn push_undercutting_plate(report: &mut CheckReport, annex: AnnexChoice, rule: InputRule, sec: &AluminiumSection, el: &semio_s_artifact_norm_en1999_model::PlateElement, entered: f64) {
    let Some((_, wall)) = part_1_1::clear_plate(sec, el) else { return };
    let title = loc("Plate thinner than the section", "Blech dünner als der Querschnitt");
    let subject = SubjectRef::new(&sec.id, format!("sections[id={}].elements[id={}].thickness", sec.id, el.id), title.clone());
    let mm = |value: f64| format!("{:.1}", value * 1e3);
    report.push(
        CheckResult::assess(format!("en1999.ref.input.plate-thickness.{}.{}", sec.id, el.id), rule.part, rule.clause, subject.clone(), title)
            .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
            .explanation(loc(
                &format!("Plate '{}' is {} mm thick, but section '{}' gives it {} mm. Its members are calculated with the thinner value; transverse web loads and web stiffeners still use the section.", el.id, mm(entered), sec.id, mm(wall)),
                &format!("Das Blech '{}' ist {} mm dick, der Querschnitt '{}' gibt ihm aber {} mm. Seine Bauteile sind mit dem kleineren Wert berechnet; Querlasten auf den Steg und Quersteifen verwenden weiter den Querschnitt.", el.id, semio_s_plugin_norm_compliance::german_number(mm(entered)), sec.id, semio_s_plugin_norm_compliance::german_number(mm(wall))),
            ))
            .annex(annex)
            .remedy(Remedy::exactly(subject, q_length(entered), q_length(wall), loc("Give the plate and the section the same thickness.", "Blech und Querschnitt die gleiche Dicke geben.")))
            .build(),
    );
}

/// 📐 Refuses missing dimensions of a section that a member uses, and names the plate elements its shape needs for the classification of EN 1999-1-1 §6.1.4.
fn push_section_inputs(report: &mut CheckReport, annex: AnnexChoice, sec: &AluminiumSection) {
    use semio_s_artifact_norm_en1999_model::SectionKind as K;
    let rule = || InputRule { part: "DIN EN 1999-1-1", clause: ClauseId::new("EN 1999-1-1", "§6.1.4", "6.1.4") };
    let dimensions = match sec.kind {
        K::Free => Vec::new(),
        K::Chs => vec![("outer-diameter", "outerDiameter", sec.outer_diameter.max(sec.width)), ("web-thickness", "webThickness", sec.web_thickness)],
        K::Angle => vec![("height", "height", sec.height), ("width", "width", sec.width), ("web-thickness", "webThickness", sec.web_thickness.max(sec.flange_thickness))],
        _ => vec![("height", "height", sec.height), ("width", "width", sec.width), ("flange-thickness", "flangeThickness", sec.flange_thickness), ("web-thickness", "webThickness", sec.web_thickness)],
    };
    for (tag, field, value) in dimensions {
        push_zero_input(report, annex, rule(), "sections", &sec.id, tag, field, value, ("the section is calculated without this part of its geometry", "wird der Querschnitt ohne diesen Teil seiner Geometrie berechnet"));
    }
    if matches!(sec.kind, K::Chs) { return; }
    for el in &sec.elements {
        for (tag, field, value) in [("element-width", "width", el.width), ("element-thickness", "thickness", el.thickness)] {
            push_zero_input(report, annex, rule(), "sections", &sec.id, &format!("{tag}.{}", el.id), &format!("elements[id={}].{field}", el.id), value, ("the local buckling of this plate element is not verified", "ist das örtliche Beulen dieses Blechelements nicht nachgewiesen"));
        }
    }
    for (el, entered) in part_1_1::undercutting_plates(sec) { push_undercutting_plate(report, annex, rule(), sec, el, entered); }
    let missing = missing_plates(sec);
    if missing.is_empty() { return; }
    let title = loc("Plate elements of the section", "Blechelemente des Querschnitts");
    let subject = SubjectRef::new(&sec.id, format!("sections[id={}].elements", sec.id), title.clone());
    let (en, de) = (missing.iter().map(|m| m.0).collect::<Vec<_>>().join(" and "), missing.iter().map(|m| m.1).collect::<Vec<_>>().join(" und "));
    report.push(
        CheckResult::assess(format!("en1999.6.1.4.unclassified.{}", sec.id), "DIN EN 1999-1-1", rule().clause, subject.clone(), title)
            .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
            .explanation(loc(
                &format!("Section '{}' has no {en} plate element, so the class of these plates is open and their local buckling is not verified; every row of its members stays open.", sec.id),
                &format!("Der Querschnitt '{}' hat keine {de} Blechelemente, daher ist die Klasse dieser Bleche offen und ihr örtliches Beulen nicht nachgewiesen; jede Zeile seiner Bauteile bleibt offen.", sec.id),
            ))
            .annex(annex)
            .remedy(Remedy::advisory(subject, loc(&format!("Enter the {en} plate elements with width and thickness."), &format!("Die {de} Blechelemente mit Breite und Dicke eingeben."))))
            .build(),
    );
}

fn carries_effect(a: &semio_s_artifact_norm_en1999_model::MemberAction) -> bool {
    [a.g_k_line, a.q_k_line, a.n_k, a.v_y_k, a.v_z_k, a.m_y_k, a.m_z_k, a.torsion_k, a.local_load_k].iter().any(|v| *v != 0.0)
}

/// 🕳️ Refuses an owner whose combinations carry no load: without it every resistance would be compared with zero and pass.
fn push_missing_actions(report: &mut CheckReport, annex: AnnexChoice, collection: &str, owner: &str, actions: &[semio_s_artifact_norm_en1999_model::MemberAction]) {
    if actions.iter().any(|a| a.kind != semio_s_artifact_norm_en1999_model::ActionKind::Fire && carries_effect(a)) {
        report.checks.extend(actions.iter().filter(|a| !carries_effect(a)).map(|a| action_without_value(annex, collection, owner, &a.id)));
        return;
    }
    let title = loc("Actions of the verified part", "Einwirkungen des nachgewiesenen Teils");
    let subject = SubjectRef::new(owner, format!("{collection}[id={owner}].actions"), title.clone());
    report.push(
        CheckResult::assess(format!("en1999.ref.actions.{owner}"), "DIN EN 1990", ClauseId::new("EN 1990", "§6.4.3", "6.4.3"), subject.clone(), title)
            .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
            .explanation(loc(
                &format!("'{owner}' has no permanent or variable action with a value other than zero, so its checks compare the resistances with zero and prove nothing."),
                &format!("'{owner}' hat keine ständige oder veränderliche Einwirkung mit einem Wert ungleich null, daher vergleichen die Nachweise die Widerstände mit null und belegen nichts."),
            ))
            .annex(annex)
            .remedy(Remedy::advisory(subject, loc("Enter the actions of this part, or remove the part if it carries no load.", "Einwirkungen dieses Teils eingeben oder das Teil entfernen, wenn es keine Last trägt.")))
            .build(),
    );
}

/// 🔇 Says which entered load no check of its owner reads, `(field, tag, value)` per action.
fn push_unread_loads(report: &mut CheckReport, annex: AnnexChoice, collection: &str, owner: &str, actions: &[semio_s_artifact_norm_en1999_model::MemberAction], moments: bool) {
    for a in actions.iter().filter(|a| a.kind != semio_s_artifact_norm_en1999_model::ActionKind::Fire) {
        for (field, tag, value) in [("torsionK", "torsion", a.torsion_k), ("localLoadK", "local-load", a.local_load_k), ("mYK", "moment-y", if moments { a.m_y_k } else { 0.0 }), ("mZK", "moment-z", if moments { a.m_z_k } else { 0.0 })] {
            if value == 0.0 { continue; }
            let (name, name_de) = action_label(field);
            push_unread(report, annex, owner, &format!("{tag}.{owner}.{}", a.id), &format!("{collection}[id={owner}].actions[id={}].{field}", a.id), (
                format!("{name} = {value} of the action '{}' is read by no check of '{owner}'.", a.id),
                format!("{name_de} = {} der Einwirkung '{}' wird von keinem Nachweis von '{owner}' gelesen.", semio_s_plugin_norm_compliance::german_number(value), a.id),
            ));
        }
    }
}

fn push_unread(report: &mut CheckReport, annex: AnnexChoice, owner: &str, tail: &str, path: &str, text: (String, String)) {
    let title = loc("Entered load without a check", "Eingegebene Last ohne Nachweis");
    let subject = SubjectRef::new(owner, path.to_owned(), title.clone());
    report.push(
        CheckResult::assess(format!("en1999.ref.unread.{tail}"), "DIN EN 1990", ClauseId::new("EN 1990", "§6.4.3", "6.4.3"), subject.clone(), title)
            .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
            .explanation(loc(&text.0, &text.1))
            .annex(annex)
            .remedy(Remedy::advisory(subject, loc("Verify this load separately, or enter it as an effect that the checks read.", "Diese Last gesondert nachweisen oder als Schnittgröße eingeben, die die Nachweise lesen.")))
            .build(),
    );
}

fn push_member_inputs(report: &mut CheckReport, annex: AnnexChoice, m: &AluminiumMember) {
    let rule = |clause: &str| InputRule { part: "DIN EN 1999-1-1", clause: ClauseId::new("EN 1999-1-1", format!("§{clause}"), clause) };
    push_missing_actions(report, annex, "members", &m.id, &m.actions);
    push_zero_input(report, annex, rule("6.3.1.1"), "members", &m.id, "length", "length", m.length, ("the moments of its line loads, its deflection and its buckling vanish", "entfallen die Momente der Streckenlasten, die Durchbiegung und das Knicken"));
    push_input_above(report, annex, rule("6.3.1.1"), "members", &m.id, member_length_bound(m));
    if !m.restrained_ltb {
        push_zero_input(report, annex, rule("6.3.2"), "members", &m.id, "c1", "c1", m.c1, ("the critical moment is zero and lateral-torsional buckling is left out", "ist das kritische Moment null und das Biegedrillknicken entfällt"));
    }
}

fn push_connection_inputs(report: &mut CheckReport, annex: AnnexChoice, c: &AluminiumConnection) {
    use semio_s_artifact_norm_en1999_model::ConnectionKind as K;
    let rule = |clause: &str| InputRule { part: "DIN EN 1999-1-1", clause: ClauseId::new("EN 1999-1-1", format!("§{clause}"), clause) };
    if !c.actions.is_empty() { push_missing_actions(report, annex, "connections", &c.id, &c.actions); }
    push_unread_loads(report, annex, "connections", &c.id, &c.actions, c.kind == K::Pinned);
    if c.kind != K::Welded {
        let effect = ("the checks assume one fastener that the document does not contain", "nehmen die Nachweise ein Verbindungsmittel an, das das Dokument nicht enthält");
        push_zero_input(report, annex, rule("8.5"), "connections", &c.id, "bolt-rows", "bolts.rows", f64::from(c.bolts.rows), effect);
        push_zero_input(report, annex, rule("8.5"), "connections", &c.id, "bolts-per-row", "bolts.boltsPerRow", f64::from(c.bolts.bolts_per_row), effect);
        for (tag, field, count) in [("bolt-rows", "bolts.rows", c.bolts.rows), ("bolts-per-row", "bolts.boltsPerRow", c.bolts.bolts_per_row)] {
            push_beyond_model(report, annex, rule("8.5"), &c.id, tag, format!("connections[id={}].{field}", c.id), f64::from(count), f64::from(joints::MAX_FASTENER_LINES), "");
        }
    }
    if matches!(c.kind, K::Welded | K::Combined) {
        push_zero_input(report, annex, rule("8.6"), "connections", &c.id, "beta-w", "welds.betaW", c.welds.beta_w, ("the weld metal gets an unlimited resistance and only the heat-affected zone is checked", "erhält das Schweißgut einen unbegrenzten Widerstand und nur die Wärmeeinflusszone wird nachgewiesen"));
    }
    if c.kind != K::Bolted && c.load_eccentricity != 0.0 {
        push_unread(report, annex, &c.id, &format!("eccentricity.{}", c.id), &format!("connections[id={}].loadEccentricity", c.id), (
            format!("The moment of the load eccentricity {:.1} mm of '{}' enters the forces of a bolt group only, not the weld or the pin.", c.load_eccentricity * 1e3, c.id),
            format!("Das Moment aus der Lastausmitte {} mm von '{}' geht nur in die Kräfte einer Schraubengruppe ein, nicht in die Schweißnaht oder den Bolzen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", c.load_eccentricity * 1e3)), c.id),
        ));
    }
}

fn push_sheet_inputs(report: &mut CheckReport, annex: AnnexChoice, s: &ColdFormedSheet) {
    push_missing_actions(report, annex, "coldFormed", &s.id, &s.actions);
    push_unread_loads(report, annex, "coldFormed", &s.id, &s.actions, false);
    for (field, value) in [("thickness", s.thickness), ("width", s.width)] {
        push_zero_input(report, annex, InputRule { part: "DIN EN 1999-1-4", clause: ClauseId::new("EN 1999-1-4", "§5.4", "5.4") }, "coldFormed", &s.id, field, field, value, ("the sheet has no plate to verify", "hat das Blech keine nachweisbare Platte"));
    }
    push_zero_input(report, annex, InputRule { part: "DIN EN 1999-1-4", clause: ClauseId::new("EN 1999-1-4", "§7.2", "7.2") }, "coldFormed", &s.id, "span", "span", s.span, ("the moments of its line loads and its deflection vanish", "entfallen die Momente der Streckenlasten und die Durchbiegung"));
    push_input_above(report, annex, InputRule { part: "DIN EN 1999-1-4", clause: ClauseId::new("EN 1999-1-4", "§7.2", "7.2") }, "coldFormed", &s.id, sheet_span_bound(s));
}

fn push_shell_inputs(report: &mut CheckReport, annex: AnnexChoice, s: &AluminiumShell) {
    push_missing_actions(report, annex, "shells", &s.id, &s.actions);
    push_unread_loads(report, annex, "shells", &s.id, &s.actions, false);
    for (field, value) in [("length", s.length), ("radius", s.radius), ("thickness", s.thickness)] {
        push_zero_input(report, annex, InputRule { part: "DIN EN 1999-1-5", clause: ClauseId::new("EN 1999-1-5", "§5.3", "5.3") }, "shells", &s.id, field, field, value, ("the elastic critical stresses are unlimited and shell buckling is left out", "sind die idealen Beulspannungen unbegrenzt und das Schalenbeulen entfällt"));
    }
}

fn push_fatigue_inputs(report: &mut CheckReport, annex: AnnexChoice, f: &semio_s_artifact_norm_en1999_model::FatigueDetail) {
    for (tag, field, value) in [("cycles", "nCycles", f.n_cycles), ("stress-range", "deltaSigmaEd", f.delta_sigma_ed.abs())] {
        push_zero_input(report, annex, InputRule { part: "DIN EN 1999-1-3", clause: ClauseId::new("EN 1999-1-3", "§7.1", "7.1") }, "fatigueDetails", &f.id, tag, field, value, ("the fatigue damage of the detail is zero whatever its category", "ist die Ermüdungsschädigung des Details unabhängig vom Kerbfall null"));
    }
}

/// 🧪 Refuses incomplete or misplaced edge stiffeners.
fn push_detail_fails(report: &mut CheckReport, doc: &En1999Snapshot) {
    let annex = doc.annex;
    for sec in doc.sections.iter().filter(|s| doc.members.iter().any(|m| m.section_id == s.id)) { push_section_inputs(report, annex, sec); }
    for sec in &doc.sections {
        for el in &sec.elements {
            let base = format!("sections[id={}].elements[id={}]", sec.id, el.id);
            let key = format!("{}.{}", sec.id, el.id);
            let any = el.edge_stiffener_depth > 0.0 || el.edge_stiffener_thickness > 0.0;
            if any && (!el.outstand || el.edge_stiffener_depth <= 0.0 || el.edge_stiffener_thickness <= 0.0) {
                let subject = SubjectRef::new(&sec.id, format!("{base}.edgeStiffenerDepth"), loc("Edge stiffener", "Randsteife"));
                report.push(
                    CheckResult::assess(format!("en1999.ref.element.stiffener.{key}"), "DIN EN 1999-1-1", ClauseId::new("EN 1999-1-1", "§6.1.4", "6.1.4.3"), subject.clone(), loc("Edge stiffener", "Randsteife"))
                        .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
                        .explanation(loc(
                            &format!("Edge stiffener of element {} needs a positive depth and thickness on an outstand.", el.id),
                            &format!("Die Randsteife des Elements {} braucht positive Tiefe und Dicke an einem auskragenden Element.", el.id),
                        ))
                        .annex(annex)
                        .remedy(Remedy::exactly(subject, q_length(el.edge_stiffener_depth), q_length(0.0), loc("Remove the stiffener.", "Randsteife entfernen.")))
                        .build(),
                );
            }
        }
    }
    let placeable: Vec<String> = doc.members.iter().map(|m| m.id.clone()).chain(doc.connections.iter().map(|c| c.id.clone())).chain(doc.cold_formed.iter().map(|c| c.id.clone())).chain(doc.shells.iter().map(|c| c.id.clone())).collect();
    for placement in &doc.placements {
        let finite = [placement.x, placement.y, placement.z, placement.yaw].iter().all(|v| v.is_finite());
        if !placeable.contains(&placement.id) || !finite {
            let subject = SubjectRef::new(&placement.id, format!("placements[id={}].id", placement.id), loc("Placement", "Platzierung"));
            let mut check = CheckResult::assess(format!("en1999.ref.placement.{}", placement.id), "DIN EN 1999-1-1", ClauseId::new("EN 1999-1-1", "§1", "1"), subject.clone(), loc("Placement reference", "Platzierungsverweis"))
                .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
                .explanation(loc(
                    &format!("Placement '{}' must name an existing member, connection, sheet or shell and carry finite coordinates.", placement.id),
                    &format!("Platzierung '{}' muss ein vorhandenes Bauteil, einen Anschluss, ein Blech oder eine Schale benennen und endliche Koordinaten tragen.", placement.id),
                ))
                .annex(annex);
            if !placeable.is_empty() { check = check.remedy(Remedy::one_of(subject, placeable.clone(), loc("Point the placement at an existing entity.", "Platzierung auf ein vorhandenes Element richten."))); }
            report.push(check.build());
        }
    }
    for vertex in &doc.outline_vertices {
        if !doc.sections.iter().any(|s| s.id == vertex.section_id) {
            detail_fail(report, annex, format!("en1999.ref.vertex.{}", vertex.id), &vertex.id, format!("outlineVertices[id={}].sectionId", vertex.id), ("Outline vertex section", "Querschnitt des Umrissknotens"),
                format!("Outline vertex '{}' names the unknown section '{}'.", vertex.id, vertex.section_id), format!("Umrissknoten '{}' nennt den unbekannten Querschnitt '{}'.", vertex.id, vertex.section_id), doc.sections.iter().map(|s| s.id.clone()).collect());
        }
    }
    for mat in &doc.materials {
        let tube_member = doc.members.iter().find(|m| m.material_id == mat.id && doc.sections.iter().any(|s| s.id == m.section_id && part_1_1::is_tube(s)));
        if let (Some(member), false) = (tube_member, part_1_1::form_supplies_tube(mat.product_form)) {
            let subject = SubjectRef::new(&mat.id, format!("materials[id={}].productForm", mat.id), loc("Product form", "Erzeugnisform"));
            report.push(
                CheckResult::assess(format!("en1999.3.2.form.{}", mat.id), "DIN EN 1999-1-1", ClauseId::new("EN 1999-1-1", "§3.2", "3.2"), subject.clone(), loc("Product form against section", "Erzeugnisform gegen Querschnitt"))
                    .status(semio_s_plugin_norm_compliance::CheckStatus::Warning)
                    .explanation(loc(
                        &format!("Member {} is a circular hollow section but material {} is '{}'; Table 3.2 only lists hollow sections as extruded profile, extruded tube or drawn tube.", member.id, mat.id, english_name(&mat.product_form)),
                        &format!("Bauteil {} ist ein Kreishohlprofil, Werkstoff {} aber '{}'; Tabelle 3.2 führt Hohlquerschnitte nur als Strangpressprofil, Strangpressrohr oder gezogenes Rohr.", member.id, mat.id, german_name(&mat.product_form)),
                    ))
                    .annex(annex)
                    .remedy(Remedy::one_of(subject, vec!["extrudedProfile".into(), "extrudedTube".into(), "drawnTube".into()], loc("Pick a tube product form.", "Rohr-Erzeugnisform wählen.")))
                    .build(),
            );
        }
    }
}

/// 🎯 The checks of one document entity (member, connection, sheet, shell, fire scenario, fatigue detail) and its governing one.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckUnit {
    pub entity_kind: &'static str,
    pub entity_id: String,
    pub check_ids: Vec<String>,
    pub governing_id: String,
    pub utilization: f64,
}

/// 🎯 Groups a report by the entity each check is about, so a viewer can colour an entity by its governing check.
pub fn check_units(doc: &En1999Snapshot, report: &CheckReport) -> Vec<CheckUnit> {
    let kinds: Vec<(&'static str, Vec<&str>)> = vec![
        ("member", doc.members.iter().map(|m| m.id.as_str()).collect()),
        ("connection", doc.connections.iter().map(|c| c.id.as_str()).collect()),
        ("coldFormedSheet", doc.cold_formed.iter().map(|c| c.id.as_str()).collect()),
        ("shell", doc.shells.iter().map(|c| c.id.as_str()).collect()),
        ("fireScenario", doc.fire_scenarios.iter().map(|c| c.id.as_str()).collect()),
        ("fatigueDetail", doc.fatigue_details.iter().map(|c| c.id.as_str()).collect()),
        ("fatigueCategory", doc.fatigue_categories.iter().map(|c| c.id.as_str()).collect()),
        ("patchLoad", doc.patch_loads.iter().map(|c| c.id.as_str()).collect()),
        ("ringStiffener", doc.ring_stiffeners.iter().map(|c| c.id.as_str()).collect()),
        ("fireInsulation", doc.fire_insulations.iter().map(|c| c.id.as_str()).collect()),
        ("sheetProfile", doc.sheet_profiles.iter().map(|c| c.id.as_str()).collect()),
        ("transverseStiffener", doc.transverse_stiffeners.iter().map(|c| c.id.as_str()).collect()),
    ];
    let mut out = Vec::new();
    for (entity_kind, ids) in kinds {
        for id in ids {
            let mine: Vec<&CheckResult> = report.checks.iter().filter(|c| c.subject.entity_id == id).collect();
            let Some(worst) = semio_s_plugin_norm_compliance::governing_check(mine.iter().copied()) else { continue };
            out.push(CheckUnit { entity_kind, entity_id: id.to_owned(), check_ids: mine.iter().map(|c| c.id.clone()).collect(), governing_id: worst.id.clone(), utilization: worst.utilization });
        }
    }
    out
}

/// 🧼️ Starts a row with an empty NDP read log: reads a previous row did not cite must not leak into the first check of this one, so a row yields the same checks alone (as a unit) and inside the whole report.
fn isolate() {
    semio_s_plugin_norm_compliance::drain_ndp_reads();
}

pub fn evaluate_structure(doc: &En1999Snapshot) -> CheckReport {
    evaluate_scoped(doc, Scope::All)
}

/// 🎯️ The evaluation restricted to `scope`: the named parts `integrity` and `<collection>-empty` (verdicts) or one row of `members`, `connections`, `fireScenarios`, `fatigueDetails`, `coldFormed`, `shells`, `weldRuns`, `sectionOutlines` or the action rows `memberActions`, `connectionActions`, `coldFormedActions`, `shellActions`; the ordered concatenation of the units in [`En1999Units`] is [`evaluate_structure`].
pub fn evaluate_scoped(doc: &En1999Snapshot, scope: Scope<'_>) -> CheckReport {
    let mut report = CheckReport::default();
    match scope {
        Scope::Row(tag, index) => match refused_row(doc, tag, index) {
            Some(row) => report.push(row),
            None => return evaluate_rows(doc, scope),
        },
        Scope::All if has_refused_rows(doc) => {
            for unit in <En1999Units as semio_s_plugin_norm_compliance::incremental_evaluation::UnitSource>::units(doc) { report.extend(unit.execute(doc)); }
        }
        _ => return evaluate_rows(doc, scope),
    }
    report
}

/// 🧾️ The checks of `scope` without the gate of [`refused_row`].
fn evaluate_rows(doc: &En1999Snapshot, scope: Scope<'_>) -> CheckReport {
    let mut report = CheckReport::default();
    let annex = doc.annex;

    if scope.part("integrity") {
    push_duplicate_id_fails(&mut report, annex, "materials", "Material", "Material", doc.materials.iter().map(|m| m.id.clone()));
    push_duplicate_id_fails(&mut report, annex, "sections", "Section", "Querschnitt", doc.sections.iter().map(|s| s.id.clone()));
    push_duplicate_id_fails(&mut report, annex, "members", "Member", "Bauteil", doc.members.iter().map(|m| m.id.clone()));
    push_duplicate_id_fails(&mut report, annex, "connections", "Connection", "Anschluss", doc.connections.iter().map(|c| c.id.clone()));
    push_duplicate_id_fails(&mut report, annex, "fireScenarios", "Fire scenario", "Brandszenario", doc.fire_scenarios.iter().map(|f| f.id.clone()));
    push_duplicate_id_fails(&mut report, annex, "fatigueDetails", "Fatigue detail", "Ermüdungsdetail", doc.fatigue_details.iter().map(|f| f.id.clone()));
    push_duplicate_id_fails(&mut report, annex, "fatigueCategories", "Fatigue category", "Ermüdungskategorie", doc.fatigue_categories.iter().map(|f| f.id.clone()));
    push_duplicate_id_fails(&mut report, annex, "patchLoads", "Patch load", "Stegeinzellast", doc.patch_loads.iter().map(|f| f.id.clone()));
    push_duplicate_id_fails(&mut report, annex, "ringStiffeners", "Ring stiffener", "Ringsteife", doc.ring_stiffeners.iter().map(|f| f.id.clone()));
    push_duplicate_id_fails(&mut report, annex, "fireInsulations", "Fire insulation", "Brandschutzbekleidung", doc.fire_insulations.iter().map(|f| f.id.clone()));
    push_duplicate_id_fails(&mut report, annex, "sheetProfiles", "Sheet profile", "Blechprofil", doc.sheet_profiles.iter().map(|f| f.id.clone()));
    push_duplicate_id_fails(&mut report, annex, "transverseStiffeners", "Transverse stiffener", "Quersteife", doc.transverse_stiffeners.iter().map(|f| f.id.clone()));
    push_duplicate_id_fails(&mut report, annex, "coldFormed", "Cold-formed sheet", "Kaltprofil", doc.cold_formed.iter().map(|s| s.id.clone()));
    push_duplicate_id_fails(&mut report, annex, "shells", "Shell", "Schale", doc.shells.iter().map(|s| s.id.clone()));
    push_duplicate_id_fails(&mut report, annex, "placements", "Placement", "Platzierung", doc.placements.iter().map(|p| p.id.clone()));
    push_duplicate_id_fails(&mut report, annex, "weldRuns", "Weld run", "Schweißnaht", doc.weld_runs.iter().map(|p| p.id.clone()));
    push_duplicate_id_fails(&mut report, annex, "outlineVertices", "Outline vertex", "Umrissknoten", doc.outline_vertices.iter().map(|p| p.id.clone()));
    push_detail_fails(&mut report, doc);
    }

    for (i, m) in doc.members.iter().enumerate().filter(|(i, _)| scope.admits("memberActions", *i)).inspect(|_| isolate()) { push_member_inputs(&mut report, annex, m); push_action_field_fails(&mut report, annex, "members", &m.id, &m.actions); }
    for (i, c) in doc.connections.iter().enumerate().filter(|(i, _)| scope.admits("connectionActions", *i)).inspect(|_| isolate()) { push_connection_inputs(&mut report, annex, c); push_action_field_fails(&mut report, annex, "connections", &c.id, &c.actions); push_uncovered_fire_actions(&mut report, annex, "connections", &c.id, &c.actions); }
    for (i, s) in doc.cold_formed.iter().enumerate().filter(|(i, _)| scope.admits("coldFormedActions", *i)).inspect(|_| isolate()) { push_sheet_inputs(&mut report, annex, s); push_action_field_fails(&mut report, annex, "coldFormed", &s.id, &s.actions); push_uncovered_fire_actions(&mut report, annex, "coldFormed", &s.id, &s.actions); }
    for (i, s) in doc.shells.iter().enumerate().filter(|(i, _)| scope.admits("shellActions", *i)).inspect(|_| isolate()) { push_shell_inputs(&mut report, annex, s); push_action_field_fails(&mut report, annex, "shells", &s.id, &s.actions); push_uncovered_fire_actions(&mut report, annex, "shells", &s.id, &s.actions); }

    if doc.members.is_empty() && scope.part("members-empty") {
        report.push(
            CheckResult::assess(
                "en1999.1-1.empty",
                "DIN EN 1999-1-1",
                ClauseId::new("EN 1999-1-1", "§6", "6"),
                SubjectRef::whole(loc("Structure", "Tragwerk")),
                loc("Member ULS checks", "Bauteil-ULS-Nachweise"),
            )
            .not_applicable(loc("No members in the subject.", "Keine Bauteile im Gegenstand."))
            .annex(annex)
            .build(),
        );
    }

    for (_, member) in doc.members.iter().enumerate().filter(|(i, _)| scope.admits("members", *i)).inspect(|_| isolate()) {
        let section = doc.sections.iter().find(|s| s.id == member.section_id);
        let material = doc.materials.iter().find(|m| m.id == member.material_id);
        if !doc.fire_scenarios.iter().any(|f| f.member_id == member.id) { push_uncovered_fire_actions(&mut report, annex, "members", &member.id, &member.actions); }
        let run_sets_offset = section.is_some_and(|s| !outline_checks::is_free(s)) && weld_run_checks::runs_of(&doc.weld_runs, &member.id).iter().any(|r| r.direction == semio_s_artifact_norm_en1999_model::WeldDirection::Transverse);
        if member.transverse_weld && member.transverse_weld_offset == 0.0 && !run_sets_offset {
            let rule = InputRule { part: "DIN EN 1999-1-1", clause: ClauseId::new("EN 1999-1-1", "§6.3.3.3", "6.3.3.3") };
            report.push(zero_to_confirm(annex, rule, &member.id, &format!("transverse-weld-offset.{}", member.id), format!("members[id={}].transverseWeldOffset", member.id), ("the transverse weld lies at the member end and does not reduce the buckling resistance (ω_x = 1)", "liegt die Quernaht am Bauteilende und mindert die Knicktragfähigkeit nicht (ω_x = 1)")));
        }
        match (section, material) {
            (Some(sec), Some(mat)) if outline_checks::is_free(sec) => report.extend(check_free_member(member, sec, &outline_checks::rings(&doc.outline_vertices, &sec.id), mat, annex, doc.reliability_class)),
            (Some(sec), Some(mat)) => {
                let runs = weld_run_checks::runs_of(&doc.weld_runs, &member.id);
                let (resolved_member, resolved_section) = weld_run_checks::resolved(member, sec, &runs);
                let resisting = part_1_1::resisting_section(&resolved_section);
                report.extend(check_member(&resolved_member, &resisting, mat, annex, doc.reliability_class, &weld_run_checks::haz_overrides(&runs), &web_stiffener::rows_of(&doc.transverse_stiffeners, &member.id)));
                report.extend(check_edge_stiffeners(member, sec, mat, annex));
            }
            _ => report.push(
                CheckResult::assess(
                    format!("en1999.ref.{}", member.id),
                    "DIN EN 1999-1-1",
                    ClauseId::new("EN 1999-1-1", "§6", "6"),
                    SubjectRef::new(&member.id, format!("members[id={}]", member.id), member_label(&member.id)),
                    loc("Member references", "Bauteil-Referenzen"),
                )
                .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
                .explanation(loc("Missing section or material reference.", "Querschnitt- oder Materialverweis fehlt."))
                .annex(annex)
                .remedy(Remedy::one_of(
                    SubjectRef::new(&member.id, format!("members[id={}].sectionId", member.id), member_label(&member.id)),
                    doc.sections.iter().map(|s| s.id.clone()).collect(),
                    loc("Pick an existing section id.", "Vorhandene Querschnitt-Id wählen."),
                ))
                .build(),
            ),
        }
    }

    if doc.connections.is_empty() && scope.part("connections-empty") {
        report.push(
            CheckResult::assess(
                "en1999.8.empty",
                "DIN EN 1999-1-1",
                ClauseId::new("EN 1999-1-1", "§8", "8"),
                SubjectRef::whole(loc("Connections", "Anschlüsse")),
                loc("Connection checks", "Anschlussnachweise"),
            )
            .not_applicable(loc("No connections in the subject.", "Keine Anschlüsse im Gegenstand."))
            .annex(annex)
            .build(),
        );
    }
    for (_, conn) in doc.connections.iter().enumerate().filter(|(i, _)| scope.admits("connections", *i)).inspect(|_| isolate()) {
        match doc.materials.iter().find(|m| m.id == conn.material_id) {
            Some(mat) => {
                let mem = doc.members.iter().find(|m| m.id == conn.member_id);
                let member_ids: Vec<String> = doc.members.iter().map(|m| m.id.clone()).collect();
                report.extend(check_connection(conn, mat, mem, &member_ids, annex, doc.reliability_class));
            }
            None => report.push(
                CheckResult::assess(
                    format!("en1999.ref.conn.material.{}", conn.id),
                    "DIN EN 1999-1-1",
                    ClauseId::new("EN 1999-1-1", "§8", "8"),
                    SubjectRef::new(&conn.id, format!("connections[id={}].materialId", conn.id), loc("Connection", "Anschluss")),
                    loc("Connection material reference", "Anschluss-Materialverweis"),
                )
                .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
                .explanation(loc(
                    &format!("Connection '{}' references the unknown material '{}'.", conn.id, conn.material_id),
                    &format!("Anschluss '{}' verweist auf das unbekannte Material '{}'.", conn.id, conn.material_id),
                ))
                .annex(annex)
                .remedy(Remedy::one_of(
                    SubjectRef::new(&conn.id, format!("connections[id={}].materialId", conn.id), loc("Connection", "Anschluss")),
                    doc.materials.iter().map(|m| m.id.clone()).collect(),
                    loc("Assign an existing material to the connection.", "Dem Anschluss ein vorhandenes Material zuordnen."),
                ))
                .build(),
            ),
        }
    }

    if doc.fire_scenarios.is_empty() && scope.part("fire-empty") {
        report.push(
            CheckResult::assess(
                "en1999.1-2.empty",
                "DIN EN 1999-1-2",
                ClauseId::new("EN 1999-1-2", "§4", "4"),
                SubjectRef::whole(loc("Fire", "Brand")),
                loc("Fire checks", "Brandschutznachweise"),
            )
            .not_applicable(loc("No fire scenarios claimed.", "Keine Brandszenarien angegeben."))
            .annex(annex)
            .build(),
        );
    }
    for (_, fire) in doc.fire_scenarios.iter().enumerate().filter(|(i, _)| scope.admits("fireScenarios", *i)).inspect(|_| isolate()) {
        let member = doc.members.iter().find(|m| m.id == fire.member_id);
        let section = member.and_then(|m| doc.sections.iter().find(|s| s.id == m.section_id));
        let material = member.and_then(|m| doc.materials.iter().find(|mat| mat.id == m.material_id));
        push_zero_input(&mut report, annex, InputRule { part: "DIN EN 1999-1-2", clause: ClauseId::new("EN 1999-1-2", "§4", "4.2") }, "fireScenarios", &fire.id, "duration", "durationS", fire.duration_s, ("the member never heats up and keeps its cold resistance", "erwärmt sich das Bauteil nicht und behält seinen Widerstand im kalten Zustand"));
        push_beyond_model(&mut report, annex, InputRule { part: "DIN EN 1999-1-2", clause: ClauseId::new("EN 1999-1-2", "§4", "4.2") }, &fire.id, "duration", format!("fireScenarios[id={}].durationS", fire.id), fire.duration_s, part_1_2::MAX_FIRE_DURATION_S, " s");
        if fire.theta_a == 0.0 {
            let rule = InputRule { part: "DIN EN 1999-1-2", clause: ClauseId::new("EN 1999-1-2", "§4", "4.2") };
            report.push(zero_to_confirm(annex, rule, &fire.id, &format!("theta-a.{}", fire.id), format!("fireScenarios[id={}].thetaA", fire.id), ("the member starts the fire at 0 °C and stays cooler than from room temperature", "beginnt das Bauteil den Brand bei 0 °C und bleibt kühler als ab Raumtemperatur")));
        }
        match (member, section, material) {
            (Some(_), Some(sec), Some(_)) if outline_checks::is_free(sec) => report.push(
                CheckResult::assess(format!("en1999.1-2.fire.{}", fire.id), "DIN EN 1999-1-2", ClauseId::new("EN 1999-1-2", "§4", "4.2"), SubjectRef::new(&fire.id, format!("fireScenarios[id={}].memberId", fire.id), loc("Fire", "Brand")), loc("Fire on a free outline", "Brand am freien Umriss"))
                    .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
                    .explanation(loc("A fire scenario is entered, but the fire resistance of a free outline is not evaluated.", "Ein Brandszenario ist eingegeben, aber der Feuerwiderstand eines freien Umrisses wird nicht ausgewertet."))
                    .annex(annex)
                    .build(),
            ),
            (Some(_), Some(_), Some(_)) if !part_1_2::duration_is_covered(fire.duration_s) => {}
            (Some(mem), Some(sec), Some(mat)) => report.extend(check_fire(fire, mem, &part_1_1::resisting_section(sec), mat, doc.fire_insulations.iter().find(|i| i.fire_id == fire.id), annex)),
            _ => report.push(
                CheckResult::assess(
                    format!("en1999.1-2.fire.{}", fire.id),
                    "DIN EN 1999-1-2",
                    ClauseId::new("EN 1999-1-2", "§4", "4.2"),
                    SubjectRef::new(&fire.id, format!("fireScenarios[id={}].memberId", fire.id), loc("Fire", "Brand")),
                    loc("Fire member reference", "Brand-Bauteilverweis"),
                )
                .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
                .explanation(loc(
                    "Fire scenario references a missing member, section or material.",
                    "Brandszenario verweist auf fehlendes Bauteil, Querschnitt oder Material.",
                ))
                .annex(annex)
                .remedy(Remedy::one_of(
                    SubjectRef::new(&fire.id, format!("fireScenarios[id={}].memberId", fire.id), loc("Fire", "Brand")),
                    doc.members.iter().map(|m| m.id.clone()).collect(),
                    loc("Assign an existing member to the fire scenario.", "Dem Brandszenario ein vorhandenes Bauteil zuordnen."),
                ))
                .build(),
            ),
        }
    }

    if doc.fatigue_details.is_empty() && scope.part("fatigue-empty") {
        report.push(
            CheckResult::assess(
                "en1999.1-3.empty",
                "DIN EN 1999-1-3",
                ClauseId::new("EN 1999-1-3", "§7", "7"),
                SubjectRef::whole(loc("Fatigue", "Ermüdung")),
                loc("Fatigue checks", "Ermüdungsnachweise"),
            )
            .not_applicable(loc("No fatigue details claimed.", "Keine Ermüdungsdetails angegeben."))
            .annex(annex)
            .build(),
        );
    }
    let spectra = part_1_3::spectrum_groups(&doc.fatigue_details);
    for (i, fat) in doc.fatigue_details.iter().enumerate().filter(|(i, _)| scope.admits("fatigueDetails", *i)).inspect(|_| isolate()) {
        let mem = doc.members.iter().find(|m| m.id == fat.member_id);
        push_fatigue_inputs(&mut report, annex, fat);
        report.extend(check_fatigue(fat, mem, annex));
        if let Some(group) = spectra.iter().filter(|g| !part_1_3::group_has_category(g, &doc.fatigue_details, &doc.fatigue_categories)).find(|g| g[0] == i) {
            report.extend(check_fatigue_spectrum(&group.iter().map(|j| &doc.fatigue_details[*j]).collect::<Vec<_>>(), annex));
        }
    }

    for (_, category) in doc.fatigue_categories.iter().enumerate().filter(|(i, _)| scope.admits("fatigueCategories", *i)).inspect(|_| isolate()) {
        report.extend(check_fatigue_category(category, doc, annex));
    }
    for (_, load) in doc.patch_loads.iter().enumerate().filter(|(i, _)| scope.admits("patchLoads", *i)).inspect(|_| isolate()) {
        report.extend(check_patch_load(load, doc, annex));
        if load.corner_radius == 0.0 && doc.cold_formed.iter().any(|s| s.id == load.subject_id) {
            let rule = InputRule { part: "DIN EN 1999-1-4", clause: ClauseId::new("EN 1999-1-4", "§6.1.7", "6.1.7") };
            report.push(zero_to_confirm(annex, rule, &load.id, &format!("corner-radius.{}", load.id), format!("patchLoads[id={}].cornerRadius", load.id), ("the corner between web and flange counts as sharp, which gives the highest web resistance", "gilt die Ecke zwischen Steg und Gurt als scharfkantig, was den höchsten Stegwiderstand ergibt")));
        }
    }
    for (_, insulation) in doc.fire_insulations.iter().enumerate().filter(|(i, _)| scope.admits("fireInsulations", *i)).inspect(|_| isolate()) {
        report.extend(check_fire_insulation(insulation, doc, annex));
    }
    for (_, profile) in doc.sheet_profiles.iter().enumerate().filter(|(i, _)| scope.admits("sheetProfiles", *i)).inspect(|_| isolate()) {
        report.extend(check_sheet_profile(profile, doc, annex));
    }
    for (_, ring) in doc.ring_stiffeners.iter().enumerate().filter(|(i, _)| scope.admits("ringStiffeners", *i)).inspect(|_| isolate()) {
        for (field, value) in [("depth", ring.depth), ("thickness", ring.thickness)] {
            push_zero_input(&mut report, annex, InputRule { part: "DIN EN 1999-1-5", clause: ClauseId::new("EN 1999-1-5", "§5", "5.3") }, "ringStiffeners", &ring.id, &format!("ring-{field}"), field, value, ("the ring has no section of its own but still divides the shell into bays", "hat die Ringsteife keinen eigenen Querschnitt, teilt die Schale aber trotzdem in Felder"));
        }
        report.extend(check_ring_stiffener(ring, doc, annex, doc.reliability_class));
    }
    for (_, stiffener) in doc.transverse_stiffeners.iter().enumerate().filter(|(i, _)| scope.admits("transverseStiffeners", *i)).inspect(|_| isolate()) {
        report.extend(check_transverse_stiffener(stiffener, doc, annex, doc.reliability_class));
    }

    if doc.cold_formed.is_empty() && scope.part("coldFormed-empty") {
        report.push(
            CheckResult::assess(
                "en1999.1-4.empty",
                "DIN EN 1999-1-4",
                ClauseId::new("EN 1999-1-4", "§5", "5.4"),
                SubjectRef::whole(loc("Cold-formed sheeting", "Kaltprofile / Bleche")),
                loc("Cold-formed sheeting checks", "Nachweise für kaltgeformte Bleche"),
            )
            .not_applicable(loc("No cold-formed sheeting in the subject.", "Keine kaltgeformten Bleche im Gegenstand."))
            .annex(annex)
            .build(),
        );
    }
    for (_, sheet) in doc.cold_formed.iter().enumerate().filter(|(i, _)| scope.admits("coldFormed", *i)).inspect(|_| isolate()) {
        if let Some(mat) = doc.materials.iter().find(|m| m.id == sheet.material_id) {
            report.extend(check_cold_formed(sheet, mat, doc.sheet_profiles.iter().find(|p| p.sheet_id == sheet.id), annex, doc.reliability_class));
        } else {
            report.push(
                CheckResult::assess(
                    format!("en1999.1-4.ref.{}", sheet.id),
                    "DIN EN 1999-1-4",
                    ClauseId::new("EN 1999-1-4", "§5", "5.4"),
                    SubjectRef::new(&sheet.id, format!("coldFormed[id={}].materialId", sheet.id), loc("Sheet", "Blech")),
                    loc("Sheeting material reference", "Blech-Materialverweis"),
                )
                .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
                .explanation(loc("Missing material reference for cold-formed sheet.", "Materialverweis für kaltgeformtes Blech fehlt."))
                .annex(annex)
                .remedy(Remedy::one_of(
                    SubjectRef::new(&sheet.id, format!("coldFormed[id={}].materialId", sheet.id), loc("Sheet", "Blech")),
                    doc.materials.iter().map(|m| m.id.clone()).collect(),
                    loc("Assign an existing material to the sheet.", "Dem Blech ein vorhandenes Material zuordnen."),
                ))
                .build(),
            );
        }
    }

    if doc.shells.is_empty() && scope.part("shells-empty") {
        report.push(
            CheckResult::assess(
                "en1999.1-5.empty",
                "DIN EN 1999-1-5",
                ClauseId::new("EN 1999-1-5", "§5", "5.3"),
                SubjectRef::whole(loc("Shells", "Schalen")),
                loc("Shell buckling checks", "Schalenbeulnachweise"),
            )
            .not_applicable(loc("No shells in the subject.", "Keine Schalen im Gegenstand."))
            .annex(annex)
            .build(),
        );
    }
    for (_, shell) in doc.shells.iter().enumerate().filter(|(i, _)| scope.admits("shells", *i)).inspect(|_| isolate()) {
        if let Some(mat) = doc.materials.iter().find(|m| m.id == shell.material_id) {
            report.extend(check_shell(shell, mat, &doc.ring_stiffeners.iter().filter(|r| r.shell_id == shell.id).map(|r| r.x).collect::<Vec<_>>(), annex, doc.reliability_class));
        } else {
            report.push(
                CheckResult::assess(
                    format!("en1999.1-5.ref.{}", shell.id),
                    "DIN EN 1999-1-5",
                    ClauseId::new("EN 1999-1-5", "§5", "5.3"),
                    SubjectRef::new(&shell.id, format!("shells[id={}].materialId", shell.id), loc("Shell", "Schale")),
                    loc("Shell material reference", "Schalen-Materialverweis"),
                )
                .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
                .explanation(loc("Missing material reference for shell.", "Materialverweis für Schale fehlt."))
                .annex(annex)
                .remedy(Remedy::one_of(
                    SubjectRef::new(&shell.id, format!("shells[id={}].materialId", shell.id), loc("Shell", "Schale")),
                    doc.materials.iter().map(|m| m.id.clone()).collect(),
                    loc("Assign an existing material to the shell.", "Der Schale ein vorhandenes Material zuordnen."),
                ))
                .build(),
            );
        }
    }

    for (_, run) in doc.weld_runs.iter().enumerate().filter(|(i, _)| scope.admits("weldRuns", *i)).inspect(|_| isolate()) {
        report.extend(check_run(doc, run));
    }
    for (_, section) in doc.sections.iter().enumerate().filter(|(i, _)| scope.admits("sectionOutlines", *i)).inspect(|_| isolate()) {
        report.extend(check_outline(section, &doc.outline_vertices, annex));
    }

    report
}

fn push_action_field_fails(report: &mut CheckReport, annex: AnnexChoice, owner_path: &str, owner_id: &str, actions: &[semio_s_artifact_norm_en1999_model::MemberAction]) {
    for a in actions {
        let base = format!("{owner_path}[id={owner_id}].actions[id={}]", a.id);
        let permanent = a.kind == semio_s_artifact_norm_en1999_model::ActionKind::Permanent;
        let self_cat = a.category == semio_s_artifact_norm_en1999_model::ActionCategory::SelfWeight;
        if permanent && !self_cat {
            report.push(CheckResult::assess(
                format!("en1999.ref.action.category.kind.{owner_id}.{}", a.id),
                "DIN EN 1990",
                ClauseId::new("EN 1990", "§A1.2.2", "A.1.2.2"),
                SubjectRef::new(owner_id, format!("{base}.category"), loc("Action category", "Einwirkungskategorie")),
                loc("Permanent action category", "Kategorie ständiger Einwirkung"),
            ).status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
            .explanation(loc(
                &format!("Permanent action '{}' must use category 'self-weight', not '{}'.", a.id, english_name(&a.category)),
                &format!("Ständige Einwirkung '{}' muss Kategorie 'Eigengewicht' nutzen, nicht '{}'.", a.id, german_name(&a.category)),
            ))
            .annex(annex)
            .remedy(Remedy::one_of(SubjectRef::new(owner_id, format!("{base}.category"), loc("Action category", "Einwirkungskategorie")), vec!["self".into()], loc("Give the permanent action the category self-weight.", "Der ständigen Einwirkung die Kategorie Eigengewicht geben.")))
            .build());
        }
        if !permanent && self_cat {
            report.push(CheckResult::assess(
                format!("en1999.ref.action.category.variable.{owner_id}.{}", a.id),
                "DIN EN 1990",
                ClauseId::new("EN 1990", "§A1.2.2", "A.1.2.2"),
                SubjectRef::new(owner_id, format!("{base}.category"), loc("Action category", "Einwirkungskategorie")),
                loc("Variable action category", "Kategorie veränderlicher Einwirkung"),
            ).status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
            .explanation(loc(
                &format!("Variable action '{}' cannot use permanent category 'self-weight'.", a.id),
                &format!("Veränderliche Einwirkung '{}' darf nicht Kategorie 'Eigengewicht' nutzen.", a.id),
            ))
            .annex(annex)
            .remedy(Remedy::one_of(SubjectRef::new(owner_id, format!("{base}.category"), loc("Action category", "Einwirkungskategorie")), vec!["office".into(), "snow".into(), "wind".into(), "storage".into()], loc("Pick a variable ψ-category.", "Veränderliche ψ-Kategorie wählen.")))
            .build());
        }
    }
}
//#endregion 🔖️ComplianceHelpers
