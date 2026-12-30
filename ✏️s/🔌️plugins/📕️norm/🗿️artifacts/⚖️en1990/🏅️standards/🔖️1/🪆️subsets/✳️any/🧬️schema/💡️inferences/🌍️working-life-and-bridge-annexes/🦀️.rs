//! 🌍️ Design working life, Annex B quality levels and Annex A2 bridge serviceability of the EN 1990 compliance report. See [`super`].

use super::*;

//#region 🔖️ComplianceReport
pub(super) fn push_design_working_life(report: &mut CheckReport, document: &En1990Snapshot) {
    let years = document.design_working_life_years;
    let category = document.design_working_life_category;
    let years_subject = SubjectRef::new(document.project_id.clone(), "designWorkingLifeYears", copy("Design working life", "Nutzungsdauer"));
    let cat_subject = SubjectRef::new(document.project_id.clone(), "designWorkingLifeCategory", copy("Design working life category", "Nutzungskategorie"));
    let clause = ClauseId::new("EN 1990", "§2.3", "Table 2.1");
    let (indicative, range) = semio_s_plugin_norm_compliance::record_ndp_reads(|| design_working_life_indicative(document.annex, category));
    let (life, basis) = semio_s_plugin_norm_compliance::record_ndp_reads(|| bridge_working_life(document.annex));
    let bridge_title = || copy(format!("Bridge design working life {life:.0} a"), format!("Brücken-Nutzungsdauer {life:.0} a"));
    let Some((lo, hi)) = indicative else {
        report.push(
            CheckResult::assess("en1990.table-2.1.category", "EN 1990 §2.3", clause, cat_subject.clone(), copy("Design working life category", "Nutzungskategorie"))
                .status(CheckStatus::Fail)
                .annex(document.annex)
                .explanation(copy(format!("Category {category} is not defined; Table 2.1 knows 1..5."), format!("Kategorie {category} ist nicht definiert; Tabelle 2.1 kennt 1..5.")))
                .remedy(Remedy::one_of(cat_subject, (1..=5).map(|c| c.to_string()).collect(), copy("Set the design working life category to 1..5.", "Nutzungskategorie auf 1..5 setzen.")))
                .build(),
        );
        return;
    };
    if !(years > 0.0) {
        let status = if years == 0.0 { CheckStatus::UnverifiedBasis } else { CheckStatus::Fail };
        let entry = || vec![(years_subject.clone(), copy("Enter the design working life in years.", "Die Nutzungsdauer in Jahren eintragen."))];
        let text = || if years == 0.0 { copy("No design working life is entered.", "Es ist keine Nutzungsdauer eingetragen.") } else { copy("The design working life must be greater than 0 years.", "Die Nutzungsdauer muss größer als 0 Jahre sein.") };
        report.push(missing_input("en1990.table-2.1.design-working-life".into(), "EN 1990 §2.3", clause, copy("Design working life Table 2.1", "Nutzungsdauer Tabelle 2.1"), document.annex, status, entry(), text()));
        if document.structure_kind.is_bridge() {
            report.push(missing_input("en1990.a2.working-life".into(), "EN 1990 Annex A2", ClauseId::new("EN 1990", "A2.1", "A2.1(1)"), bridge_title(), document.annex, status, entry(), text()));
        }
        return;
    }
    let within = years + 1e-9 >= lo && years - 1e-9 <= hi;
    let mut builder = CheckResult::assess("en1990.table-2.1.design-working-life", "EN 1990 §2.3", clause.clone(), years_subject.clone(), copy("Design working life Table 2.1", "Nutzungsdauer Tabelle 2.1"))
        .ndps(&range)
        .utilization(q_dim(years), q_dim(hi))
        .annex(document.annex);
    let text = copy(
        format!("Project {}: category {category} indicative [{lo:.0}; {hi:.0}] a; declared {years:.0} a.", document.project_id),
        format!("Projekt {}: Kategorie {category} indikativ [{lo:.0}; {hi:.0}] a; angegeben {years:.0} a.", document.project_id));
    if within {
        builder = builder.explanation(text);
    } else {
        let required = years.clamp(lo, hi);
        let action = copy(format!("Set design working life years to {required:.0} a."), format!("Nutzungsdauer auf {required:.0} a setzen."));
        let text = unmet_recommendation(text, &format!("{years} a"), &format!("[{lo:.0}; {hi:.0}] a"), &action);
        builder = builder.status(CheckStatus::Warning).explanation(text).remedy(Remedy::exactly(years_subject.clone(), q_dim(years), q_dim(required), action));
    }
    report.push(builder.build());
    if document.structure_kind.is_bridge() {
        let met = (years - life).abs() < 1e-6;
        let mut bridge = CheckResult::assess("en1990.a2.working-life", "EN 1990 Annex A2", ClauseId::new("EN 1990", "A2.1", "A2.1(1)"), years_subject.clone(), bridge_title())
            .ndps(&basis)
            .utilization(q_dim(years.min(life)), q_dim(life))
            .annex(document.annex);
        let text = copy(format!("Bridges are designed for {life:.0} a unless specified otherwise; declared {years:.0} a."), format!("Brücken werden für {life:.0} a bemessen, sofern nichts anderes festgelegt ist; angegeben {years:.0} a."));
        if met {
            bridge = bridge.explanation(text);
        } else {
            let action = copy(format!("Set the design working life of the bridge to {life:.0} a (Annex A2.1(1)) or specify the deviation in the project."), format!("Nutzungsdauer der Brücke auf {life:.0} a setzen (Anhang A2.1(1)) oder die Abweichung im Projekt festlegen."));
            let text = unmet_recommendation(text, &format!("{years} a"), &format!("{life:.0} a"), &action);
            bridge = bridge.status(CheckStatus::Warning).explanation(text).remedy(Remedy::exactly(years_subject, q_dim(years), q_dim(life), action));
        }
        report.push(bridge.build());
    }
}

pub(super) fn push_annex_b_dsl_il(report: &mut CheckReport, document: &En1990Snapshot) {
    for (id, path, prefix, declared, key, title_en, title_de, table) in [
        ("en1990.annex-b.dsl", "supervisionLevel", "DSL", document.supervision_level.as_str(), "dsl", "Design supervision level vs RC", "Entwurfsüberwachung gegenüber RC", "Table B4"),
        ("en1990.annex-b.il", "inspectionLevel", "IL", document.inspection_level.as_str(), "il", "Inspection level vs RC", "Ausführungsüberwachung gegenüber RC", "Table B5"),
    ] {
        let (required, read) = semio_s_plugin_norm_compliance::record_ndp_reads(|| annex_b_level(document.annex, key, document.reliability_class.number()));
        let Some(required) = required else { return };
        let subject = SubjectRef::new(document.project_id.clone(), path, copy(title_en, title_de));
        let name = quoted(&[path]);
        let builder = CheckResult::assess(id, "EN 1990 Annex B", ClauseId::new("EN 1990", "Annex B", table), subject.clone(), copy(title_en, title_de)).ndps(&read).annex(document.annex);
        let recommendation = format!("{prefix}{required:.0}");
        let wire = recommendation.to_lowercase();
        let remedy = |text_en: String, text_de: String| Remedy::one_of(subject.clone(), vec![wire.clone()], copy(text_en, text_de));
        let built = match parse_level(declared, prefix) {
            None => builder
                .status(CheckStatus::Fail)
                .explanation(copy(format!("'{declared}' is not {prefix}1..{prefix}3."), format!("'{declared}' ist nicht {prefix}1..{prefix}3.")))
                .remedy(remedy(format!("Set {} to {recommendation}.", name.en), format!("{} auf {recommendation} setzen.", name.de)))
                .build(),
            Some(level) => {
                let level_check = builder.minimum(q_dim(f64::from(level)), q_dim(required));
                let text = copy(format!("Declared {declared} for RC{}; Annex B recommends at least {recommendation}.", document.reliability_class.number()), format!("Angegeben {declared} für RC{}; Anhang B empfiehlt mindestens {recommendation}.", document.reliability_class.number()));
                if f64::from(level) < required {
                    let action = copy(format!("Raise {} to {recommendation}.", name.en), format!("{} auf {recommendation} anheben.", name.de));
                    let text = unmet_recommendation(text, declared, &recommendation, &action);
                    level_check.status(CheckStatus::Warning).explanation(text).remedy(remedy(action.en, action.de)).build()
                } else {
                    level_check.explanation(text).build()
                }
            }
        };
        report.push(built);
    }
}

fn a2_subject(sls_id: &str, member: &Member, field: &str) -> SubjectRef {
    SubjectRef::new(sls_id, format!("bridgeSls[id={sls_id}].{field}"), member_label(member))
}

/// 0️⃣ The text of a bridge check whose compared value is 0 beside a limit.
fn name_forgotten_value(value: f64, field: &str, text: LocalizedCopy) -> LocalizedCopy {
    if value == 0.0 { name_open_entries(&[field], text) } else { text }
}

/// 🕳️ The field and the remedy of a bridge value of 0 beside a limit.
fn forgotten_value(subject: SubjectRef) -> [(SubjectRef, LocalizedCopy); 1] {
    [(subject, copy("Enter the computed value.", "Den berechneten Wert eintragen."))]
}

fn a2_limit(report: &mut CheckReport, document: &En1990Snapshot, member: &Member, sls: &BridgeSls, key: &str, field: &str, clause: &str, title: (&str, &str), value: f64, limit: f64, kind: QuantityKind, remedy: (String, String)) {
    let subject = a2_subject(&sls.id, member, field);
    if limit <= 0.0 && value == 0.0 && key == "acceleration" && document.structure_kind == semio_s_artifact_norm_en1990_model::StructureKind::Footbridge {
        return report.push(missing_input(format!("en1990.a2.{key}.{}.{}", member.id, sls.id), "EN 1990 Annex A2.4", ClauseId::new("EN 1990", format!("A{clause}"), clause), copy(title.0, title.1), document.annex, CheckStatus::UnverifiedBasis, vec![(subject, copy("Enter the computed deck acceleration.", "Die berechnete Deckbeschleunigung eintragen.")), (a2_subject(&sls.id, member, "deckAccelerationLimit"), copy("Enter the comfort limit of the deck acceleration.", "Die Komfortgrenze der Deckbeschleunigung eintragen."))], copy("The comfort of the footbridge is not verified: no deck acceleration and no limit are entered.", "Der Komfort der Fußgängerbrücke ist nicht nachgewiesen: Es sind weder eine Deckbeschleunigung noch eine Grenze eingetragen.")));
    }
    if limit <= 0.0 && value == 0.0 {
        return report.push(not_applicable(format!("en1990.a2.{key}.{}.{}", member.id, sls.id), "EN 1990 Annex A2.4", ClauseId::new("EN 1990", format!("A{clause}"), clause), subject, copy(title.0, title.1), document.annex, copy("No project limit and no value are entered for this optional check.", "Für diesen freiwilligen Nachweis sind weder eine Projektgrenze noch ein Wert eingetragen.")));
    }
    let mut builder = CheckResult::assess(format!("en1990.a2.{key}.{}.{}", member.id, sls.id), "EN 1990 Annex A2.4", ClauseId::new("EN 1990", format!("A{clause}"), clause), subject.clone(), copy(title.0, title.1))
        .utilization(Quantity::new(kind, value.abs()), Quantity::new(kind, limit))
        .annex(document.annex)
        .explanation(name_forgotten_value(value, field, copy(format!("{value:.4} vs limit {limit:.4}."), format!("{} gegenüber Grenze {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{value:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.4}"))))));
    if value == 0.0 {
        builder = leave_open(builder, forgotten_value(subject));
    } else if value.abs() > limit {
        builder = builder.remedy(within_magnitude(subject, kind, value, limit, copy(remedy.0, remedy.1)));
    }
    report.push(builder.build());
}

/// 📏️ The deflection limit that governs a bridge row: the entered one, for a rail deck with a span at most L/n of the NDP registry; 0 without an entry.
pub fn governing_deflection_limit(document: &En1990Snapshot, member: &Member, sls: &BridgeSls) -> f64 {
    let entered = sls.bridge_deflection_limit;
    if document.structure_kind != semio_s_artifact_norm_en1990_model::StructureKind::RailBridge || member.span <= 0.0 || entered <= 0.0 {
        return entered;
    }
    entered.min(member.span / ndp(document.annex, "ndp.en1990.a2.rail.deflection.ratio"))
}

/// 🧱️ The registry entry of the admissible deck acceleration by track kind: a ballast depth of 0 declares a slab track.
pub(super) fn rail_acceleration_id(sls: &BridgeSls) -> &'static str {
    if sls.ballast_depth > 0.0 { "ndp.en1990.a2.rail.acc_ballast" } else { "ndp.en1990.a2.rail.acc_slab" }
}

/// 🚄️ The registry entry of the admissible track twist by line speed.
pub(super) fn rail_twist_band(annex: AnnexChoice, speed: f64) -> &'static str {
    if speed <= ndp(annex, "ndp.en1990.a2.rail.twist_speed_1") {
        "twist_120"
    } else if speed <= ndp(annex, "ndp.en1990.a2.rail.twist_speed_2") {
        "twist_200"
    } else {
        "twist_max"
    }
}

/// 🌀️ The admissible rotation θ = t / s of the deck in rad: the track twist t of the line speed over the gauge s; `None` while speed or gauge is missing.
pub(super) fn standard_twist(annex: AnnexChoice, sls: &BridgeSls) -> Option<f64> {
    (sls.line_speed > 0.0 && sls.track_gauge > 0.0).then(|| ndp(annex, &format!("ndp.en1990.a2.rail.{}", rail_twist_band(annex, sls.line_speed))) / (sls.track_gauge * 1000.0))
}

/// 🕳️ The entries the admissible twist needs and the document does not hold.
pub(super) fn missing_twist_entries(sls: &BridgeSls) -> Vec<&'static str> {
    [("lineSpeed", sls.line_speed), ("trackGauge", sls.track_gauge)].into_iter().filter(|(_, value)| !(*value > 0.0)).map(|(field, _)| field).collect()
}

/// ✍️ Asks for an entry the limit of the standard depends on.
pub(super) fn enter_deciding(name: &str) -> LocalizedCopy {
    let label = quoted(&[name]);
    copy(format!("Enter {}; it decides the limit of the standard.", label.en), format!("{} eintragen; der Wert bestimmt die Grenze der Norm.", label.de))
}

/// 🌊️ The acceleration limit that governs a bridge row: the entered one, for a rail deck at most the value of its track kind; 0 without an entry.
pub fn governing_acceleration_limit(document: &En1990Snapshot, sls: &BridgeSls) -> f64 {
    let entered = sls.deck_acceleration_limit;
    if document.structure_kind != semio_s_artifact_norm_en1990_model::StructureKind::RailBridge || entered <= 0.0 {
        return entered;
    }
    entered.min(ndp(document.annex, rail_acceleration_id(sls)))
}

/// 🌀️ The twist limit that governs a bridge row: the entered one, for a rail deck at most [`standard_twist`]; 0 without an entry.
pub fn governing_twist_limit(document: &En1990Snapshot, sls: &BridgeSls) -> f64 {
    let entered = sls.deck_twist_limit;
    if document.structure_kind != semio_s_artifact_norm_en1990_model::StructureKind::RailBridge || entered <= 0.0 {
        return entered;
    }
    standard_twist(document.annex, sls).map_or(entered, |standard| entered.min(standard))
}

/// 🚆️ A computed value of a rail deck against the smaller of the entered limit and the limit of the standard, so that a lenient entry hides no failure.
struct RailCriterion {
    key: &'static str,
    field: &'static str,
    clause: (&'static str, &'static str),
    title: (&'static str, &'static str),
    remedy: (&'static str, &'static str),
    value: f64,
    entered: f64,
    standard: Option<f64>,
    source: (String, String),
    missing: Vec<&'static str>,
    kind: QuantityKind,
    shown: (f64, usize, &'static str),
}

impl RailCriterion {
    fn push(self, report: &mut CheckReport, document: &En1990Snapshot, member: &Member, sls: &BridgeSls) {
        let (value, limit) = (self.value, self.standard.map_or(self.entered, |standard| self.entered.min(standard)));
        let subject = a2_subject(&sls.id, member, self.field);
        let show = |number: f64| format!("{:.*}{}", self.shown.1, number * self.shown.0, self.shown.2);
        let german_show = |number: f64| semio_s_plugin_norm_compliance::german_number(show(number));
        let text = match self.standard {
            Some(standard) => copy(
                format!("{} vs {}, the smaller of the entered limit {} and {} = {}.", show(value), show(limit), show(self.entered), self.source.0, show(standard)),
                format!("{} gegenüber {}, dem kleineren Wert aus eingetragener Grenze {} und {} = {}.", german_show(value), german_show(limit), german_show(self.entered), self.source.1, german_show(standard))),
            None => copy(
                format!("{} vs the entered limit {}; {} is not known.", show(value), show(limit), self.source.0),
                format!("{} gegenüber der eingetragenen Grenze {}; {} ist nicht bekannt.", german_show(value), german_show(limit), self.source.1)),
        };
        let mut builder = CheckResult::assess(format!("en1990.a2.{}.{}.{}", self.key, member.id, sls.id), "EN 1990 Annex A2.4", ClauseId::new("EN 1990", self.clause.0, self.clause.1), subject.clone(), copy(self.title.0, self.title.1))
            .utilization(Quantity::new(self.kind, value.abs()), Quantity::new(self.kind, limit))
            .annex(document.annex);
        if !(value.abs() <= limit || within_limit(value.abs() / limit)) {
            let action = copy(format!("{} to at most {}.", self.remedy.0, show(limit)), format!("{} auf höchstens {} reduzieren.", self.remedy.1, german_show(limit)));
            builder = builder.explanation(text).remedy(within_magnitude(subject, self.kind, value, limit, action));
        } else {
            let computed = (value == 0.0).then_some(self.field);
            let names: Vec<&str> = computed.into_iter().chain(self.missing.iter().copied()).collect();
            builder = if names.is_empty() {
                builder.explanation(text)
            } else {
                let fields = names.iter().map(|name| (a2_subject(&sls.id, member, name), if Some(*name) == computed { copy("Enter the computed value.", "Den berechneten Wert eintragen.") } else { enter_deciding(name) }));
                leave_open(builder.explanation(name_open_entries(&names, text)), fields)
            };
        }
        report.push(builder.ndp_reads().build());
    }
}

pub(super) fn push_a2_bridge_sls(report: &mut CheckReport, document: &En1990Snapshot, member: &Member) {
    let id = format!("en1990.a2.bridge.{}", member.id);
    let clause = ClauseId::new("EN 1990", "Annex A2", "SLS");
    let title = copy("Annex A2 bridge SLS", "Anhang A2 Brücken-GZG");
    let subject = member_subject(member, "rdStr");
    if !document.structure_kind.is_bridge() {
        report.push(not_applicable(id, "EN 1990 Annex A2", clause, subject, title, document.annex, copy("Structure kind is not a bridge; the SLS criteria of Annex A2 apply to bridges only.", "Tragwerksart ist keine Brücke; die GZG-Kriterien des Anhangs A2 gelten nur für Brücken.")));
        return;
    }
    let Some(sls) = document.bridge_sls.iter().find(|b| b.member_id == member.id) else {
        report.push(not_applicable(id, "EN 1990 Annex A2", clause, subject, title, document.annex, copy(format!("No bridge SLS criteria are entered for member {}.", member.id), format!("Für Bauteil {} sind keine Brücken-GZG-Kriterien eingetragen.", member.id))));
        return;
    };
    let rail = document.structure_kind == semio_s_artifact_norm_en1990_model::StructureKind::RailBridge;
    if rail && sls.deck_acceleration_limit > 0.0 {
        let track = if sls.ballast_depth > 0.0 { ("the limit for ballasted track", "der Grenze für Schotterbett") } else { ("the limit for slab track", "der Grenze für feste Fahrbahn") };
        RailCriterion {
            key: "acceleration",
            field: "deckAcceleration",
            clause: ("A2.4.4.2.1", "2.4.4.2.1"),
            title: ("Deck acceleration", "Deckbeschleunigung"),
            remedy: ("Reduce deck acceleration", "Deckbeschleunigung"),
            value: sls.deck_acceleration,
            entered: sls.deck_acceleration_limit,
            standard: Some(ndp(document.annex, rail_acceleration_id(sls))),
            source: (track.0.into(), track.1.into()),
            missing: Vec::new(),
            kind: QuantityKind::Acceleration,
            shown: (1.0, 3, " m/s²"),
        }
        .push(report, document, member, sls);
    } else if document.structure_kind == semio_s_artifact_norm_en1990_model::StructureKind::Footbridge || rail {
        a2_limit(report, document, member, sls, "acceleration", "deckAcceleration", if rail { "2.4.4.2.1" } else { "2.4.3.2" }, ("Deck acceleration", "Deckbeschleunigung"), sls.deck_acceleration, sls.deck_acceleration_limit, QuantityKind::Acceleration, (format!("Reduce deck acceleration to at most {:.3} m/s².", sls.deck_acceleration_limit), format!("Deckbeschleunigung auf höchstens {} m/s² reduzieren.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", sls.deck_acceleration_limit)))));
    }
    if rail && sls.deck_twist_limit > 0.0 {
        RailCriterion {
            key: "twist",
            field: "deckTwist",
            clause: ("A2.4.4.2.2", "2.4.4.2.2"),
            title: ("Deck twist", "Deckverwindung"),
            remedy: ("Reduce deck twist", "Deckverwindung"),
            value: sls.deck_twist,
            entered: sls.deck_twist_limit,
            standard: standard_twist(document.annex, sls),
            source: ("the limit t / s by line speed and gauge".into(), "die Grenze t / s nach Streckengeschwindigkeit und Spurweite".into()),
            missing: missing_twist_entries(sls),
            kind: QuantityKind::Dimensionless,
            shown: (1.0, 5, " rad"),
        }
        .push(report, document, member, sls);
    } else if rail {
        a2_limit(report, document, member, sls, "twist", "deckTwist", "2.4.4.2.2", ("Deck twist", "Deckverwindung"), sls.deck_twist, sls.deck_twist_limit, QuantityKind::Dimensionless, (format!("Reduce deck twist to at most {:.5} rad.", sls.deck_twist_limit), format!("Deckverwindung auf höchstens {} rad reduzieren.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.5}", sls.deck_twist_limit)))));
    }
    let deflection_clause = match document.structure_kind {
        semio_s_artifact_norm_en1990_model::StructureKind::RailBridge => "2.4.4.3",
        semio_s_artifact_norm_en1990_model::StructureKind::Footbridge => "2.4.3",
        _ => "2.4.2",
    };
    if sls.bridge_deflection_limit <= 0.0 && sls.bridge_deflection != 0.0 {
        report.push(missing_input(
            format!("en1990.a2.deflection.{}.{}", member.id, sls.id),
            "EN 1990 Annex A2.4",
            ClauseId::new("EN 1990", format!("A{deflection_clause}"), deflection_clause),
            copy("Bridge vertical deflection", "Vertikale Brückendurchbiegung"),
            document.annex,
            CheckStatus::UnverifiedBasis,
            vec![(a2_subject(&sls.id, member, "bridgeDeflectionLimit"), copy("Enter the deflection limit of the bridge.", "Die Grenzdurchbiegung der Brücke eintragen."))],
            copy(format!("The deflection of {:.1} mm is not verified, because no limit is entered.", sls.bridge_deflection * 1000.0), format!("Die Durchbiegung von {} mm ist nicht nachgewiesen, weil keine Grenze eingetragen ist.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sls.bridge_deflection * 1000.0)))),
        ));
    } else if rail && member.span > 0.0 && sls.bridge_deflection_limit > 0.0 {
        let ratio = ndp(document.annex, "ndp.en1990.a2.rail.deflection.ratio");
        RailCriterion {
            key: "deflection",
            field: "bridgeDeflection",
            clause: ("A2.4.4.3", "2.4.4.3"),
            title: ("Bridge vertical deflection", "Vertikale Brückendurchbiegung"),
            remedy: ("Reduce bridge deflection", "Brückendurchbiegung"),
            value: sls.bridge_deflection,
            entered: sls.bridge_deflection_limit,
            standard: Some(member.span / ratio),
            source: (format!("L/{ratio:.0}"), format!("L/{ratio:.0}")),
            missing: Vec::new(),
            kind: QuantityKind::Length,
            shown: (1000.0, 1, " mm"),
        }
        .push(report, document, member, sls);
    } else {
        a2_limit(report, document, member, sls, "deflection", "bridgeDeflection", deflection_clause, ("Bridge vertical deflection", "Vertikale Brückendurchbiegung"), sls.bridge_deflection, sls.bridge_deflection_limit, QuantityKind::Length, (format!("Reduce bridge deflection to at most {:.1} mm.", sls.bridge_deflection_limit * 1000.0), format!("Brückendurchbiegung auf höchstens {} mm reduzieren.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sls.bridge_deflection_limit * 1000.0)))));
    }
}
//#endregion 🔖️ComplianceReport
