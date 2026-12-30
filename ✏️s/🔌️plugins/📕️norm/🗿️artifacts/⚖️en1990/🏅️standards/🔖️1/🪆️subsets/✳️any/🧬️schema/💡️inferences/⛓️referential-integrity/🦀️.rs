//! ⛓️ Referential integrity of the EN 1990 compliance report: the action and member ids, duplicate and dangling references and unassessable members. See [`super`].

use super::*;

//#region 🔖️ComplianceReport
/// 📋️ `En1990Snapshot -> CheckReport` — full basis-of-design conformance.

fn action_ids(document: &En1990Snapshot) -> Vec<String> {
    let mut ids = Vec::new();
    ids.extend(document.permanents.iter().map(|a| a.id.clone()));
    ids.extend(document.variables.iter().map(|a| a.id.clone()));
    ids.extend(document.accidentals.iter().map(|a| a.id.clone()));
    ids.extend(document.seismics.iter().map(|a| a.id.clone()));
    ids
}

fn member_ids(document: &En1990Snapshot) -> Vec<String> {
    document.members.iter().map(|m| m.id.clone()).collect()
}

fn push_duplicate_ids(report: &mut CheckReport, document: &En1990Snapshot, table: &str, ids: &[String], path_for: &dyn Fn(&str) -> String) {
    let name = quoted(&[table]);
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for id in ids {
        *counts.entry(id.clone()).or_insert(0) += 1;
    }
    for (id, count) in counts {
        if count < 2 {
            continue;
        }
        let path = path_for(&id);
        let subject = SubjectRef::new(id.clone(), &path, copy(format!("Duplicate id in {}", name.en), format!("Doppelte Id in {}", name.de)));
        let options: Vec<String> = ids.iter().filter(|x| x.as_str() != id).cloned().collect();
        let mut builder = CheckResult::assess(
            format!("en1990.integrity.duplicate.{table}.{id}"),
            "EN 1990 integrity",
            ClauseId::new("EN 1990", "§2", "id"),
            subject.clone(),
            copy(format!("Unique ids in {}", name.en), format!("Eindeutige Ids in {}", name.de)),
        )
        .annex(document.annex)
        .explanation(copy(
            format!("Id '{id}' appears {count} times in {}; each entity id must be unique.", name.en),
            format!("Id '{id}' kommt {count}-mal in {} vor; jede Entitäts-Id muss eindeutig sein.", name.de),
        ))
        .status(semio_s_plugin_norm_compliance::CheckStatus::Fail);
        builder = builder.remedy(Remedy::one_of(
            subject,
            if options.is_empty() { vec![format!("{id}-unique")] } else { options },
            copy(
                format!("Rename the duplicated '{id}' entry to a free id."),
                format!("Den doppelten '{id}'-Eintrag auf eine freie Id umbenennen."),
            ),
        ));
        report.push(builder.build());
    }
}

fn push_dangling_ref(report: &mut CheckReport, document: &En1990Snapshot, check_id: String, path: String, subject_id: &str, label_en: &str, label_de: &str, current: &str, options: Vec<String>) {
    let subject = SubjectRef::new(subject_id, &path, copy(label_en, label_de));
    let opts = if options.is_empty() { vec![format!("{current}-missing")] } else { options };
    report.push(
        CheckResult::assess(
            check_id,
            "EN 1990 integrity",
            ClauseId::new("EN 1990", "§2", "reference"),
            subject.clone(),
            copy(format!("Referential integrity — {label_en}"), format!("Referenzintegrität — {label_de}")),
        )
        .annex(document.annex)
        .explanation(copy(
            format!("'{current}' does not reference an existing target; dependent combination checks for this row must not Pass."),
            format!("'{current}' verweist auf kein vorhandenes Ziel; abhängige Kombinationsnachweise für diese Zeile dürfen nicht bestehen."),
        ))
        .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
        .remedy(Remedy::one_of(
            subject,
            opts,
            copy(
                format!("Set “{label_en}” to one of the existing target ids."),
                format!("„{label_de}“ auf eine der vorhandenen Ziel-Ids setzen."),
            ),
        ))
        .build(),
    );
}

/// ♻️ A second row for something the evaluation reads only once: the later row would be dropped without a notice, so it fails.
fn push_ignored_row(report: &mut CheckReport, document: &En1990Snapshot, check_id: String, owner: &str, path: String, title: LocalizedCopy, explanation: LocalizedCopy, action: LocalizedCopy) {
    let subject = SubjectRef::new(owner, path, title.clone());
    report.push(missing_input(check_id, "EN 1990 integrity", ClauseId::new("EN 1990", "§2", "id"), title, document.annex, CheckStatus::Fail, vec![(subject, action)], explanation));
}

/// 🔗 Referential integrity + unique entity ids (CORRECTION 14:42). Returns members that must not silently Pass combination checks.
pub(super) fn push_referential_integrity(report: &mut CheckReport, document: &En1990Snapshot) -> std::collections::BTreeSet<String> {
    let actions = action_ids(document);
    let members = member_ids(document);
    let action_set: std::collections::BTreeSet<&str> = actions.iter().map(String::as_str).collect();
    let member_set: std::collections::BTreeSet<&str> = members.iter().map(String::as_str).collect();
    let mut broken = std::collections::BTreeSet::new();

    push_duplicate_ids(report, document, "permanents", &document.permanents.iter().map(|a| a.id.clone()).collect::<Vec<_>>(), &|id| format!("permanents[id={id}].id"));
    push_duplicate_ids(report, document, "variables", &document.variables.iter().map(|a| a.id.clone()).collect::<Vec<_>>(), &|id| format!("variables[id={id}].id"));
    push_duplicate_ids(report, document, "accidentals", &document.accidentals.iter().map(|a| a.id.clone()).collect::<Vec<_>>(), &|id| format!("accidentals[id={id}].id"));
    push_duplicate_ids(report, document, "seismics", &document.seismics.iter().map(|a| a.id.clone()).collect::<Vec<_>>(), &|id| format!("seismics[id={id}].id"));
    push_duplicate_ids(report, document, "cases", &document.cases.iter().map(|a| a.id.clone()).collect::<Vec<_>>(), &|id| format!("cases[id={id}].id"));
    push_duplicate_ids(report, document, "members", &members, &|id| format!("members[id={id}].id"));
    push_duplicate_ids(report, document, "bridgeSls", &document.bridge_sls.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("bridgeSls[id={id}].id"));
    push_duplicate_ids(report, document, "fatigueSpectra", &document.fatigue_spectra.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("fatigueSpectra[id={id}].id"));
    push_duplicate_ids(report, document, "reliabilityAnalyses", &document.reliability_analyses.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("reliabilityAnalyses[id={id}].id"));
    push_duplicate_ids(report, document, "testSeries", &document.test_series.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("testSeries[id={id}].id"));
    push_duplicate_ids(report, document, "factorOverrides", &document.factor_overrides.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("factorOverrides[id={id}].id"));
    push_duplicate_ids(report, document, "trafficGroups", &document.traffic_groups.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("trafficGroups[id={id}].id"));
    push_duplicate_ids(report, document, "placements", &document.placements.iter().map(|s| s.id.clone()).collect::<Vec<_>>(), &|id| format!("placements[id={id}].id"));

    let mut influences = std::collections::BTreeSet::new();
    for (i, effect) in document.effects.iter().enumerate() {
        let base = format!("effects[{i}]");
        if !influences.insert((effect.member_id.as_str(), effect.action_id.as_str())) {
            push_ignored_row(
                report,
                document,
                format!("en1990.integrity.effects.{i}.repeated"),
                &effect.member_id,
                format!("{base}.actionId"),
                copy("One effect row per member and action", "Eine Wirkungszeile je Bauteil und Einwirkung"),
                copy(format!("Action '{}' has more than one effect row on member '{}'. Only the first counts, so the influence {} of this row is missing in every combination.", effect.action_id, effect.member_id, effect.influence), format!("Einwirkung '{}' hat mehr als eine Wirkungszeile auf Bauteil '{}'. Nur die erste zählt, der Einfluss {} dieser Zeile fehlt also in jeder Kombination.", effect.action_id, effect.member_id, effect.influence)),
                copy("Combine the influences in one row and remove this one, or name another action.", "Die Einflüsse in einer Zeile zusammenfassen und diese entfernen oder eine andere Einwirkung nennen."),
            );
        }
        if !member_set.contains(effect.member_id.as_str()) {
            broken.insert(effect.member_id.clone());
            push_dangling_ref(report, document, format!("en1990.integrity.effects.{i}.memberId"), format!("{base}.memberId"), &effect.member_id, "Member id of the effect", "Bauteil-Id der Wirkung", &effect.member_id, members.clone());
        }
        if !action_set.contains(effect.action_id.as_str()) {
            broken.insert(effect.member_id.clone());
            push_dangling_ref(report, document, format!("en1990.integrity.effects.{i}.actionId"), format!("{base}.actionId"), &effect.action_id, "Action id of the effect", "Einwirkungs-Id der Wirkung", &effect.action_id, actions.clone());
        }
    }

    let mut decks = std::collections::BTreeSet::new();
    for sls in &document.bridge_sls {
        if document.structure_kind.is_bridge() && !decks.insert(sls.member_id.as_str()) {
            push_ignored_row(
                report,
                document,
                format!("en1990.integrity.bridgeSls.{}.repeated", sls.id),
                &sls.id,
                format!("bridgeSls[id={}].memberId", sls.id),
                copy("One bridge SLS row per member", "Eine Brücken-GZG-Zeile je Bauteil"),
                copy(format!("Member '{}' has more than one bridge SLS row. Only the first is verified; row '{}' is not.", sls.member_id, sls.id), format!("Bauteil '{}' hat mehr als eine Brücken-GZG-Zeile. Nur die erste wird nachgewiesen, Zeile '{}' nicht.", sls.member_id, sls.id)),
                copy("Assign this row to its own member or remove it.", "Diese Zeile einem eigenen Bauteil zuordnen oder entfernen."),
            );
        }
        if !member_set.contains(sls.member_id.as_str()) {
            broken.insert(sls.member_id.clone());
            push_dangling_ref(
                report,
                document,
                format!("en1990.integrity.bridgeSls.{}.memberId", sls.id),
                format!("bridgeSls[id={}].memberId", sls.id),
                &sls.member_id,
                "Member id of the bridge SLS criteria",
                "Bauteil-Id der Brücken-GZG-Kriterien",
                &sls.member_id,
                members.clone(),
            );
        }
    }

    for spectrum in &document.fatigue_spectra {
        if !member_set.contains(spectrum.member_id.as_str()) {
            push_dangling_ref(report, document, format!("en1990.integrity.fatigueSpectra.{}.memberId", spectrum.id), format!("fatigueSpectra[id={}].memberId", spectrum.id), &spectrum.member_id, "Member id of the fatigue spectrum", "Bauteil-Id des Ermüdungskollektivs", &spectrum.member_id, members.clone());
        }
    }

    if !document.effects.is_empty() {
        let wired: std::collections::BTreeSet<&str> = document.effects.iter().filter(|e| action_set.contains(e.action_id.as_str())).map(|e| e.member_id.as_str()).collect();
        broken.extend(document.members.iter().filter(|m| !wired.contains(m.id.as_str())).map(|m| m.id.clone()));
    }
    broken
}

pub(super) fn push_member_unassessable(report: &mut CheckReport, document: &En1990Snapshot, member: &Member) {
    let path = member_path(&member.id, "id");
    report.push(
        CheckResult::assess(
            format!("en1990.integrity.member.{}.unassessable", member.id),
            "EN 1990 integrity",
            ClauseId::new("EN 1990", "§2", "reference"),
            SubjectRef::new(&member.id, &path, member_label(member)),
            copy("Member effects wiring", "Bauteil-Wirkungseinbindung"),
        )
        .annex(document.annex)
        .explanation(copy(
            format!("Member '{}' has broken or missing action wiring; ULS/SLS combination checks are not assessed as Pass.", member.id),
            format!("Bauteil '{}' hat fehlerhafte oder fehlende Wirkungseinbindung; ULS/SLS-Kombinationsnachweise gelten nicht als bestanden.", member.id),
        ))
        .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
        .remedy(Remedy::one_of(
            SubjectRef::new(&member.id, &path, member_label(member)),
            member_ids(document),
            copy(
                "Assign the effects of this member to existing members and actions.",
                "Die Wirkungen dieses Bauteils vorhandenen Bauteilen und Einwirkungen zuordnen.",
            ),
        ))
        .build(),
    );
}

/// 🕳️ Names the declared actions for which the member has no effect row: the combinations count them as zero, which can hide a load, so they stay open. An entered influence of 0 states that the action does not reach the member and is not missing.
pub(super) fn push_missing_effects(report: &mut CheckReport, document: &En1990Snapshot, member: &Member) {
    let mut known: std::collections::BTreeSet<&str> = document.effects.iter().filter(|effect| effect.member_id == member.id).map(|effect| effect.action_id.as_str()).collect();
    let actions = action_ids(document);
    let missing: Vec<&str> = actions.iter().map(String::as_str).filter(|&id| known.insert(id)).collect();
    if missing.is_empty() {
        return;
    }
    let listed = missing.join(", ");
    report.push(
        CheckResult::assess(format!("en1990.actions.missing.{}", member.id), "EN 1990", ClauseId::new("EN 1990", "§6.4", "actions"), member_subject(member, "id"), copy("Actions without an effect on the member", "Einwirkungen ohne Wirkung auf das Bauteil"))
            .evidence_only(CheckStatus::UnverifiedBasis)
            .annex(document.annex)
            .explanation(copy(
                format!("Member '{}' has no effect row for: {listed}. The combinations count these actions as zero, so the design effect can be too small.", member.id),
                format!("Bauteil '{}' hat keine Wirkungszeile für: {listed}. Die Kombinationen setzen diese Einwirkungen mit null an, der Bemessungswert kann also zu klein sein.", member.id),
            ))
            .remedy(Remedy::advisory(
                SubjectRef::new(&member.id, "effects", member_label(member)),
                copy(format!("Enter the influence of {listed} on '{}'; enter 0 for an action that does not reach the member.", member.id), format!("Die Wirkung von {listed} auf '{}' eintragen; 0 für eine Einwirkung, die das Bauteil nicht erreicht.", member.id)),
            ))
            .build(),
    );
}

/// 0️⃣ Names the actions that reach the member with a magnitude of 0: an entered influence shows that the action exists, so its missing magnitude leaves the combinations open.
pub(super) fn push_zero_actions(report: &mut CheckReport, document: &En1990Snapshot, member: &Member) {
    let reached: std::collections::BTreeSet<&str> = document.effects.iter().filter(|effect| effect.member_id == member.id && effect.influence != 0.0).map(|effect| effect.action_id.as_str()).collect();
    let permanents = document.permanents.iter().map(|action| ("permanents", "gk", &action.id, action.gk));
    let variables = document.variables.iter().map(|action| ("variables", "qk", &action.id, action.qk));
    let accidentals = document.accidentals.iter().map(|action| ("accidentals", "ad", &action.id, action.ad));
    let seismics = document.seismics.iter().map(|action| ("seismics", "aEk", &action.id, action.a_ek));
    let zero: Vec<_> = permanents.chain(variables).chain(accidentals).chain(seismics).filter(|(_, _, id, value)| *value == 0.0 && reached.contains(id.as_str())).collect();
    if zero.is_empty() {
        return;
    }
    let listed = zero.iter().map(|(_, _, id, _)| id.as_str()).collect::<Vec<_>>().join(", ");
    let fields = zero.iter().map(|(table, field, id, _)| (SubjectRef::new(&member.id, format!("{table}[id={id}].{field}"), member_label(member)), copy(format!("Enter the magnitude of {id}, or set its influence on '{}' to 0.", member.id), format!("Die Größe von {id} eintragen oder ihren Einfluss auf '{}' auf 0 setzen.", member.id)))).collect();
    report.push(missing_input(
        format!("en1990.actions.zero.{}", member.id),
        "EN 1990",
        ClauseId::new("EN 1990", "§6.4", "actions"),
        copy("Actions with the magnitude 0", "Einwirkungen mit der Größe 0"),
        document.annex,
        CheckStatus::UnverifiedBasis,
        fields,
        copy(format!("These actions reach member '{}', but their magnitude is 0: {listed}. The combinations count them as zero.", member.id), format!("Diese Einwirkungen erreichen Bauteil '{}', ihre Größe ist aber 0: {listed}. Die Kombinationen setzen sie mit null an.", member.id)),
    ));
}

/// 🈳️ A member without any acting effect: not applicable when the entries say so, open while an entry of a declared action is missing or 0.
pub(super) fn push_member_without_actions(report: &mut CheckReport, document: &En1990Snapshot, member: &Member, open: &[OpenAction]) {
    let id = format!("en1990.actions.{}", member.id);
    let clause = ClauseId::new("EN 1990", "§6.4", "actions");
    let title = copy("Member actions", "Bauteilwirkungen");
    if !open.is_empty() {
        let text = copy(format!("No action with an effect on member '{}' is known, so no combination is verified.", member.id), format!("Für Bauteil '{}' ist keine Einwirkung mit einer Wirkung bekannt, deshalb ist keine Kombination nachgewiesen.", member.id));
        return report.push(missing_input(id, "EN 1990", clause, title, document.annex, CheckStatus::UnverifiedBasis, open.iter().map(|action| (action.field.clone(), action.action.clone())).collect(), name_open_actions(open, text)));
    }
    report.push(not_applicable(
        id,
        "EN 1990",
        clause,
        member_subject(member, "rdStr"),
        title,
        document.annex,
        copy(
            format!("Member '{}' has no action with a non-zero effect; the combination checks are not assessed.", member.id),
            format!("Bauteil '{}' hat keine Einwirkung mit nichtverschwindender Wirkung; die Kombinationsnachweise werden nicht bewertet.", member.id),
        ),
    ));
}
//#endregion 🔖️ComplianceReport
