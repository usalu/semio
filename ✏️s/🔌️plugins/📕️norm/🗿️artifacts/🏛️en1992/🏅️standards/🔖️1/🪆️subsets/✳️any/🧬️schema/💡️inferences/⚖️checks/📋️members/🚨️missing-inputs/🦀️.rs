//! 🚨️ Missing inputs: the rows of checks that an empty or zero input would otherwise drop without a notice. See [`super`].

use super::*;
use semio_s_artifact_norm_en1992_model::{ActionKind, ActionSource};

/// 🚨️ The row of `check` whose input at `target` is missing: [`CheckStatus::Fail`] where the demand is entered without what carries it, [`CheckStatus::UnverifiedBasis`] where the demand itself is missing; `reason` names the field and `action` what to enter.
pub fn missing_input(check: CheckBuilder, status: CheckStatus, target: SubjectRef, reason: LocalizedCopy, action: LocalizedCopy) -> CheckResult {
    check.evidence_only(status).explanation(reason).remedy(Remedy::advisory(target, action)).build()
}

/// 📏 Reports a member without a span: a failure when line or point loads need it for their moments and shear forces (5.3.2.2), otherwise the missing place of the tendon at midspan or the missing basis of the span-to-depth limit of beams and slabs (7.4.2).
pub fn check_span(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice) {
    let loaded = !member.use_fem && (member.udl != 0.0 || member.actions.iter().any(|a| a.source != ActionSource::External && (a.g_k_line != 0.0 || a.q_k_line != 0.0 || a.point_force != 0.0)));
    let profile = member.prestress.is_some() && member.tendon_points.len() > 1;
    if member.span > 0.0 || !(loaded || profile || matches!(member.kind, MemberKind::Beam | MemberKind::Slab | MemberKind::FlatSlab)) {
        return;
    }
    let target = member_ref(doc, member, &member_path(&member.id, "span"));
    let check = CheckResult::assess(format!("en1992.5.3.span.{}", member.id), part_11(), clause_11("§5.3.2.2"), target.clone(), l("Effective span", "Effektive Stützweite")).annex(annex);
    let (status, reason) = if loaded {
        (CheckStatus::Fail, l("The span is not entered (l = 0), so the line and point loads give no moments and shear forces; no check of this member counts.", "Die Stützweite ist nicht angegeben (l = 0), daher ergeben Strecken- und Einzellasten keine Momente und Querkräfte; kein Nachweis dieses Bauteils zählt."))
    } else if profile {
        (CheckStatus::UnverifiedBasis, l("The span is not entered (l = 0), so the eccentricity of the tendon at midspan is unknown and the checks read it at the start of its profile.", "Die Stützweite ist nicht angegeben (l = 0), daher ist die Ausmitte des Spannglieds in Feldmitte unbekannt und die Nachweise lesen sie am Anfang des Verlaufs."))
    } else {
        (CheckStatus::UnverifiedBasis, l("The span is not entered (l = 0), so the deflection is not verified.", "Die Stützweite ist nicht angegeben (l = 0), daher ist die Durchbiegung nicht nachgewiesen."))
    };
    out.push(missing_input(check, status, target, reason, l(&format!("Enter the span of {}.", member.id), &format!("Stützweite von {} angeben.", member.id))));
}

/// 🕳️ The punching row of a member whose punching force and punching data do not belong together, `None` when the check can run or no punching force is entered on a member that is no flat slab.
pub fn missing_punching_input(doc: &En1992Snapshot, member: &RcMember, annex: AnnexChoice, loaded: bool) -> Option<CheckResult> {
    let (status, field, reason, action) = match (matches!(member.kind, MemberKind::FlatSlab), member.punching.is_some(), loaded) {
        (true, true, true) | (false, _, false) => return None,
        (true, false, true) => (CheckStatus::Fail, "punching", l("A punching force is entered but the punching data are missing, so the resistance is unknown.", "Eine Durchstanzkraft ist angegeben, aber die Angaben zum Durchstanzen fehlen, daher ist der Widerstand unbekannt."), l("Enter the column size and position in the punching data.", "Stützenabmessungen und Stützenlage in den Angaben zum Durchstanzen angeben.")),
        (true, false, false) => (CheckStatus::UnverifiedBasis, "punching", l("Neither punching data nor a punching force (V_k) are entered for this flat slab; punching is not verified.", "Für diese Flachdecke sind weder Angaben zum Durchstanzen noch eine Durchstanzkraft (V_k) angegeben; Durchstanzen ist nicht nachgewiesen."), l("Enter the punching data and the column load.", "Angaben zum Durchstanzen und Stützenlast angeben.")),
        (true, true, false) => (CheckStatus::UnverifiedBasis, "actions", l("No action has a punching force (V_k); punching is not verified.", "Keine Einwirkung hat eine Durchstanzkraft (V_k); Durchstanzen ist nicht nachgewiesen."), l("Enter the column load as punching force of the actions.", "Stützenlast als Durchstanzkraft der Einwirkungen angeben.")),
        (false, _, true) => (CheckStatus::UnverifiedBasis, "kind", l("A punching force (V_k) is entered, but punching is verified for flat slabs only.", "Eine Durchstanzkraft (V_k) ist angegeben, Durchstanzen wird aber nur für Flachdecken nachgewiesen."), l("Set the member kind to flat slab or remove the punching force.", "Bauteilart auf Flachdecke setzen oder Durchstanzkraft entfernen.")),
    };
    let target = member_ref(doc, member, &member_path(&member.id, field));
    let check = CheckResult::assess(format!("en1992.6.4.punching.{}", member.id), part_11(), clause_11("§6.4"), target.clone(), l("Punching shear", "Durchstanztragfähigkeit")).annex(annex);
    Some(missing_input(check, status, target, reason, action))
}

/// 🧷 The checks whose demand rests on the moments, shear forces and deflections derived from line and point loads.
const FROM_LOADS: [&str; 10] = ["en1992.6.1.", "en1992.6.2.", "en1992.6.3.", "en1992.6.5.", "en1992.7.2.", "en1992.7.3.", "en1992.7.4.deflection.", "en1992.1-2.nm.", "en1992.1-2.zone.", "en1992-3.crack."];

/// 🧷 Names the assumption behind the derived effects of a continuous member, an end span as one of two equal spans under full load (0.070 q L² in the span, 0.125 q L² at the inner support): a load on this span only gives 0.096 q L² in the span, unequal spans can give more at the support. An inner span is entered as fixed at both ends. A held limit stays open, a failure stays failed.
pub fn end_span_assumption(doc: &En1992Snapshot, member: &RcMember, out: &mut [CheckResult]) {
    let derived = !member.use_fem && (member.udl != 0.0 || member.actions.iter().any(|a| a.source != ActionSource::External && (a.g_k_line != 0.0 || a.q_k_line != 0.0 || a.point_force != 0.0)));
    if member.support != SupportCondition::Continuous || !derived {
        return;
    }
    let note = l(
        "The effects are those of an end span with an equal neighbouring span, both fully loaded; variable load on this span only gives up to 1.4 times the span moment, and unequal spans can give more at the support. For an inner span choose the support “Inner span or fixed at both ends”.",
        "Die Schnittgrößen gehören zu einem Endfeld mit gleich langem Nachbarfeld, beide voll belastet; veränderliche Last nur auf diesem Feld ergibt bis zum 1,4-Fachen des Feldmoments, ungleiche Stützweiten können an der Stütze mehr ergeben. Für ein Innenfeld die Lagerung „Innenfeld oder beidseitig eingespannt“ wählen.",
    );
    for check in out.iter_mut().filter(|check| FROM_LOADS.iter().any(|start| check.id.starts_with(start)) && check.status != CheckStatus::NotApplicable) {
        check.explanation = l(&format!("{} [{}]", check.explanation.en, note.en), &format!("{} [{}]", check.explanation.de, note.de));
        if check.status != CheckStatus::Fail {
            check.status = CheckStatus::UnverifiedBasis;
            check.remedies.push(Remedy::advisory(member_ref(doc, member, &member_path(&member.id, "actions")), l("Enter the moments and shear forces of the frame analysis as external actions.", "Momente und Querkräfte der Tragwerksberechnung als äußere Einwirkungen eingeben.")));
        }
    }
}

/// 🔢 The characteristic values of `action` by field name.
fn action_values(action: &LoadCaseActions) -> [(&'static str, f64); 8] {
    [("gKLine", action.g_k_line), ("qKLine", action.q_k_line), ("pointForce", action.point_force), ("mK", action.m_k), ("nK", action.n_k), ("vK", action.v_k), ("tK", action.t_k), ("vKPunch", action.v_k_punch)]
}

/// 🙈 The entered values of `action` that its source does not read, by field name.
pub fn unread_fields(action: &LoadCaseActions, read: impl Fn(&str) -> bool) -> Vec<&'static str> {
    action_values(action).into_iter().filter(|(field, value)| *value != 0.0 && !read(field)).map(|(field, _)| field).collect()
}

/// 🫥 The fields that the source of `action` reads when every one of them is 0, `None` when the action enters the combinations with a value.
pub fn idle_fields(action: &LoadCaseActions, read: impl Fn(&str) -> bool) -> Option<Vec<&'static str>> {
    let values: Vec<(&'static str, f64)> = action_values(action).into_iter().filter(|(field, _)| read(field)).collect();
    values.iter().all(|(_, value)| *value == 0.0).then(|| values.into_iter().map(|(field, _)| field).collect())
}

/// 🏷️ The labels of `fields` of the action behind `subject`, as the editor shows them.
fn value_names(subject: impl Fn(&str) -> SubjectRef, fields: &[&str]) -> LocalizedCopy {
    let (en, de): (Vec<String>, Vec<String>) = fields.iter().map(|field| names::label(&subject(field).path)).map(|label| (label.en, label.de)).unzip();
    l(&en.join(", "), &de.join(", "))
}

/// 🫥 The row of an action that enters every combination with 0.
pub fn idle_action(check: CheckBuilder, subject: impl Fn(&str) -> SubjectRef, action: &LoadCaseActions, fields: &[&str]) -> CheckResult {
    let names = value_names(&subject, fields);
    missing_input(
        check,
        CheckStatus::UnverifiedBasis,
        subject(fields[0]),
        l(&format!("Action {} is 0 in every value that the combinations read ({}), so the checks do not contain it.", action.id, names.en), &format!("Einwirkung {} ist in jedem Wert 0, den die Kombinationen lesen ({}), daher enthalten die Nachweise sie nicht.", action.id, names.de)),
        l(&format!("Enter the values of action {} or remove it.", action.id), &format!("Werte der Einwirkung {} angeben oder sie entfernen.", action.id)),
    )
}

/// 🫙 The row of a member or an anchor without any action value: its checks would pass with a demand of 0.
pub fn no_load(check: CheckBuilder, target: SubjectRef) -> CheckResult {
    missing_input(
        check,
        CheckStatus::UnverifiedBasis,
        target,
        l("No action value is entered, so every demand is 0 and no check counts.", "Es ist kein Einwirkungswert angegeben, daher ist jede Beanspruchung 0 und kein Nachweis zählt."),
        l("Enter the actions with their characteristic values.", "Einwirkungen mit ihren charakteristischen Werten angeben."),
    )
}

/// 🙈 The row of an action with entered values that its source does not read, `None` without any.
pub fn unread_action(check: CheckBuilder, subject: impl Fn(&str) -> SubjectRef, action: &LoadCaseActions, unread: &[&str]) -> Option<CheckResult> {
    let (first, names) = (unread.first()?, value_names(&subject, unread));
    Some(missing_input(
        check,
        CheckStatus::UnverifiedBasis,
        subject(*first),
        l(&format!("Action {} has values that its source ({}) does not read: {}. They are in no combination.", action.id, action.source.label().0, names.en), &format!("Einwirkung {} hat Werte, die ihre Quelle ({}) nicht liest: {}. Sie stehen in keiner Kombination.", action.id, action.source.label().1, names.de)),
        l(&format!("Choose the source that reads {}, or set the values to 0.", names.en), &format!("Quelle wählen, die {} liest, oder die Werte auf 0 setzen.", names.de)),
    ))
}

/// 🙈 Whether the combinations of `member` read `field` of `action`: internal forces of external actions and of finite element results, the line load of the kind of a derived action and its point load, and the normal force, the torsion and the punching force always.
fn reads(member: &RcMember, action: &LoadCaseActions, field: &str) -> bool {
    let line = if matches!(action.kind, ActionKind::Permanent | ActionKind::Prestress) { "gKLine" } else { "qKLine" };
    match field {
        "nK" | "tK" | "vKPunch" => true,
        "mK" | "vK" => member.use_fem || action.source == ActionSource::External,
        _ => !member.use_fem && action.source != ActionSource::External && (field == line || field == "pointForce"),
    }
}

/// 🙈 Reports a member whose actions give no value at all, and otherwise each action that no combination contains: with entered values that its source does not read (moments and shear forces of a derived action, line and point loads of external internal forces, the line load of the other kind of action) or with 0 in every value that is read. A member with FEM results keeps its loads as a record.
pub fn check_unread_actions(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice) {
    let unread = |action: &LoadCaseActions| if member.use_fem { Vec::new() } else { unread_fields(action, |field| reads(member, action, field)) };
    let idle = |action: &LoadCaseActions| idle_fields(action, |field| reads(member, action, field)).filter(|_| unread(action).is_empty());
    if (member.use_fem || member.udl == 0.0) && member.actions.iter().all(|action| idle(action).is_some()) {
        let target = member_ref(doc, member, &member_path(&member.id, "actions"));
        out.push(no_load(CheckResult::assess(format!("en1992.5.1.no-load.{}", member.id), part_11(), clause_11("§5.1.3"), target.clone(), l("Actions of the member", "Einwirkungen des Bauteils")).annex(annex), target));
        return;
    }
    for action in &member.actions {
        let subject = |field: &str| member_ref(doc, member, &member_path(&member.id, &format!("actions[id={}].{field}", action.id)));
        let check = CheckResult::assess(format!("en1992.5.1.unread-action.{}.{}", member.id, action.id), part_11(), clause_11("§5.1.3"), subject("source"), l("Action values in the combinations", "Einwirkungswerte in den Kombinationen")).annex(annex);
        match idle(action) {
            Some(fields) => out.push(idle_action(check, subject, action, &fields)),
            None => out.extend(unread_action(check, subject, action, &unread(action))),
        }
    }
}

/// 🔕 The addition to an explanation that names the actions with 0 in `field` beside other values that are read; the check takes this 0 as "none". Empty without such an action, since [`idle_action`] reports an action without any value.
pub fn zero_note(actions: &[LoadCaseActions], field: &str, read: impl Fn(&LoadCaseActions, &str) -> bool) -> LocalizedCopy {
    let zero = |action: &LoadCaseActions| read(action, field) && action_values(action).iter().any(|(name, value)| *name == field && *value == 0.0) && idle_fields(action, |name| read(action, name)).is_none();
    let ids: Vec<&str> = actions.iter().filter(|action| zero(action)).map(|action| action.id.as_str()).collect();
    let symbol = names::action_symbol(field);
    let (en, de) = (symbol.en, symbol.de);
    match ids.as_slice() {
        [] => l("", ""),
        [id] => l(&format!(" Action {id} has {en} = 0 beside other values; 0 is taken as none."), &format!(" Einwirkung {id} hat {de} = 0 neben anderen Werten; 0 gilt als keine.")),
        _ => l(&format!(" Actions {} have {en} = 0 beside other values; 0 is taken as none.", ids.join(", ")), &format!(" Einwirkungen {} haben {de} = 0 neben anderen Werten; 0 gilt als keine.", ids.join(", "))),
    }
}

/// 🔕 The [`zero_note`] of the actions of a member.
pub fn member_zero_note(member: &RcMember, field: &str) -> LocalizedCopy {
    zero_note(&member.actions, field, |action, name| reads(member, action, name))
}

/// 📎 An explanation with a [`zero_note`] at its end.
pub fn noted(note: &LocalizedCopy, text: LocalizedCopy) -> LocalizedCopy {
    l(&format!("{}{}", text.en, note.en), &format!("{}{}", text.de, note.de))
}

/// 🔥️ The fire row of a member without a complete fire verification: not applicable when no fire requirement (`fire`) is entered, unverified when a rating is entered for a member without longitudinal bars.
pub fn check_fire_requirement(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice) {
    let target = |field: &str| member_ref(doc, member, &member_path(&member.id, field));
    let check = |field: &str| CheckResult::assess(format!("en1992.1-2.requirement.{}", member.id), part_12(), ClauseId::new("EN 1992-1-2", "§2.1", "2.1"), target(field), l("Fire resistance", "Feuerwiderstand")).annex(annex);
    if member.fire.is_none() {
        out.push(check("fire").not_applicable(l("No fire requirement is entered for this member, so the fire resistance is not verified.", "Für dieses Bauteil ist keine Brandschutzanforderung angegeben, daher ist der Feuerwiderstand nicht nachgewiesen.")).build());
    } else if member.longitudinal.is_empty() {
        out.push(missing_input(
            check("longitudinal"),
            CheckStatus::UnverifiedBasis,
            target("longitudinal"),
            l("A fire rating is entered but no longitudinal reinforcement, so the resistance in fire is not verified.", "Eine Feuerwiderstandsklasse ist angegeben, aber keine Längsbewehrung, daher ist der Widerstand im Brandfall nicht nachgewiesen."),
            l(&format!("Enter the longitudinal reinforcement of {}.", member.id), &format!("Längsbewehrung von {} angeben.", member.id)),
        ));
    }
}

/// 🌊️ Reports the deflection of a ribbed slab, bridge or liquid-retaining member under external internal forces: 7.4.3 needs the loads along the span, and the span-to-depth limit of 7.4.2 is applied to beams, slabs and flat slabs only.
pub fn check_deflection_loads(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice) {
    let external: Vec<&str> = member.actions.iter().filter(|a| a.source == ActionSource::External).map(|a| a.id.as_str()).collect();
    if !matches!(member.kind, MemberKind::RibbedSlab | MemberKind::Bridge | MemberKind::LiquidRetaining) || !(member.use_fem || !external.is_empty()) {
        return;
    }
    let (field, from_en, from_de) = if member.use_fem { ("useFem", "a finite element model".to_string(), "einem Finite-Elemente-Modell".to_string()) } else { ("actions", format!("the external actions {}", external.join(", ")), format!("den externen Einwirkungen {}", external.join(", "))) };
    let target = member_ref(doc, member, &member_path(&member.id, field));
    let check = CheckResult::assess(format!("en1992.7.4.deflection.{}", member.id), part_11(), clause_11("§7.4.3"), target.clone(), l("Deflection along the span", "Durchbiegung über die Stützweite")).annex(annex);
    out.push(missing_input(
        check,
        CheckStatus::UnverifiedBasis,
        target,
        l(&format!("The internal forces come from {from_en}; the loads along the span are missing, so the deflection is not verified."), &format!("Die Schnittgrößen stammen aus {from_de}; die Lasten entlang der Stützweite fehlen, daher ist die Durchbiegung nicht nachgewiesen.")),
        l(&format!("Enter the line and point loads of {} as derived actions, or verify the deflection separately.", member.id), &format!("Linien- und Einzellasten von {} als abgeleitete Einwirkungen angeben oder die Durchbiegung gesondert nachweisen.", member.id)),
    ));
}

/// 🫥 Reports prestressing data without a force, whose stress limits would pass with 0.
fn check_prestress_force(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice) {
    if !member.prestress.as_ref().is_some_and(|ps| ps.force <= 0.0) {
        return;
    }
    let target = member_ref(doc, member, &member_path(&member.id, "prestress.force"));
    let check = CheckResult::assess(format!("en1992.5.10.force.{}", member.id), part_11(), clause_11("§5.10.2"), target.clone(), l("Prestressing force", "Vorspannkraft")).annex(annex);
    out.push(missing_input(
        check,
        CheckStatus::UnverifiedBasis,
        target,
        l("Prestressing steel is entered but its force is not (P_m0 = 0), so the stress limits of the prestress are not verified.", "Spannstahl ist angegeben, seine Kraft aber nicht (P_m0 = 0), daher sind die Spannungsgrenzen der Vorspannung nicht nachgewiesen."),
        l(&format!("Enter the prestressing force of {}.", member.id), &format!("Vorspannkraft von {} angeben.", member.id)),
    ));
}

/// ⏳️ Reports a prestressed member without its force or without prestress losses (5.10.4 to 5.10.6): friction, creep, shrinkage and relaxation always reduce the force of a tendon.
pub fn check_prestress_losses(doc: &En1992Snapshot, member: &RcMember, out: &mut Vec<CheckResult>, annex: AnnexChoice) {
    check_prestress_force(doc, member, out, annex);
    if !member.prestress.as_ref().is_some_and(|ps| ps.force > 0.0 && ps.loss_ratio <= 0.0) {
        return;
    }
    let target = member_ref(doc, member, &member_path(&member.id, "prestress.lossRatio"));
    let check = CheckResult::assess(format!("en1992.5.10.losses.{}", member.id), part_11(), clause_11("§5.10.6"), target.clone(), l("Prestress losses", "Spannkraftverluste")).annex(annex);
    out.push(missing_input(
        check,
        CheckStatus::UnverifiedBasis,
        target,
        l("The prestress losses are 0 %, so every check uses the full initial force; creep, shrinkage and relaxation always reduce it.", "Die Spannkraftverluste betragen 0 %, daher rechnen alle Nachweise mit der vollen Anfangsspannkraft; Kriechen, Schwinden und Relaxation verringern sie immer."),
        l(&format!("Enter the prestress losses of {}.", member.id), &format!("Spannkraftverluste von {} angeben.", member.id)),
    ));
}
