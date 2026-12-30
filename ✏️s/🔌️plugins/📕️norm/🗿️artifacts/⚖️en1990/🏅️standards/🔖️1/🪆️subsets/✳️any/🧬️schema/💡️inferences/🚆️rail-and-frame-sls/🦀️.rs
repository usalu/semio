//! 🚆️ Computed serviceability checks of Annex A2.4.4 (rail bridges by line speed: track twist, vertical deck acceleration, end rotation) and Annex A1.4.3 (horizontal frame and storey drift). All limits come from the NDP registry and are unverified guidance. See [`super`].

use super::*;

//#region 🔖️ComplianceReport
const RAIL_PART: &str = "EN 1990 Annex A2.4";

struct Limit<'a> {
    id: String,
    clause: &'static str,
    path: String,
    title: (&'static str, &'static str),
    value: f64,
    limit: f64,
    kind: QuantityKind,
    unit: &'static str,
    detail: (String, String),
    document: &'a En1990Snapshot,
    label: LocalizedCopy,
    owner: String,
}

impl Limit<'_> {
    fn push(self, report: &mut CheckReport) {
        let subject = SubjectRef::new(&self.owner, self.path, self.label);
        let quantity = |value: f64| Quantity::new(self.kind, value);
        let mut builder = CheckResult::assess(self.id, "EN 1990 Annex A", ClauseId::new("EN 1990", self.clause, self.clause), subject.clone(), copy(self.title.0, self.title.1))
            .utilization(quantity(self.value.abs()), quantity(self.limit))
            .annex(self.document.annex)
            .explanation(copy(format!("{:.4}{unit} vs limit {:.4}{unit}; {}", self.value, self.limit, self.detail.0, unit = self.unit), format!("{}{unit} gegenüber Grenze {}{unit}; {}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", self.value)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", self.limit)), self.detail.1, unit = self.unit)));
        if self.value.abs() > self.limit {
            builder = builder.remedy(within_magnitude(subject, self.kind, self.value, self.limit, copy(format!("Reduce the value to at most {:.4}{}.", self.limit, self.unit), format!("Den Wert auf höchstens {}{} verringern.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", self.limit)), self.unit))));
        }
        report.push(builder.ndp_reads().build());
    }
}

/// 🚆️ Annex A2.4.4 for a rail bridge with a declared line speed: track twist t = θ·s per 3 m against the speed-banded limit, vertical deck acceleration against the ballasted or slab-track limit (verified up to the margin times the line speed, dynamic analysis above the NDP speed) and the deck end rotation against the speed-banded limit.
pub(super) fn push_rail_sls(report: &mut CheckReport, document: &En1990Snapshot, member: &Member) {
    if document.structure_kind != semio_s_artifact_norm_en1990_model::StructureKind::RailBridge {
        return;
    }
    let Some(sls) = document.bridge_sls.iter().find(|row| row.member_id == member.id) else { return };
    let speed = sls.line_speed;
    let annex = document.annex;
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
    let limit = |key: &str, clause: &'static str, field: &str, title: (&'static str, &'static str), value: f64, bound: f64, kind: QuantityKind, unit: &'static str, detail: (String, String)| Limit {
        id: format!("en1990.a2.rail-{key}.{}.{}", member.id, sls.id),
        clause,
        path: format!("bridgeSls[id={}].{field}", sls.id),
        title,
        value,
        limit: bound,
        kind,
        unit,
        detail,
        document,
        label: label.clone(),
        owner: sls.id.clone(),
    };
    let twist_title = ("Track twist by line speed", "Gleisverwindung nach Streckengeschwindigkeit");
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
            copy(format!("The deck twist θ = {:.5} rad cannot be compared with the limit by line speed, because no track gauge is entered.", sls.deck_twist), format!("Die Deckverwindung θ = {} rad kann nicht mit der Grenze nach Streckengeschwindigkeit verglichen werden, weil keine Spurweite eingetragen ist.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.5}", sls.deck_twist)))),
        ));
    } else {
        let band = rail_twist_band(annex, speed);
        let bound = ndp(annex, &format!("ndp.en1990.a2.rail.{band}"));
        let base = ndp(annex, "ndp.en1990.a2.rail.twist_length");
        let twist = sls.deck_twist * sls.track_gauge * 1000.0;
        limit(
            "twist",
            "A2.4.4.2.2",
            "deckTwist",
            twist_title,
            twist,
            bound,
            QuantityKind::Dimensionless,
            " mm",
            (format!("t = θ·s = {:.5} rad · {:.3} m per {base:.0} m at {speed:.0} km/h (band {band})", sls.deck_twist, sls.track_gauge), format!("t = θ·s = {} rad · {} m je {base:.0} m bei {speed:.0} km/h (Stufe {band})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.5}", sls.deck_twist)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", sls.track_gauge)))),
        )
        .push(report);
    }
    let margin = ndp(annex, "ndp.en1990.a2.rail.speed_margin");
    let (dynamic, reason) = rail_dynamics::dynamic_need(annex, member.span, sls.natural_frequency, speed);
    let modal_mass = sls.deck_mass * member.span / 2.0;
    let track = if sls.ballast_depth > 0.0 { ("ballasted track", "Schotterbett") } else { ("slab track, because no ballast depth is entered", "feste Fahrbahn, weil keine Schotterhöhe eingetragen ist") };
    let dynamics = (
        format!("limit for {}; verified up to {:.0} km/h{}; modal mass {:.0} kg at {:.2} Hz", track.0, speed * margin, if dynamic { ", dynamic analysis required" } else { "" }, modal_mass, sls.natural_frequency),
        format!("Grenze für {}; nachgewiesen bis {:.0} km/h{}; modale Masse {:.0} kg bei {} Hz", track.1, speed * margin, if dynamic { ", dynamische Berechnung erforderlich" } else { "" }, modal_mass, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", sls.natural_frequency))),
    );
    let acceleration_limit = rail_acceleration_id(sls);
    let acceleration_title = ("Vertical deck acceleration by track kind", "Vertikale Deckbeschleunigung nach Gleisart");
    if sls.deck_acceleration == 0.0 {
        report.push(unentered("acceleration", "A2.4.4.2.1", "deckAcceleration", acceleration_title));
    } else {
        limit("acceleration", "A2.4.4.2.1", "deckAcceleration", acceleration_title, sls.deck_acceleration, ndp(annex, acceleration_limit), QuantityKind::Acceleration, " m/s²", dynamics).push(report);
    }
    push_dynamic_need(report, document, member, sls, dynamic, reason);
    if dynamic {
        push_resonance(report, document, member, sls, acceleration_limit);
    }
    let rotation_title = ("Deck end rotation by line speed", "Endverdrehung des Decks nach Streckengeschwindigkeit");
    if sls.end_rotation == 0.0 {
        report.push(unentered("end-rotation", "A2.4.4.2.3", "endRotation", rotation_title));
    } else {
        let low = speed <= ndp(annex, "ndp.en1990.a2.rail.end_rotation_speed");
        let bound = ndp(annex, if low { "ndp.en1990.a2.rail.end_rotation_low" } else { "ndp.en1990.a2.rail.end_rotation_high" });
        let band = (format!("{speed:.0} km/h, {} band", if low { "low-speed" } else { "high-speed" }), format!("{speed:.0} km/h, Stufe {}", if low { "niedrige Geschwindigkeit" } else { "hohe Geschwindigkeit" }));
        limit("end-rotation", "A2.4.4.2.3", "endRotation", rotation_title, sls.end_rotation, bound, QuantityKind::Dimensionless, " rad", band).push(report);
    }
}

/// 🏢️ Annex A1.4.3 horizontal displacements of a building: frame drift u against H/n and storey drift u_i against h/n of the NDP registry.
pub(super) fn push_frame_drift(report: &mut CheckReport, document: &En1990Snapshot, member: &Member) {
    if document.structure_kind.is_bridge() {
        return;
    }
    let annex = document.annex;
    for (key, field, height_field, height, drift, id, title) in [
        ("frame-drift", "frameDrift", "frameHeight", member.frame_height, member.frame_drift, "ndp.en1990.sls.frame_drift.ratio", ("Horizontal frame drift u ≤ H/n", "Horizontale Rahmenverschiebung u ≤ H/n")),
        ("storey-drift", "storeyDrift", "storeyHeight", member.storey_height, member.storey_drift, "ndp.en1990.sls.storey_drift.ratio", ("Horizontal storey drift u_i ≤ h/n", "Horizontale Geschossverschiebung u_i ≤ h/n")),
    ] {
        let row = format!("en1990.a14.{key}.{}", member.id);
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
                copy(format!("The horizontal displacement of {:.1} mm cannot be verified, because its height is missing.", drift * 1000.0), format!("Die Horizontalverschiebung von {} mm kann nicht nachgewiesen werden, weil ihre Höhe fehlt.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", drift * 1000.0)))),
            ));
            continue;
        }
        let ratio = ndp(annex, id);
        Limit {
            id: format!("en1990.a14.{key}.{}", member.id),
            clause: "A1.4.3",
            path: member_path(&member.id, field),
            title,
            value: drift,
            limit: height / ratio,
            kind: QuantityKind::Length,
            unit: " m",
            detail: (format!("height {height:.3} m with n = {ratio:.0} (unverified guidance)"), format!("Höhe {} m mit n = {ratio:.0} (ungeprüfte Orientierung)", semio_s_plugin_norm_compliance::german_number(format_args!("{height:.3}")))),
            document,
            label: member_label(member),
            owner: member.id.clone(),
        }
        .push(report);
    }
}
//#endregion 🔖️ComplianceReport

fn reason_text(reason: rail_dynamics::DynamicReason, speed: f64, f0: f64, span: f64, limits: Option<(f64, f64)>) -> (String, String) {
    use rail_dynamics::DynamicReason::*;
    let band = limits.map_or_else(|| "-".to_string(), |(lower, upper)| format!("{lower:.2} to {upper:.2} Hz"));
    let band_de = limits.map_or_else(|| "-".to_string(), |(lower, upper)| semio_s_plugin_norm_compliance::german_number(format_args!("{lower:.2} bis {upper:.2} Hz")));
    match reason {
        FastLine => (format!("line speed {speed:.0} km/h exceeds the dynamic-analysis speed"), format!("Streckengeschwindigkeit {speed:.0} km/h überschreitet die Grenze für dynamische Berechnungen")),
        BelowLowerLimit => (format!("n0 = {f0:.2} Hz is below the Fig. 6.10 lower limit (band {band}, span {span:.1} m)"), format!("n0 = {} Hz liegt unter der unteren Grenze nach Bild 6.10 (Bereich {band_de}, Stützweite {} m)", semio_s_plugin_norm_compliance::german_number(format_args!("{f0:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{span:.1}")))),
        AboveUpperLimit => (format!("n0 = {f0:.2} Hz is above the Fig. 6.10 upper limit (band {band}, span {span:.1} m)"), format!("n0 = {} Hz liegt über der oberen Grenze nach Bild 6.10 (Bereich {band_de}, Stützweite {} m)", semio_s_plugin_norm_compliance::german_number(format_args!("{f0:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{span:.1}")))),
        SpanOutOfRange => (format!("span {span:.1} m is outside the Fig. 6.10 range"), format!("Stützweite {} m liegt außerhalb des Bereichs von Bild 6.10", semio_s_plugin_norm_compliance::german_number(format_args!("{span:.1}")))),
        NotRequired => (format!("n0 = {f0:.2} Hz lies in the Fig. 6.10 band {band}; line speed {speed:.0} km/h"), format!("n0 = {} Hz liegt im Bereich {band_de} nach Bild 6.10; Streckengeschwindigkeit {speed:.0} km/h", semio_s_plugin_norm_compliance::german_number(format_args!("{f0:.2}")))),
    }
}

/// 🚦️ The dynamic-analysis requirement flag of A2.4.4.2.1 from the line speed and the Fig. 6.10 natural-frequency band (unverified formulas): a warning with the missing input as remedy when the deck is declared without natural frequency, a passing information otherwise.
fn push_dynamic_need(report: &mut CheckReport, document: &En1990Snapshot, member: &Member, sls: &BridgeSls, dynamic: bool, reason: rail_dynamics::DynamicReason) {
    let annex = document.annex;
    let subject = SubjectRef::new(&sls.id, format!("bridgeSls[id={}].naturalFrequency", sls.id), member_label(member));
    let limits = rail_dynamics::frequency_limits(annex, member.span);
    let (en, de) = reason_text(reason, sls.line_speed, sls.natural_frequency, member.span, limits);
    let mut builder = CheckResult::assess(format!("en1990.a2.rail-dynamic.{}.{}", member.id, sls.id), "EN 1990 Annex A2.4", ClauseId::new("EN 1990", "A2.4.4.2.1", "A2.4.4.2.1"), subject.clone(), copy("Dynamic analysis of the deck required", "Dynamische Berechnung des Decks erforderlich"))
        .annex(annex)
        .explanation(copy(format!("{} - {en}", if dynamic { "dynamic analysis required" } else { "no dynamic analysis required" }), format!("{} - {de}", if dynamic { "dynamische Berechnung erforderlich" } else { "keine dynamische Berechnung erforderlich" })));
    builder = if sls.natural_frequency <= 0.0 && dynamic {
        builder.informative(Quantity::new(QuantityKind::Dimensionless, 1.0)).status(CheckStatus::Warning).remedy(Remedy::at_least(subject, Quantity::new(QuantityKind::Dimensionless, 0.0), Quantity::new(QuantityKind::Dimensionless, limits.map_or(1.0, |(lower, _)| lower)), copy("Declare the natural frequency n0 of the deck (Hz) so the resonance can be estimated.", "Die Eigenfrequenz n0 des Decks (Hz) angeben, damit die Resonanz abgeschätzt werden kann.")))
    } else {
        builder.informative(Quantity::new(QuantityKind::Dimensionless, f64::from(u8::from(dynamic))))
    };
    for id in ["ndp.en1990.a2.rail.dynamic_speed", "ndp.en1990.a2.rail.f_range_min", "ndp.en1990.a2.rail.f_range_max", "ndp.en1990.a2.rail.f_upper_a", "ndp.en1990.a2.rail.f_upper_b", "ndp.en1990.a2.rail.f_lower_a", "ndp.en1990.a2.rail.f_lower_b", "ndp.en1990.a2.rail.f_lower_short", "ndp.en1990.a2.rail.f_lower_break"] {
        builder = builder.ndp(id);
    }
    report.push(builder.ndp_reads().build());
}

/// 🌊️ The resonance estimate: the largest mid-span acceleration under the HSLM-like spectrum at the resonance speeds and at 1.2 times the line speed (kernel modes, modal superposition, unverified train data) against the deck acceleration limit; an estimate below the limit stays open, because it does not replace the dynamic analysis; the remedy raises the damping ratio in proportion to the resonant response.
fn push_resonance(report: &mut CheckReport, document: &En1990Snapshot, member: &Member, sls: &BridgeSls, limit_id: &str) {
    let annex = document.annex;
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
    let ((trains, verification), read) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (rail_dynamics::Train::spectrum(annex), sls.line_speed * ndp(annex, "ndp.en1990.a2.rail.speed_margin") / 3.6));
    if !rail_dynamics::crossing_is_covered(member.span, &trains, verification) {
        let seconds = rail_dynamics::LONGEST_CROSSING;
        return report.push(unverified(
            vec![(field("lineSpeed"), copy("Check the line speed.", "Die Streckengeschwindigkeit prüfen.")), (member_subject(member, "span"), copy("Check the span of the member.", "Die Stützweite des Bauteils prüfen."))],
            copy(
                format!("A dynamic analysis is required, but the resonance is not estimated: at a line speed of {} km/h and a span of {} m a train needs more than {seconds:.0} s to cross the deck, longer than this model covers. Check both entries or verify the resonance separately.", sls.line_speed, member.span),
                format!("Eine dynamische Berechnung ist erforderlich, die Resonanz wird aber nicht abgeschätzt: Bei einer Streckengeschwindigkeit von {} km/h und einer Stützweite von {} m braucht ein Zug mehr als {seconds:.0} s über das Deck, länger als dieses Modell abdeckt. Beide Einträge prüfen oder die Resonanz gesondert nachweisen.", sls.line_speed, member.span),
            ),
        ));
    }
    let Some(modes) = rail_dynamics::DeckModes::compute(member.span, sls.deck_mass, sls.natural_frequency) else { return report.push(indeterminate()) };
    let bound = ndp(annex, limit_id);
    let zeta = if sls.damping_ratio > 0.0 { sls.damping_ratio } else { ndp(annex, "ndp.en1990.a2.rail.damping_default") };
    let Some(governing) = rail_dynamics::governing_acceleration(&modes, &trains, verification, zeta) else { return report.push(indeterminate()) };
    let acceleration = |value: f64| Quantity::new(QuantityKind::Acceleration, value);
    let subject = SubjectRef::new(&sls.id, format!("bridgeSls[id={}].dampingRatio", sls.id), member_label(member));
    let mut builder = CheckResult::assess(format!("en1990.a2.rail-resonance.{}.{}", member.id, sls.id), "EN 1990 Annex A2.4", ClauseId::new("EN 1990", "A2.4.4.2.1", "A2.4.4.2.1"), subject.clone(), copy("Resonance: computed deck acceleration", "Resonanz: berechnete Deckbeschleunigung"))
        .utilization(acceleration(governing.acceleration), acceleration(bound))
        .ndps(&read)
        .annex(annex);
    let text = copy(
        format!("{:.3} m/s² under {} at {:.0} km/h (zeta {zeta:.4}, f1 {:.2} Hz, {} kernel modes, HSLM-like train data unverified) against {bound:.2} m/s²", governing.acceleration, governing.train, governing.speed * 3.6, modes.frequencies[0], modes.frequencies.len()),
        format!("{} m/s² unter {} bei {:.0} km/h (Zeta {}, f1 {} Hz, {} Kernmodi, HSLM-ähnliche Zugdaten ungeprüft) gegenüber {} m/s²", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", governing.acceleration)), governing.train, governing.speed * 3.6, semio_s_plugin_norm_compliance::german_number(format_args!("{zeta:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", modes.frequencies[0])), modes.frequencies.len(), semio_s_plugin_norm_compliance::german_number(format_args!("{bound:.2}"))),
    );
    if governing.acceleration <= bound || within_limit(governing.acceleration / bound) {
        builder = open_basis(builder, text, copy("The check stays open: this estimate with a simplified model does not replace the dynamic analysis that is required.", "Der Nachweis bleibt offen: Diese Abschätzung mit einem vereinfachten Modell ersetzt die erforderliche dynamische Berechnung nicht."));
    } else {
        builder = builder.explanation(text);
        let needed = zeta * governing.acceleration / bound;
        builder = builder.remedy(Remedy::at_least(subject, Quantity::new(QuantityKind::Dimensionless, zeta), Quantity::new(QuantityKind::Dimensionless, needed), copy(format!("Raise the damping ratio to about {needed:.4} (resonant response scales with 1/zeta) or move the natural frequency away from the resonance speeds."), format!("Dämpfungsgrad auf etwa {} erhöhen (Resonanzantwort wächst mit 1/Zeta) oder die Eigenfrequenz von den Resonanzgeschwindigkeiten entfernen.", semio_s_plugin_norm_compliance::german_number(format_args!("{needed:.4}"))))));
    }
    report.push(builder.ndp_reads().build());
}
