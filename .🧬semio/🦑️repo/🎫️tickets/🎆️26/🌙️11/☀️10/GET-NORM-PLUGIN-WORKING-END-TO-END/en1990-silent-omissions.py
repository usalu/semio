import os,pathlib,json,sys,re
R=pathlib.Path(sys.argv[1]); A=R/os.environ["A"]; I=A/"🧬️schema/💡️inferences"
def ed(p,*prs):
    s=p.read_text()
    for o,n in prs:
        assert s.count(o)==1,(p.parent.name,s.count(o),o[:90]); s=s.replace(o,n)
    p.write_text(s)
ed(I/"🧰️report-helpers/🦀️.rs",("pub(super) fn not_applicable(id: String",'''/// 🕳️ A check that cannot be carried out because an input is missing: reported under its own id with the verdict `status` and one remedy per missing field, so that it never disappears without a notice.
pub(super) fn missing_input(id: String, part: &str, clause: ClauseId, title: LocalizedCopy, annex: AnnexChoice, status: CheckStatus, fields: Vec<(SubjectRef, LocalizedCopy)>, explanation: LocalizedCopy) -> CheckResult {
    let builder = CheckResult::assess(id, part, clause, fields[0].0.clone(), title).evidence_only(status).annex(annex).explanation(explanation);
    fields.into_iter().fold(builder, |builder, (subject, action)| builder.remedy(Remedy::advisory(subject, action))).build()
}

pub(super) fn not_applicable(id: String'''))
r=I/"🚆️rail-and-frame-sls/🦀️.rs"
ed(r,('''    if speed <= 0.0 {
        return;
    }
    let annex = document.annex;
    let label = member_label(member);
''','''    let annex = document.annex;
    let label = member_label(member);
    let field = |name: &str| SubjectRef::new(&sls.id, format!("bridgeSls[id={}].{name}", sls.id), member_label(member));
    let row = |key: &str| format!("en1990.a2.rail-{key}.{}.{}", member.id, sls.id);
    let clause = |clause: &'static str| ClauseId::new("EN 1990", clause, clause);
    if speed <= 0.0 {
        return report.push(missing_input(
            row("speed"),
            RAIL_PART,
            clause("A2.4.4"),
            copy("Serviceability of the deck by line speed", "Gebrauchstauglichkeit des Decks nach Streckengeschwindigkeit"),
            annex,
            CheckStatus::UnverifiedBasis,
            vec![(field("lineSpeed"), copy("Enter the maximum line speed.", "Die Höchstgeschwindigkeit der Strecke eintragen."))],
            copy("No line speed is entered: track twist, deck acceleration, the need for a dynamic analysis, resonance and end rotation by line speed are not verified.", "Es ist keine Streckengeschwindigkeit eingetragen: Gleisverwindung, Deckbeschleunigung, die Notwendigkeit einer dynamischen Berechnung, Resonanz und Endverdrehung nach Streckengeschwindigkeit sind nicht nachgewiesen."),
        ));
    }
    let unentered = |key: &str, section: &'static str, name: &str, title: (&'static str, &'static str)| {
        missing_input(row(key), RAIL_PART, clause(section), copy(title.0, title.1), annex, CheckStatus::UnverifiedBasis, vec![(field(name), copy("Enter the computed value.", "Den berechneten Wert eintragen."))], copy("A line speed is entered, but the value of the deck is 0 or not entered. The check is not carried out.", "Eine Streckengeschwindigkeit ist eingetragen, der Wert des Decks ist aber 0 oder nicht eingetragen. Der Nachweis wird nicht geführt."))
    };
'''),
('''    if sls.track_gauge > 0.0 && sls.deck_twist != 0.0 {''','''    let twist_title = ("Track twist by line speed", "Gleisverwindung nach Streckengeschwindigkeit");
    if sls.deck_twist == 0.0 {
        report.push(unentered("twist", "A2.4.4.2.2", "deckTwist", twist_title));
    } else if sls.track_gauge <= 0.0 {
        report.push(missing_input(
            row("twist"),
            RAIL_PART,
            clause("A2.4.4.2.2"),
            copy(twist_title.0, twist_title.1),
            annex,
            CheckStatus::UnverifiedBasis,
            vec![(field("trackGauge"), copy("Enter the track gauge.", "Die Spurweite eintragen."))],
            copy(format!("The deck twist θ = {:.5} rad cannot be compared with the limit by line speed, because no track gauge is entered.", sls.deck_twist), format!("Die Deckverwindung θ = {:.5} rad kann nicht mit der Grenze nach Streckengeschwindigkeit verglichen werden, weil keine Spurweite eingetragen ist.", sls.deck_twist)),
        ));
    } else {'''),
('''            ("Track twist by line speed", "Gleisverwindung nach Streckengeschwindigkeit"),
            twist,''','''            twist_title,
            twist,'''),
('''    let dynamics = (
        format!("verified''','''    let track = if sls.ballast_depth > 0.0 { ("ballasted track", "Schotterbett") } else { ("slab track, because no ballast depth is entered", "feste Fahrbahn, weil keine Schotterhöhe eingetragen ist") };
    let dynamics = (
        format!("limit for {}; verified'''),
('''        format!("nachgewiesen bis''','''        format!("Grenze für {}; nachgewiesen bis'''),
('''modal mass {:.0} kg at {:.2} Hz", speed * margin,''','''modal mass {:.0} kg at {:.2} Hz", track.0, speed * margin,'''),
('''modale Masse {:.0} kg bei {:.2} Hz", speed * margin,''','''modale Masse {:.0} kg bei {:.2} Hz", track.1, speed * margin,'''),
('''    if sls.deck_acceleration != 0.0 {
        limit("acceleration", "A2.4.4.2.1", "deckAcceleration", ("Vertical deck acceleration by track kind", "Vertikale Deckbeschleunigung nach Gleisart"),''','''    let acceleration_title = ("Vertical deck acceleration by track kind", "Vertikale Deckbeschleunigung nach Gleisart");
    if sls.deck_acceleration == 0.0 {
        report.push(unentered("acceleration", "A2.4.4.2.1", "deckAcceleration", acceleration_title));
    } else {
        limit("acceleration", "A2.4.4.2.1", "deckAcceleration", acceleration_title,'''),
('''    if sls.end_rotation != 0.0 {''','''    let rotation_title = ("Deck end rotation by line speed", "Endverdrehung des Decks nach Streckengeschwindigkeit");
    if sls.end_rotation == 0.0 {
        report.push(unentered("end-rotation", "A2.4.4.2.3", "endRotation", rotation_title));
    } else {'''),
('''"endRotation", ("Deck end rotation by line speed", "Endverdrehung des Decks nach Streckengeschwindigkeit"), sls''','''"endRotation", rotation_title, sls'''),
('''        if height <= 0.0 || drift == 0.0 {
            continue;
        }
''','''        let row = format!("en1990.a14.{key}.{}", member.id);
        let clause = ClauseId::new("EN 1990", "A1.4.3", "A1.4.3");
        if drift == 0.0 {
            report.push(if height <= 0.0 {
                not_applicable(row, "EN 1990 Annex A", clause, member_subject(member, field), copy(title.0, title.1), annex, copy("No height and no horizontal displacement are entered.", "Es sind weder eine Höhe noch eine Horizontalverschiebung eingetragen."))
            } else {
                missing_input(row, "EN 1990 Annex A", clause, copy(title.0, title.1), annex, CheckStatus::UnverifiedBasis, vec![(member_subject(member, field), copy("Enter the computed horizontal displacement.", "Die berechnete Horizontalverschiebung eintragen."))], copy("A height is entered, but the horizontal displacement is 0 or not entered. The check is not carried out.", "Eine Höhe ist eingetragen, die Horizontalverschiebung ist aber 0 oder nicht eingetragen. Der Nachweis wird nicht geführt."))
            });
            continue;
        }
        if height <= 0.0 {
            report.push(missing_input(
                row,
                "EN 1990 Annex A",
                clause,
                copy(title.0, title.1),
                annex,
                CheckStatus::Fail,
                vec![(member_subject(member, height_field), copy("Enter the height the displacement refers to.", "Die Höhe eintragen, auf die sich die Verschiebung bezieht."))],
                copy(format!("The horizontal displacement of {:.1} mm cannot be verified, because its height is missing.", drift * 1000.0), format!("Die Horizontalverschiebung von {:.1} mm kann nicht nachgewiesen werden, weil ihre Höhe fehlt.", drift * 1000.0)),
            ));
            continue;
        }
'''),
('for (key, field, height, drift, id, title) in [','for (key, field, height_field, height, drift, id, title) in ['),
('("frame-drift", "frameDrift", member','("frame-drift", "frameDrift", "frameHeight", member'),
('("storey-drift", "storeyDrift", member','("storey-drift", "storeyDrift", "storeyHeight", member'),
('''    let annex = document.annex;
    if sls.natural_frequency <= 0.0 || sls.deck_mass <= 0.0 || member.span <= 0.0 {
        return;
    }
    let Some(modes) = rail_dynamics::DeckModes::compute(member.span, sls.deck_mass, sls.natural_frequency) else { return };
''','''    let annex = document.annex;
    let field = |name: &str| SubjectRef::new(&sls.id, format!("bridgeSls[id={}].{name}", sls.id), member_label(member));
    let unverified = |fields: Vec<(SubjectRef, LocalizedCopy)>, explanation: LocalizedCopy| {
        missing_input(format!("en1990.a2.rail-resonance.{}.{}", member.id, sls.id), RAIL_PART, ClauseId::new("EN 1990", "A2.4.4.2.1", "A2.4.4.2.1"), copy("Resonance: computed deck acceleration", "Resonanz: berechnete Deckbeschleunigung"), annex, CheckStatus::UnverifiedBasis, fields, explanation)
    };
    let missing: Vec<_> = [
        (sls.natural_frequency, field("naturalFrequency"), copy("Enter the natural frequency n0 of the deck.", "Die Eigenfrequenz n0 des Decks eintragen."), ("natural frequency", "Eigenfrequenz")),
        (sls.deck_mass, field("deckMass"), copy("Enter the deck mass per length.", "Die Deckmasse je Meter eintragen."), ("deck mass", "Deckmasse")),
        (member.span, member_subject(member, "span"), copy("Enter the span of the member.", "Die Stützweite des Bauteils eintragen."), ("span", "Stützweite")),
    ]
    .into_iter()
    .filter(|(value, ..)| !(*value > 0.0))
    .collect();
    if !missing.is_empty() {
        let names = |german: bool| missing.iter().map(|(.., name)| if german { name.1 } else { name.0 }).collect::<Vec<_>>().join(", ");
        let explanation = copy(format!("A dynamic analysis is required, but the resonance cannot be estimated. Missing: {}.", names(false)), format!("Eine dynamische Berechnung ist erforderlich, die Resonanz kann aber nicht abgeschätzt werden. Es fehlt: {}.", names(true)));
        return report.push(unverified(missing.into_iter().map(|(_, subject, action, _)| (subject, action)).collect(), explanation));
    }
    let indeterminate = || unverified(vec![(field("naturalFrequency"), copy("Check the natural frequency, the deck mass and the span, or verify the resonance separately.", "Eigenfrequenz, Deckmasse und Stützweite prüfen oder die Resonanz gesondert nachweisen."))], copy("A dynamic analysis is required, but the resonance estimate gives no result for the entered deck.", "Eine dynamische Berechnung ist erforderlich, die Resonanzabschätzung liefert für das eingetragene Deck aber kein Ergebnis."));
    let Some(modes) = rail_dynamics::DeckModes::compute(member.span, sls.deck_mass, sls.natural_frequency) else { return report.push(indeterminate()) };
'''),
('verification, zeta) else { return };','verification, zeta) else { return report.push(indeterminate()) };'),
('''//#region 🔖️ComplianceReport
struct Limit''','''//#region 🔖️ComplianceReport
const RAIL_PART: &str = "EN 1990 Annex A2.4";

struct Limit'''))
m=I/"📐️material-geometry-analysis/🦀️.rs"
ed(m,('''    if member.material_strength_k <= 0.0 || member.material_partial_factor <= 0.0 {
        return;
    }
''','''    let title = ("Design value of a material property", "Bemessungswert einer Materialeigenschaft");
    let missing: Vec<_> = [
        (member.material_strength_k, "materialStrengthK", copy("Enter the characteristic strength X_k.", "Die charakteristische Festigkeit X_k eintragen."), "X_k"),
        (member.material_partial_factor, "materialPartialFactor", copy("Enter the partial factor γ_m of the material.", "Den Teilsicherheitsbeiwert γ_m des Materials eintragen."), "γ_m"),
    ]
    .into_iter()
    .filter(|(value, ..)| !(*value > 0.0))
    .collect();
    if !missing.is_empty() {
        let names = missing.iter().map(|(.., name)| *name).collect::<Vec<_>>().join(", ");
        let (row, clause) = (format!("en1990.e10.material.{}", member.id), ClauseId::new("EN 1990", "§4.2", "§4.2"));
        if member.material_design_strength > 0.0 {
            let explanation = copy(format!("The declared X_d = {:.2} MPa cannot be verified. Missing: {names}.", member.material_design_strength / 1e6), format!("Das angesetzte X_d = {:.2} MPa kann nicht nachgewiesen werden. Es fehlt: {names}.", member.material_design_strength / 1e6));
            report.push(missing_input(row, PART, clause, copy(title.0, title.1), document.annex, CheckStatus::Fail, missing.into_iter().map(|(_, field, action, _)| (subject(member, field), action)).collect(), explanation));
        } else if missing.len() == 1 {
            let explanation = copy(format!("The material data are incomplete, so X_d is not computed. Missing: {names}."), format!("Die Materialangaben sind unvollständig, X_d wird deshalb nicht berechnet. Es fehlt: {names}."));
            report.push(missing_input(row, PART, clause, copy(title.0, title.1), document.annex, CheckStatus::UnverifiedBasis, missing.into_iter().map(|(_, field, action, _)| (subject(member, field), action)).collect(), explanation));
        } else {
            report.push(not_applicable(row, PART, clause, subject(member, "materialDesignStrength"), copy(title.0, title.1), document.annex, copy("No material values are entered for this member.", "Für dieses Bauteil sind keine Materialwerte eingetragen.")));
        }
        return;
    }
'''),
('"materialDesignStrength", ("Design value of a material property", "Bemessungswert einer Materialeigenschaft"));','"materialDesignStrength", title);'),
('''    if member.nominal_dimension <= 0.0 || member.dimension_tolerance == 0.0 {
        return;
    }
''','''    let title = ("Design value of a geometrical quantity", "Bemessungswert einer geometrischen Größe");
    let (row, clause) = (format!("en1990.e11.geometry.{}", member.id), ClauseId::new("EN 1990", "§4.3", "§4.3"));
    if member.nominal_dimension <= 0.0 {
        if member.design_dimension > 0.0 || member.dimension_tolerance != 0.0 {
            report.push(missing_input(row, PART, clause, copy(title.0, title.1), document.annex, CheckStatus::Fail, vec![(subject(member, "nominalDimension"), copy("Enter the nominal dimension a_nom.", "Das Nennmaß a_nom eintragen."))], copy("A design dimension or a tolerance is entered, but the nominal dimension a_nom is missing, so a_d cannot be verified.", "Ein Bemessungsmaß oder eine Abweichung ist eingetragen, das Nennmaß a_nom fehlt aber; a_d kann nicht nachgewiesen werden.")));
        } else {
            report.push(not_applicable(row, PART, clause, subject(member, "nominalDimension"), copy(title.0, title.1), document.annex, copy("No dimensions with a deviation are entered for this member.", "Für dieses Bauteil sind keine Maße mit Abweichung eingetragen.")));
        }
        return;
    }
    if member.dimension_tolerance == 0.0 {
        report.push(missing_input(row, PART, clause, copy(title.0, title.1), document.annex, CheckStatus::UnverifiedBasis, vec![(subject(member, "dimensionTolerance"), copy("Enter the deviation Δa.", "Die Abweichung Δa eintragen."))], copy("A nominal dimension is entered, but the deviation Δa is 0 or not entered. The design dimension is not verified.", "Ein Nennmaß ist eingetragen, die Abweichung Δa ist aber 0 oder nicht eingetragen. Das Bemessungsmaß ist nicht nachgewiesen.")));
        return;
    }
'''),
('"designDimension", ("Design value of a geometrical quantity", "Bemessungswert einer geometrischen Größe"));','"designDimension", title);'),
('    let alpha = member.member_alpha_cr;\n    if alpha <= 0.0 {\n        return;\n    }\n','''    let alpha = member.member_alpha_cr;
    if alpha <= 0.0 {
        let (row, clause) = (format!("en1990.e12.analysis.{}", member.id), ClauseId::new("EN 1990", "§5.1.1", "§5.1.1"));
        let title = copy("Analysis model against α_cr", "Berechnungsmodell gegenüber α_cr");
        return report.push(if member.second_order_analysis >= 0.5 {
            missing_input(row, PART, clause, title, document.annex, CheckStatus::UnverifiedBasis, vec![(subject(member, "memberAlphaCr"), copy("Enter the critical load factor α_cr.", "Den Verzweigungslastfaktor α_cr eintragen."))], copy("A second-order analysis is declared, but α_cr is not entered.", "Eine Berechnung nach Theorie 2. Ordnung ist angegeben, α_cr ist aber nicht eingetragen."))
        } else {
            not_applicable(row, PART, clause, subject(member, "memberAlphaCr"), title, document.annex, copy("No α_cr and no second-order analysis are entered. The document holds no axial force: enter α_cr if the member is in compression.", "Es sind weder α_cr noch eine Berechnung nach Theorie 2. Ordnung eingetragen. Das Dokument enthält keine Normalkraft: α_cr eintragen, wenn das Bauteil gedrückt ist."))
        });
    }
'''),
('CheckResult::assess(format!("en1990.{key}.{}", member.id), "EN 1990 §4-5",','CheckResult::assess(format!("en1990.{key}.{}", member.id), PART,'),
('//#region 🔖️ComplianceReport\nfn subject','//#region 🔖️ComplianceReport\nconst PART: &str = "EN 1990 §4-5";\n\nfn subject'))
s=I/"📏️serviceability-and-fatigue/🦀️.rs"
ed(s,('''    if ratio <= 0.0 || member.span <= 0.0 {''','''    if ratio > 0.0 && member.span <= 0.0 {
        let (status, explanation) = if value == 0.0 {
            (CheckStatus::UnverifiedBasis, copy(format!("A limit L/{ratio:.0} is entered, but the span is missing. The check is not carried out."), format!("Eine Grenze L/{ratio:.0} ist eingetragen, die Stützweite fehlt aber. Der Nachweis wird nicht geführt.")))
        } else {
            (CheckStatus::Fail, copy(format!("The deflection of {:.1} mm cannot be verified against L/{ratio:.0}, because the span is missing.", value * 1000.0), format!("Die Durchbiegung von {:.1} mm kann nicht gegen L/{ratio:.0} nachgewiesen werden, weil die Stützweite fehlt.", value * 1000.0)))
        };
        report.push(missing_input(id, "EN 1990 Annex A1.4", clause, copy(title.0, title.1), document.annex, status, vec![(member_subject(member, "span"), copy("Enter the span of the member.", "Die Stützweite des Bauteils eintragen."))], explanation));
        return;
    }
    if ratio <= 0.0 {'''))
b=next(I.glob("*working-life*"))/"🦀️.rs"
ed(b,('''    let subject = a2_subject(&sls.id, member, field);
''','''    let subject = a2_subject(&sls.id, member, field);
    if limit <= 0.0 && value == 0.0 && key == "acceleration" && document.structure_kind == semio_s_artifact_norm_en1990_model::StructureKind::Footbridge {
        return report.push(missing_input(format!("en1990.a2.{key}.{}.{}", member.id, sls.id), "EN 1990 Annex A2.4", ClauseId::new("EN 1990", format!("A{clause}"), clause), copy(title.0, title.1), document.annex, CheckStatus::UnverifiedBasis, vec![(subject, copy("Enter the computed deck acceleration.", "Die berechnete Deckbeschleunigung eintragen.")), (a2_subject(&sls.id, member, "deckAccelerationLimit"), copy("Enter the comfort limit of the deck acceleration.", "Die Komfortgrenze der Deckbeschleunigung eintragen."))], copy("The comfort of the footbridge is not verified: no deck acceleration and no limit are entered.", "Der Komfort der Fußgängerbrücke ist nicht nachgewiesen: Es sind weder eine Deckbeschleunigung noch eine Grenze eingetragen.")));
    }
    if limit <= 0.0 && value == 0.0 {
        return report.push(not_applicable(format!("en1990.a2.{key}.{}.{}", member.id, sls.id), "EN 1990 Annex A2.4", ClauseId::new("EN 1990", format!("A{clause}"), clause), subject, copy(title.0, title.1), document.annex, copy("No project limit and no value are entered for this optional check.", "Für diesen freiwilligen Nachweis sind weder eine Projektgrenze noch ein Wert eingetragen.")));
    }
'''),
('''    if sls.bridge_deflection_limit > 0.0 {
''','''    if sls.bridge_deflection_limit <= 0.0 && sls.bridge_deflection != 0.0 {
        report.push(missing_input(
            format!("en1990.a2.deflection.{}.{}", member.id, sls.id),
            "EN 1990 Annex A2.4",
            ClauseId::new("EN 1990", "A2.4.4.3", "2.4.4.3"),
            copy("Bridge vertical deflection", "Vertikale Brückendurchbiegung"),
            document.annex,
            CheckStatus::UnverifiedBasis,
            vec![(a2_subject(&sls.id, member, "bridgeDeflectionLimit"), copy("Enter the deflection limit of the bridge.", "Die Grenzdurchbiegung der Brücke eintragen."))],
            copy(format!("The deflection of {:.1} mm is not verified, because no limit is entered.", sls.bridge_deflection * 1000.0), format!("Die Durchbiegung von {:.1} mm ist nicht nachgewiesen, weil keine Grenze eingetragen ist.", sls.bridge_deflection * 1000.0)),
        ));
    } else {
'''))
g=I/"⛓️referential-integrity/🦀️.rs"
ed(g,('''/// 🔗 Referential integrity + unique''','''/// ♻️ A second row for something the evaluation reads only once: the later row would be dropped without a notice, so it fails.
fn push_ignored_row(report: &mut CheckReport, document: &En1990Snapshot, check_id: String, owner: &str, path: String, title: LocalizedCopy, explanation: LocalizedCopy, action: LocalizedCopy) {
    let subject = SubjectRef::new(owner, path, title.clone());
    report.push(missing_input(check_id, "EN 1990 integrity", ClauseId::new("EN 1990", "§2", "id"), title, document.annex, CheckStatus::Fail, vec![(subject, action)], explanation));
}

/// 🔗 Referential integrity + unique'''),
('''    for (i, effect) in document.effects.iter().enumerate() {
        let base = format!("effects[{i}]");
''','''    let mut influences = std::collections::BTreeSet::new();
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
'''),
('''    for sls in &document.bridge_sls {
        if !member_set''','''    let mut decks = std::collections::BTreeSet::new();
    for sls in &document.bridge_sls {
        if !decks.insert(sls.member_id.as_str()) {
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
        if !member_set'''))
a=next(I.glob("*annex-analyses"))/"🦀️.rs"
ed(a,('''    let form = match analysis_form(resistance, action) {
''','''    if analysis.second_action_mean != 0.0 {
        let action = SubjectRef::new(&analysis.id, format!("reliabilityAnalyses[id={}].secondActionSd", analysis.id), subject.label.clone());
        return report.push(missing_input(id, "EN 1990 Annex C", clause, title, document.annex, CheckStatus::Fail, vec![(action, copy("Enter the standard deviation σ_E2 of the second action, or set its mean to 0 if there is none.", "Die Standardabweichung σ_E2 der zweiten Einwirkung eintragen oder ihren Mittelwert auf 0 setzen, wenn es keine gibt."))], copy(format!("A second action with the mean {:.1} N is entered without a standard deviation. β without this action would be too large, so it is not computed.", analysis.second_action_mean), format!("Eine zweite Einwirkung mit dem Mittelwert {:.1} N ist ohne Standardabweichung eingetragen. β ohne diese Einwirkung wäre zu groß und wird deshalb nicht berechnet.", analysis.second_action_mean))));
    }
    let form = match analysis_form(resistance, action) {
'''))
c=I/"⚖️checks/📇️catalogue/🦀️.rs"
ed(c,('''    if let (Some(u), Some(height)) = (c.opt("u"), c.opt("height")) {
''','''    if let Some(u) = c.opt("u") {
        let height = c.n("height")?;
'''),('''    if let (Some(drift), Some(storey)) = (c.opt("u_storey"), c.opt("h_storey")) {
''','''    if let Some(drift) = c.opt("u_storey") {
        let storey = c.n("h_storey")?;
'''),('''    if let (Some(t), Some(v)) = (c.opt("twist"), c.opt("v_kmh")) {
''','''    if let Some(t) = c.opt("twist") {
        let v = c.n("v_kmh")?;
'''),('''    if let (Some(delta), Some(span)) = (c.opt("deflection"), c.opt("span")) {
''','''    if let Some(delta) = c.opt("deflection") {
        let span = c.n("span")?;
'''))
ed(g,("        if !decks.insert(sls.member_id.as_str()) {","        if document.structure_kind.is_bridge() && !decks.insert(sls.member_id.as_str()) {"))
FX=A/"🧪️tests/🧫️fixtures/🚦️check-outcome"
def fixture(name,source,change):
    raw=(FX/source/"🔣️.json").read_text(); d=json.loads(raw); change(d)
    indent=2 if raw.startswith("{\n  ") else None
    (FX/name).mkdir(exist_ok=True); (FX/name/"🔣️.json").write_text(json.dumps(d,ensure_ascii=False,indent=indent)+("\n" if raw.endswith("\n") else ""))
def rail(d):
    d["bridgeSls"][0].update(lineSpeed=250.0,trackGauge=0.0,deckTwist=0.002,deckMass=0.0,naturalFrequency=5.0,deckAcceleration=0.0,endRotation=0.0,bridgeDeflection=0.01,bridgeDeflectionLimit=0.0)
    d["members"][0]["span"]=20.0
def building(d):
    d["structureKind"]="building"
    m=d["members"][0]; m.update(span=0.0,deflectionLimitRatio=300.0,deflectionLimitRatioW3=300.0,deflectionW1=0.01,deflectionW2=0.0,deflectionW3=0.0,precamber=0.0,frameHeight=0.0,frameDrift=0.02,storeyHeight=3.5,storeyDrift=0.0,materialStrengthK=355e6,materialPartialFactor=0.0,materialDesignStrength=300e6,nominalDimension=0.0,dimensionTolerance=0.005,designDimension=0.302)
    m.update(memberAlphaCr=0.0,secondOrderAnalysis=1.0); next(a for a in d["variables"] if any(e["actionId"]==a["id"] and e["influence"] for e in d["effects"]))["qk"]=0.0
    d["fatigueSpectra"][0]["detailCategory"]=0.0; d["testSeries"][0]["required"]=0.0
    d["reliabilityAnalyses"][0].update(secondActionMean=50000.0,secondActionSd=0.0)
def repeated(d):
    d["effects"].append(dict(d["effects"][0])); d["bridgeSls"].append({**d["bridgeSls"][0],"id":"bri-2"})
fixture("missing-inputs-rail","bridge-sls-pass",rail); fixture("missing-inputs-building","annex-all-pass",building); fixture("repeated-rows","bridge-sls-pass",repeated)
doc=lambda n: json.loads((FX/n/"🔣️.json").read_text())
B,Rp=doc("missing-inputs-building"),doc("repeated-rows"); an=B["reliabilityAnalyses"][0]["id"]; last=len(Rp["effects"])-1
rows=[("bridge-sls-pass","a2.rail-speed.beam-B1.bri-1","unverifiedBasis")]+[("missing-inputs-rail",f"a2.{k}.beam-B1.bri-1",s) for k,s in (("rail-twist","unverifiedBasis"),("rail-resonance","unverifiedBasis"),("rail-acceleration","unverifiedBasis"),("rail-end-rotation","unverifiedBasis"),("deflection","unverifiedBasis"))]
rows+=[("missing-inputs-building",f"{k}.beam-B1",s) for k,s in (("e10.material","fail"),("e11.geometry","fail"),("a14.deflection","fail"),("a14.deflection-w3","unverifiedBasis"),("a14.frame-drift","fail"),("a14.storey-drift","unverifiedBasis"))]+[("missing-inputs-building",f"annex-c.form.{an}","fail")]
rows+=[("missing-inputs-building",c,"unverifiedBasis") for c in ("e12.analysis.beam-B1","actions.zero.beam-B1","fat.damage.beam-B1",f"annex-d.{B['testSeries'][0]['id']}")]
rows+=[("🚄️rail-and-overrides/override-psi0-de",f"{c}.beam-B1","notApplicable") for c in ("e10.material","e11.geometry","e12.analysis")]
rows+=[("repeated-rows",f"integrity.effects.{last}.repeated","fail"),("repeated-rows","integrity.bridgeSls.bri-2.repeated","fail")]
ft=A/"🧪️tests/🚦️check-outcome-en1990-1/🥒️.feature"; s=ft.read_text(); assert s.endswith("|\n")
ft.write_text(s+"".join(f"      | {'fail' if v=='fail' else 'pass'}-mis-{i:02} | shared://{n if '/' in n else '🚦️check-outcome/'+n}/🔣️.json | en1990.{c} | {v} | 0 | 1e-6 |\n" for i,(n,c,v) in enumerate(rows,1)))
o=A/"🔮️oracles/🚦️check-outcome/🐍️.py"
ed(o,('''def evaluate(doc):
''','''def rail_dynamic(span, frequency, speed):
    """🚆️ Whether a dynamic analysis is required: above 200 km/h, or outside the span range 4 m to 100 m or the frequency band of Fig. 6.10."""
    if speed > 200.0 or not 4.0 <= span <= 100.0:
        return True
    return not (80.0 / span if span <= 20.0 else 23.58 * span**-0.592) <= frequency <= 94.76 * span**-0.748


def missing_inputs(doc):
    """🕳️ The checks that an absent input prevents, with the status they report instead of a comparison: fail for a contradiction, unverifiedBasis for partly entered data, notApplicable when nothing is entered."""
    rows, kind = {}, doc["structureKind"]
    decks = {}
    for sls in doc["bridgeSls"] if kind != "building" else []:
        if sls["memberId"] in decks:
            rows[f"en1990.integrity.bridgeSls.{sls['id']}.repeated"] = "fail"
        decks.setdefault(sls["memberId"], sls)
    seen = set()
    for index, effect in enumerate(doc["effects"]):
        pair = (effect["memberId"], effect["actionId"])
        if pair in seen:
            rows[f"en1990.integrity.effects.{index}.repeated"] = "fail"
        seen.add(pair)
    for m in doc["members"]:
        mid, sls = m["id"], decks.get(m["id"])
        if sls and sls["bridgeDeflection"] != 0 and sls["bridgeDeflectionLimit"] <= 0:
            rows[f"en1990.a2.deflection.{mid}.{sls['id']}"] = "unverifiedBasis"
        if sls and kind == "railBridge" and sls["lineSpeed"] <= 0:
            rows[f"en1990.a2.rail-speed.{mid}.{sls['id']}"] = "unverifiedBasis"
        elif sls and kind == "railBridge":
            for key, field in (("twist", "deckTwist"), ("acceleration", "deckAcceleration"), ("end-rotation", "endRotation")):
                if sls[field] == 0:
                    rows[f"en1990.a2.rail-{key}.{mid}.{sls['id']}"] = "unverifiedBasis"
            if sls["deckTwist"] != 0 and sls["trackGauge"] <= 0:
                rows[f"en1990.a2.rail-twist.{mid}.{sls['id']}"] = "unverifiedBasis"
            if min(sls["naturalFrequency"], sls["deckMass"], m["span"]) <= 0 and rail_dynamic(m["span"], sls["naturalFrequency"], sls["lineSpeed"]):
                rows[f"en1990.a2.rail-resonance.{mid}.{sls['id']}"] = "unverifiedBasis"
        for key, height, drift in (("frame-drift", "frameHeight", "frameDrift"), ("storey-drift", "storeyHeight", "storeyDrift")) if kind == "building" else ():
            if m[drift] != 0 and m[height] <= 0:
                rows[f"en1990.a14.{key}.{mid}"] = "fail"
            elif m[drift] == 0:
                rows[f"en1990.a14.{key}.{mid}"] = "unverifiedBasis" if m[height] > 0 else "notApplicable"
        net = m["deflectionW1"] + m["deflectionW2"] + m["deflectionW3"] - m["precamber"]
        for key, ratio, value in (("deflection", "deflectionLimitRatio", net), ("deflection-w3", "deflectionLimitRatioW3", m["deflectionW3"])):
            if m["span"] <= 0 and m[ratio] > 0:
                rows[f"en1990.a14.{key}.{mid}"] = "fail" if value != 0 else "unverifiedBasis"
        absent = [m[field] <= 0 for field in ("materialStrengthK", "materialPartialFactor")]
        if any(absent) and m["materialDesignStrength"] > 0:
            rows[f"en1990.e10.material.{mid}"] = "fail"
        elif any(absent):
            rows[f"en1990.e10.material.{mid}"] = "notApplicable" if all(absent) else "unverifiedBasis"
        if m["nominalDimension"] <= 0 and (m["designDimension"] > 0 or m["dimensionTolerance"] != 0):
            rows[f"en1990.e11.geometry.{mid}"] = "fail"
        elif m["nominalDimension"] <= 0:
            rows[f"en1990.e11.geometry.{mid}"] = "notApplicable"
        elif m["dimensionTolerance"] == 0:
            rows[f"en1990.e11.geometry.{mid}"] = "unverifiedBasis"
        if m["memberAlphaCr"] <= 0:
            rows[f"en1990.e12.analysis.{mid}"] = "unverifiedBasis" if m["secondOrderAnalysis"] >= 0.5 else "notApplicable"
        reached = {effect["actionId"] for effect in doc["effects"] if effect["memberId"] == mid and effect["influence"] != 0}
        if any(action[size] == 0 and action["id"] in reached for table, size in (("permanents", "gk"), ("variables", "qk"), ("accidentals", "ad"), ("seismics", "aEk")) for action in doc[table]):
            rows[f"en1990.actions.zero.{mid}"] = "unverifiedBasis"
        if any(bin["memberId"] == mid and bin["detailCategory"] <= 0 for bin in doc["fatigueSpectra"]):
            rows[f"en1990.fat.damage.{mid}"] = "unverifiedBasis"
        if sls and kind == "footbridge" and sls["deckAcceleration"] == 0 and sls["deckAccelerationLimit"] <= 0:
            rows[f"en1990.a2.acceleration.{mid}.{sls['id']}"] = "unverifiedBasis"
    for analysis in doc["reliabilityAnalyses"]:
        if analysis["secondActionMean"] != 0 and analysis["secondActionSd"] <= 0:
            rows[f"en1990.annex-c.form.{analysis['id']}"] = "fail"
        elif min(analysis["resistanceSd"], analysis["actionSd"]) < 0:
            rows[f"en1990.annex-c.form.{analysis['id']}"] = "unverifiedBasis"
    for series in doc["testSeries"]:
        if series["required"] <= 0 or series["sampleSize"] < 3 and series["variationKnown"] <= 0:
            rows[f"en1990.annex-d.{series['id']}"] = "unverifiedBasis"
    if doc["referencePeriodYears"] <= 0:
        rows["en1990.annex-c.beta"] = "unverifiedBasis"
    return rows


def evaluate(doc):
'''),('''    for key, value in rows.items():
        verdict = STATUS.get''','''    for key, status in missing_inputs(doc).items():
        rows[key], STATUS[key] = 0.0, status
    for key, value in rows.items():
        verdict = STATUS.get'''))
t=I/"🧪️tests/🔬️compliance-report/🦀️.rs"; s=t.read_text()
t.write_text(s.rstrip("\n")+'''

fn missing_input_document(name: &str) -> En1990Snapshot {
    let path = fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚦️check-outcome").join(name).join("🔣️.json");
    serde_json::from_str(&std::fs::read_to_string(&path).expect("fixture")).expect("document")
}

fn assert_reported(doc: &En1990Snapshot, id: &str, status: CheckStatus, fields: &[&str]) {
    let report = evaluate(doc);
    let rows: Vec<_> = report.checks.iter().filter(|check| check.id == id).collect();
    assert_eq!(rows.len(), 1, "{id} must be reported exactly once");
    assert_eq!(rows[0].status, status, "{id}");
    assert!(!rows[0].explanation.en.is_empty() && !rows[0].explanation.de.is_empty() && rows[0].explanation.en != rows[0].explanation.de, "{id} explains itself in both languages");
    let named: Vec<&str> = rows[0].remedies.iter().map(|remedy| remedy.target.path.rsplit('.').next().unwrap_or_default()).collect();
    assert_eq!(named, fields, "{id} names the missing fields");
    assert!(rows[0].remedies.iter().all(|remedy| !remedy.action.en.is_empty() && remedy.action.en != remedy.action.de), "{id} has a remedy in both languages");
}

#[test]
fn a_rail_bridge_without_a_line_speed_says_so() {
    assert_reported(&missing_input_document("bridge-sls-pass"), "en1990.a2.rail-speed.beam-B1.bri-1", CheckStatus::UnverifiedBasis, &["lineSpeed"]);
}

#[test]
fn a_required_resonance_estimate_without_its_inputs_is_reported() {
    let mut doc = missing_input_document("missing-inputs-rail");
    let id = "en1990.a2.rail-resonance.beam-B1.bri-1";
    assert_reported(&doc, id, CheckStatus::UnverifiedBasis, &["deckMass"]);
    doc.bridge_sls[0].natural_frequency = 0.0;
    doc.members[0].span = 0.0;
    assert_reported(&doc, id, CheckStatus::UnverifiedBasis, &["naturalFrequency", "deckMass", "span"]);
}

#[test]
fn rail_values_without_a_gauge_or_with_zero_are_reported() {
    let doc = missing_input_document("missing-inputs-rail");
    assert_reported(&doc, "en1990.a2.rail-twist.beam-B1.bri-1", CheckStatus::UnverifiedBasis, &["trackGauge"]);
    for (key, field) in [("acceleration", "deckAcceleration"), ("end-rotation", "endRotation")] {
        assert_reported(&doc, &format!("en1990.a2.rail-{key}.beam-B1.bri-1"), CheckStatus::UnverifiedBasis, &[field]);
    }
}

#[test]
fn a_bridge_deflection_without_a_limit_is_reported() {
    assert_reported(&missing_input_document("missing-inputs-rail"), "en1990.a2.deflection.beam-B1.bri-1", CheckStatus::UnverifiedBasis, &["bridgeDeflectionLimit"]);
}

#[test]
fn a_declared_design_strength_without_its_basis_fails() {
    let mut doc = missing_input_document("missing-inputs-building");
    let id = "en1990.e10.material.beam-B1";
    assert_reported(&doc, id, CheckStatus::Fail, &["materialPartialFactor"]);
    doc.members[0].material_strength_k = 0.0;
    assert_reported(&doc, id, CheckStatus::Fail, &["materialStrengthK", "materialPartialFactor"]);
    doc.members[0].material_design_strength = 0.0;
    assert_reported(&doc, id, CheckStatus::NotApplicable, &[]);
    doc.members[0].material_strength_k = 355.0e6;
    assert_reported(&doc, id, CheckStatus::UnverifiedBasis, &["materialPartialFactor"]);
}

#[test]
fn a_design_dimension_without_a_nominal_one_fails() {
    let mut doc = missing_input_document("missing-inputs-building");
    assert_reported(&doc, "en1990.e11.geometry.beam-B1", CheckStatus::Fail, &["nominalDimension"]);
    doc.members[0].nominal_dimension = 0.3;
    doc.members[0].dimension_tolerance = 0.0;
    assert_reported(&doc, "en1990.e11.geometry.beam-B1", CheckStatus::UnverifiedBasis, &["dimensionTolerance"]);
    doc.members[0].nominal_dimension = 0.0;
    doc.members[0].design_dimension = 0.0;
    assert_reported(&doc, "en1990.e11.geometry.beam-B1", CheckStatus::NotApplicable, &[]);
}

#[test]
fn a_drift_without_its_height_fails_and_a_height_without_drift_stays_open() {
    let mut doc = missing_input_document("missing-inputs-building");
    assert_reported(&doc, "en1990.a14.frame-drift.beam-B1", CheckStatus::Fail, &["frameHeight"]);
    assert_reported(&doc, "en1990.a14.storey-drift.beam-B1", CheckStatus::UnverifiedBasis, &["storeyDrift"]);
    doc.members[0].storey_height = 0.0;
    assert_reported(&doc, "en1990.a14.storey-drift.beam-B1", CheckStatus::NotApplicable, &[]);
}

#[test]
fn a_deflection_without_a_span_fails() {
    let doc = missing_input_document("missing-inputs-building");
    assert_reported(&doc, "en1990.a14.deflection.beam-B1", CheckStatus::Fail, &["span"]);
    assert_reported(&doc, "en1990.a14.deflection-w3.beam-B1", CheckStatus::UnverifiedBasis, &["span"]);
}

#[test]
fn a_second_action_without_scatter_fails() {
    let doc = missing_input_document("missing-inputs-building");
    assert_reported(&doc, &format!("en1990.annex-c.form.{}", doc.reliability_analyses[0].id), CheckStatus::Fail, &["secondActionSd"]);
}

#[test]
fn a_second_order_analysis_without_alpha_cr_stays_open_and_neither_is_not_applicable() {
    let mut doc = missing_input_document("missing-inputs-building");
    assert_reported(&doc, "en1990.e12.analysis.beam-B1", CheckStatus::UnverifiedBasis, &["memberAlphaCr"]);
    doc.members[0].second_order_analysis = 0.0;
    assert_reported(&doc, "en1990.e12.analysis.beam-B1", CheckStatus::NotApplicable, &[]);
}

#[test]
fn an_action_that_reaches_the_member_with_the_magnitude_zero_is_named() {
    let mut doc = missing_input_document("missing-inputs-building");
    assert_reported(&doc, "en1990.actions.zero.beam-B1", CheckStatus::UnverifiedBasis, &["qk"]);
    doc.effects.iter_mut().for_each(|effect| effect.influence = 0.0);
    assert!(evaluate(&doc).checks.iter().all(|check| check.id != "en1990.actions.zero.beam-B1"), "an influence of 0 states that the action does not reach the member");
}

#[test]
fn a_test_series_without_a_required_value_stays_open_and_shows_the_design_value() {
    let doc = missing_input_document("missing-inputs-building");
    let id = format!("en1990.annex-d.{}", doc.test_series[0].id);
    assert_reported(&doc, &id, CheckStatus::UnverifiedBasis, &["required"]);
    assert!(evaluate(&doc).checks.iter().find(|check| check.id == id).expect("series").explanation.en.contains("X_d ="));
}

#[test]
fn a_footbridge_without_an_acceleration_stays_open() {
    let mut doc = missing_input_document("bridge-sls-pass");
    doc.structure_kind = StructureKind::Footbridge;
    doc.bridge_sls[0].deck_acceleration = 0.0;
    doc.bridge_sls[0].deck_acceleration_limit = 0.0;
    assert_reported(&doc, "en1990.a2.acceleration.beam-B1.bri-1", CheckStatus::UnverifiedBasis, &["deckAcceleration", "deckAccelerationLimit"]);
}

#[test]
fn a_repeated_effect_or_deck_row_fails() {
    let mut doc = missing_input_document("repeated-rows");
    let effect = format!("en1990.integrity.effects.{}.repeated", doc.effects.len() - 1);
    assert_reported(&doc, &effect, CheckStatus::Fail, &["actionId"]);
    assert_reported(&doc, "en1990.integrity.bridgeSls.bri-2.repeated", CheckStatus::Fail, &["memberId"]);
    doc.structure_kind = StructureKind::Building;
    assert!(evaluate(&doc).checks.iter().all(|check| check.id != "en1990.integrity.bridgeSls.bri-2.repeated"), "a building does not read bridge rows");
}

#[test]
fn a_catalogue_case_names_the_input_it_lacks() {
    let run = |id: &str, case: Case| evaluate_outcomes(id, &case).err().expect("incomplete case");
    let bridge = || Case::new("E90.27", AnnexChoice::En);
    assert!(run("E90.27", bridge().with_n("twist", 1.0)).contains("v_kmh"));
    assert!(run("E90.27", bridge().with_n("deflection", 1.0)).contains("span"));
    let building = || Case::new("E90.24", AnnexChoice::En).with_n("span", 6.0);
    assert!(run("E90.24", building().with_n("u", 1.0)).contains("height"));
    assert!(run("E90.24", building().with_n("u_storey", 1.0)).contains("h_storey"));
}
''')

UB="CheckStatus::UnverifiedBasis"
reason='{ let r = semio_s_plugin_norm_compliance::explain_reason(&reason); '
form_fix='vec![(subject, copy("Correct the means, standard deviations and distributions of the analysis.", "Mittelwerte, Standardabweichungen und Verteilungen der Analyse berichtigen."))]'
period_fix='vec![(SubjectRef::new(document.project_id.clone(), "referencePeriodYears", copy("Reference period", "Bezugszeitraum")), copy("Enter a reference period above 0 years.", "Einen Bezugszeitraum über 0 Jahre eintragen."))]'
s=a.read_text()
def sw(o,n,c):
    global s
    assert s.count(o)==c,(s.count(o),o); s=s.replace(o,n)
sw('not_applicable(id, "EN 1990 FAT", clause, subject, title, document.annex, '+reason,'missing_input(id, "EN 1990 FAT", clause, title, document.annex, '+UB+', vec![refused], '+reason,1)
sw('        Err(reason) => report.push(missing_input(id, "EN 1990 FAT"','        Err(reason) => {\n            let refused = refused_bin_field(&bins, member);\n            report.push(missing_input(id, "EN 1990 FAT"',1)
sw('Ermüdungskollektiv unbestimmt: {}.", r.de)) })),\n','Ermüdungskollektiv unbestimmt: {}.", r.de)) }));\n        }\n',1)
sw('/// 🔩️ D = Σ n_i / N_i over','/// 🕳️ The input that makes the spectrum of a member indeterminate, with its remedy.\nfn refused_bin_field(bins: &[&semio_s_artifact_norm_en1990_model::FatigueSpectrum], member: &Member) -> (SubjectRef, LocalizedCopy) {\n    let valid = |value: f64| value.is_finite() && value >= 0.0;\n    let (bin, name) = bins\n        .iter()\n        .find_map(|bin| if !(valid(bin.detail_category) && bin.detail_category > 0.0) { Some((bin, "detailCategory")) } else if !valid(bin.stress_range) { Some((bin, "stressRange")) } else if !valid(bin.cycles) { Some((bin, "cycles")) } else { None })\n        .unwrap_or((&bins[0], "detailCategory"));\n    (SubjectRef::new(&bin.id, format!("fatigueSpectra[id={}].{name}", bin.id), member_label(member)), copy(format!("Enter a valid value for {name} in bin {}.", bin.id), format!("Einen gültigen Wert für {name} in Klasse {} eintragen.", bin.id)))\n}\n\n/// 🔩️ D = Σ n_i / N_i over',1)
sw('not_applicable(id, "EN 1990 Annex C", clause, subject, title, document.annex, '+reason,'missing_input(id, "EN 1990 Annex C", clause, title, document.annex, '+UB+', '+form_fix+', '+reason,2)
sw('not_applicable(id, "EN 1990 Annex C", clause, subject, title, document.annex, copy("Reliability class','missing_input(id, "EN 1990 Annex C", clause, title, document.annex, '+UB+', '+period_fix+', copy("Reliability class',2)
sw('not_applicable(id, "EN 1990 Annex D", clause, subject, title, document.annex, { let r = semio_s_plugin_norm_compliance::explain_reason(&reason); copy(format!("Test','missing_input(id, "EN 1990 Annex D", clause, title, document.annex, '+UB+', vec![(SubjectRef::new(&series.id, format!("testSeries[id={}].sampleSize", series.id), subject.label), copy("Enter the results n, m and s of at least 3 tests, or a known coefficient of variation.", "Die Ergebnisse n, m und s von mindestens 3 Versuchen oder einen bekannten Variationskoeffizienten eintragen."))], { let r = semio_s_plugin_norm_compliance::explain_reason(&reason); copy(format!("Test',1)
sw('not_applicable(id, "EN 1990 Annex D", clause, subject, title, document.annex, { let r = semio_s_plugin_norm_compliance::explain_reason(&reason); copy(format!("Standard','missing_input(id, "EN 1990 Annex D", clause, title, document.annex, '+UB+', vec![(SubjectRef::new(&series.id, format!("testSeries[id={}].pairs", series.id), subject.label), copy("Correct the test pairs r_e:r_t and the values of the resistance model.", "Die Versuchspaare r_e:r_t und die Werte des Widerstandsmodells berichtigen."))], { let r = semio_s_plugin_norm_compliance::explain_reason(&reason); copy(format!("Standard',1)
need='vec![(subject.clone(), copy("Enter the design value the structure relies on.", "Den Bemessungswert eintragen, auf den sich das Tragwerk stützt."))]'
sw('            let kn = k_n(','            if series.required <= 0.0 {\n                report.push(missing_input(id, "EN 1990 Annex D", clause, title, document.annex, '+UB+', '+need+', copy(format!("X_d = {design:.4} follows from the tests, but no required value is entered to compare it with."), format!("Aus den Versuchen folgt X_d = {design:.4}, es ist aber kein geforderter Wert zum Vergleich eingetragen."))));\n                return push_test_details(report, document, series, subject);\n            }\n            let kn = k_n(',1)
sw('            report.push(builder.build());\n            if let Some(kd)','            report.push(builder.build());\n            push_test_details(report, document, series, subject);\n        }\n    }\n}\n\n/// 🧪️ The rows beside the design value of a series: the direct evaluation with Table D2 and the notice for fewer than three tests.\nfn push_test_details(report: &mut CheckReport, document: &En1990Snapshot, series: &TestSeries, subject: SubjectRef) {\n            if let Some(kd)',1)
i=s.index('            if let Some(kd)'); j=s.index('/// 🧪️ Annex D.7.2 standard evaluation'); body=s[i:j]; k=body.rindex('        }\n    }\n}\n')
body=body[:k]; body="".join(l[8:] if l.startswith("        ") else l for l in body.splitlines(True)); s=s[:i]+body+'}\n\n'+s[j:]
sw('            let design = series.conversion_factor * fit.r_k;\n','            let design = series.conversion_factor * fit.r_k;\n            if series.required <= 0.0 {\n                return report.push(missing_input(id, "EN 1990 Annex D", clause, title, document.annex, '+UB+', '+need+', copy(format!("r_d = {design:.4} follows from the test pairs, but no required value is entered to compare it with."), format!("Aus den Versuchspaaren folgt r_d = {design:.4}, es ist aber kein geforderter Wert zum Vergleich eingetragen."))));\n            }\n',1)
a.write_text(s)
ed(g,("pub(super) fn push_member_without_actions(",'''/// 0️⃣ Names the actions that reach the member with a magnitude of 0: an entered influence shows that the action exists, so its missing magnitude leaves the combinations open.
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

pub(super) fn push_member_without_actions('''))
ed(I/"📋️compliance-evaluation/🦀️.rs",("        push_missing_effects(&mut report, document, member);\n","        push_missing_effects(&mut report, document, member);\n        push_zero_actions(&mut report, document, member);\n"))
ed(I/"⚖️checks/🦀️.rs",('return builder.not_applicable(copy("Reliability class or reference period outside Table B2.", "Zuverlässigkeitsklasse oder Bezugszeitraum außerhalb Tabelle B2.")).build();','return builder.evidence_only(CheckStatus::UnverifiedBasis).explanation(copy("Reliability class or reference period outside Table B2.", "Zuverlässigkeitsklasse oder Bezugszeitraum außerhalb Tabelle B2.")).remedy(Remedy::advisory(SubjectRef::new("", "referencePeriodYears", copy("Reference period", "Bezugszeitraum")), copy("Enter a reliability class RC1 to RC3 and a reference period above 0 years.", "Eine Zuverlässigkeitsklasse RC1 bis RC3 und einen Bezugszeitraum über 0 Jahre eintragen."))).build();'),("an unknown RC or period yields a not-applicable result","an unknown RC or period leaves the basis unverified"))
ed(A/"🧬️schema/🧪️tests/⚖️compliance/🦀️.rs",("check_reliability_index_for(3.85, 2, 7, 50.0, AnnexChoice::De).status, CheckStatus::NotApplicable","check_reliability_index_for(3.85, 2, 7, 50.0, AnnexChoice::De).status, CheckStatus::UnverifiedBasis"))
ed(A/"✏️editor/🧪️tests/🖐️handcrafted/🦀️.rs",("(4.0, 0.0, CheckStatus::NotApplicable)","(4.0, 0.0, CheckStatus::UnverifiedBasis)"))
ed(t,("async fn indeterminate_analyses_are_not_applicable_and_never_pass()","async fn indeterminate_analyses_leave_the_basis_unverified_and_name_the_input()"),("""        assert_eq!(report.checks.iter().find(|c| c.id == id).expect(id).status, CheckStatus::NotApplicable, "{id}");""","""        let check = report.checks.iter().find(|c| c.id == id).expect(id);
        assert!(check.status == CheckStatus::UnverifiedBasis && !check.remedies.is_empty(), "{id}");"""))
ed(I/"🧰️report-helpers/🦀️.rs",("pub(super) fn not_applicable(",'''/// 0️⃣ Adds to the text of a limit check that the compared value was entered as 0, because a passing ratio of 0 alone does not show it.
pub(super) fn name_entered_zero(value: f64, text: LocalizedCopy) -> LocalizedCopy {
    if value == 0.0 {
        copy(format!("{} The entered value is 0.", text.en), format!("{} Der eingetragene Wert ist 0.", text.de))
    } else {
        text
    }
}

pub(super) fn not_applicable('''))
ed(I/"🌍️working-life-and-bridge-annexes/🦀️.rs",('.explanation(copy(format!("{value:.4} vs limit {limit:.4}"), format!("{value:.4} gegenüber Grenze {limit:.4}")));','.explanation(name_entered_zero(value, copy(format!("{value:.4} vs limit {limit:.4}."), format!("{value:.4} gegenüber Grenze {limit:.4}."))));'))
ed(I/"📏️serviceability-and-fatigue/🦀️.rs",('''.annex(document.annex).explanation(copy(
        format!("{:.1} mm vs L/{ratio:.0} = {:.1} mm (L = {:.2} m)", value * 1000.0, limit * 1000.0, member.span),
        format!("{:.1} mm gegenüber L/{ratio:.0} = {:.1} mm (L = {:.2} m)", value * 1000.0, limit * 1000.0, member.span),
    ))''','''.annex(document.annex).explanation(name_entered_zero(value, copy(
        format!("{:.1} mm vs L/{ratio:.0} = {:.1} mm (L = {:.2} m).", value * 1000.0, limit * 1000.0, member.span),
        format!("{:.1} mm gegenüber L/{ratio:.0} = {:.1} mm (L = {:.2} m).", value * 1000.0, limit * 1000.0, member.span),
    )))'''))
t.write_text(t.read_text()+'''
#[test]
fn an_entered_zero_beside_a_limit_passes_and_is_named_in_both_languages() {
    let mut doc = missing_input_document("bridge-sls-pass");
    doc.bridge_sls[0].bridge_deflection = 0.0;
    doc.bridge_sls[0].bridge_deflection_limit = 0.05;
    let member = &mut doc.members[0];
    (member.span, member.deflection_limit_ratio_w3, member.deflection_w3) = (10.0, 300.0, 0.0);
    let report = evaluate(&doc);
    for id in ["en1990.a2.deflection.beam-B1.bri-1", "en1990.a14.deflection-w3.beam-B1"] {
        let check = report.checks.iter().find(|check| check.id == id).expect(id);
        assert!(matches!(check.status, CheckStatus::Pass | CheckStatus::UnverifiedBasis), "{id}: {:?}", check.status);
        assert!(check.explanation.en.contains("The entered value is 0.") && check.explanation.de.contains("Der eingetragene Wert ist 0."), "{id}: {:?}", check.explanation);
    }
}
''')
