//! 📐️ EN 1990 §4.2, §4.3 and §5.1: design value of a material property X_d = η·X_k/γ_m (E90.10), design value of a geometrical quantity a_d = a_nom ± Δa (E90.11) and the analysis model against the elastic critical load factor α_cr (E90.12). See [`super`].

use super::*;

//#region 🔖️ComplianceReport
const PART: &str = "EN 1990 §4-5";

fn subject(member: &Member, field: &str) -> SubjectRef {
    member_subject(member, field)
}

fn base(document: &En1990Snapshot, member: &Member, key: &str, clause: &'static str, field: &str, title: (&'static str, &'static str)) -> semio_s_plugin_norm_compliance::CheckBuilder {
    CheckResult::assess(format!("en1990.{key}.{}", member.id), PART, ClauseId::new("EN 1990", clause, clause), subject(member, field), copy(title.0, title.1)).annex(document.annex)
}

/// 🧱️ E90.10 (Eq. 6.3): X_d = η·X_k/γ_m from the member's characteristic strength, conversion factor and material partial factor; a declared design strength may not exceed it. Without a conversion factor X_d is computed with η = 1.0: a strength beyond that value fails, a smaller one stays open.
pub(super) fn push_material_design(report: &mut CheckReport, document: &En1990Snapshot, member: &Member) {
    let title = ("Design value of a material property", "Bemessungswert einer Materialeigenschaft");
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
            let explanation = copy(format!("The declared X_d = {:.2} MPa cannot be verified. Missing: {names}.", member.material_design_strength / 1e6), format!("Das angesetzte X_d = {} MPa kann nicht nachgewiesen werden. Es fehlt: {names}.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", member.material_design_strength / 1e6))));
            report.push(missing_input(row, PART, clause, copy(title.0, title.1), document.annex, CheckStatus::Fail, missing.into_iter().map(|(_, field, action, _)| (subject(member, field), action)).collect(), explanation));
        } else if missing.len() == 1 {
            let explanation = copy(format!("The material data are incomplete, so X_d is not computed. Missing: {names}."), format!("Die Materialangaben sind unvollständig, X_d wird deshalb nicht berechnet. Es fehlt: {names}."));
            report.push(missing_input(row, PART, clause, copy(title.0, title.1), document.annex, CheckStatus::UnverifiedBasis, missing.into_iter().map(|(_, field, action, _)| (subject(member, field), action)).collect(), explanation));
        } else {
            report.push(not_applicable(row, PART, clause, subject(member, "materialDesignStrength"), copy(title.0, title.1), document.annex, copy("No material values are entered for this member.", "Für dieses Bauteil sind keine Materialwerte eingetragen.")));
        }
        return;
    }
    let open = (!(member.material_conversion_factor > 0.0)).then(|| (subject(member, "materialConversionFactor"), copy("Enter the conversion factor η of the material, 1.0 if nothing reduces the strength.", "Den Umrechnungsfaktor η des Materials eintragen, 1,0 wenn nichts die Festigkeit abmindert.")));
    let eta = if member.material_conversion_factor > 0.0 { member.material_conversion_factor } else { 1.0 };
    let xd = eta * member.material_strength_k / member.material_partial_factor;
    let stress = |value: f64| Quantity::new(QuantityKind::Stress, value);
    let detail = copy(
        format!("X_d = η·X_k/γ_m = {eta:.3}·{:.2} MPa/{:.3} = {:.2} MPa", member.material_strength_k / 1e6, member.material_partial_factor, xd / 1e6),
        format!("X_d = η·X_k/γ_m = {}·{} MPa/{} = {} MPa", semio_s_plugin_norm_compliance::german_number(format_args!("{eta:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", member.material_strength_k / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", member.material_partial_factor)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", xd / 1e6))),
    );
    let builder = base(document, member, "e10.material", "§4.2", "materialDesignStrength", title);
    if member.material_design_strength <= 0.0 {
        let builder = builder.informative(stress(xd));
        report.push(if open.is_some() { leave_open(builder.explanation(name_open_entries(&["materialConversionFactor"], detail)), open) } else { builder.explanation(detail) }.build());
        return;
    }
    let met = within_limit(member.material_design_strength / xd);
    let mut builder = builder.utilization(stress(member.material_design_strength), stress(xd));
    builder = if met && open.is_some() { leave_open(builder.explanation(name_open_entries(&["materialConversionFactor"], detail)), open) } else { builder.explanation(detail) };
    if member.material_design_strength > xd {
        builder = builder.remedy(Remedy::at_most(subject(member, "materialDesignStrength"), stress(member.material_design_strength), stress(xd), copy(format!("Reduce the declared X_d to at most {:.2} MPa.", xd / 1e6), format!("Das angesetzte X_d auf höchstens {} MPa verringern.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", xd / 1e6))))));
    }
    report.push(builder.build());
}

/// 📏️ E90.11 (Eq. 6.4): a_d = a_nom ± Δa; a declared design dimension must deviate from the nominal one by at least |Δa|. The document does not hold which side is unfavourable, so a sufficient deviation stays open.
pub(super) fn push_geometry_design(report: &mut CheckReport, document: &En1990Snapshot, member: &Member) {
    let title = ("Design value of a geometrical quantity", "Bemessungswert einer geometrischen Größe");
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
    let tolerance = member.dimension_tolerance.abs();
    let length = |value: f64| Quantity::new(QuantityKind::Length, value);
    let builder = base(document, member, "e11.geometry", "§4.3", "designDimension", title);
    let range = copy(
        format!("a_d = a_nom ± Δa = {:.4} ± {tolerance:.4} m", member.nominal_dimension),
        format!("a_d = a_nom ± Δa = {} ± {} m", semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", member.nominal_dimension)), semio_s_plugin_norm_compliance::german_number(format_args!("{tolerance:.4}"))),
    );
    if member.design_dimension <= 0.0 {
        report.push(builder.informative(length(member.nominal_dimension - tolerance)).explanation(range).build());
        return;
    }
    let deviation = (member.design_dimension - member.nominal_dimension).abs();
    let mut builder = builder.minimum(length(deviation), length(tolerance));
    if reaches(deviation, tolerance) {
        builder = open_basis(builder, range, copy("The check stays open: the deviation is large enough, but the document does not hold whether a larger or a smaller dimension is unfavourable.", "Der Nachweis bleibt offen: Die Abweichung ist groß genug, das Dokument enthält aber nicht, ob ein größeres oder ein kleineres Maß ungünstig ist."));
    } else {
        builder = builder.explanation(range);
        let side = if member.design_dimension >= member.nominal_dimension { 1.0 } else { -1.0 };
        let required = member.nominal_dimension + side * tolerance;
        builder = builder.remedy(Remedy::exactly(subject(member, "designDimension"), length(member.design_dimension), length(required), copy(format!("Set a_d to {required:.4} m (a_nom {} Δa).", if side > 0.0 { "+" } else { "−" }), format!("a_d auf {} m setzen (a_nom {} Δa).", semio_s_plugin_norm_compliance::german_number(format_args!("{required:.4}")), if side > 0.0 { "+" } else { "−" }))));
    }
    report.push(builder.build());
}

/// 🧮️ E90.12 (§5.1.1-5.1.4): first-order theory needs α_cr ≥ 10 with elastic and ≥ 15 with plastic analysis (EN 1993-1-1, 5.2.1(3), Eq. 5.1). The document does not hold whether the analysis is plastic, so 15 is the limit, below 10 fails and in between the row warns that elastic analysis only is covered. Below 1 the member fails by second-order theory too, because it buckles below its design load.
pub(super) fn push_analysis_model(report: &mut CheckReport, document: &En1990Snapshot, member: &Member) {
    let alpha = member.member_alpha_cr;
    if alpha <= 0.0 {
        let (row, clause) = (format!("en1990.e12.analysis.{}", member.id), ClauseId::new("EN 1990", "§5.1.1", "§5.1.1"));
        let title = copy("Analysis model against α_cr", "Berechnungsmodell gegenüber α_cr");
        return report.push(if member.second_order_analysis >= 0.5 {
            missing_input(row, PART, clause, title, document.annex, CheckStatus::UnverifiedBasis, vec![(subject(member, "memberAlphaCr"), copy("Enter the critical load factor α_cr.", "Den Verzweigungslastfaktor α_cr eintragen."))], copy("A second-order analysis is declared, but α_cr is not entered.", "Eine Berechnung nach Theorie 2. Ordnung ist angegeben, α_cr ist aber nicht eingetragen."))
        } else {
            not_applicable(row, PART, clause, subject(member, "memberAlphaCr"), title, document.annex, copy("No α_cr and no second-order analysis are entered. The document holds no axial force: enter α_cr if the member is in compression.", "Es sind weder α_cr noch eine Berechnung nach Theorie 2. Ordnung eingetragen. Das Dokument enthält keine Normalkraft: α_cr eintragen, wenn das Bauteil gedrückt ist."))
        });
    }
    let elastic = ndp(document.annex, "ndp.en1993.1-1.alpha-cr-first-order.elastic");
    let plastic = ndp(document.annex, "ndp.en1993.1-1.alpha-cr-first-order.plastic");
    let second = member.second_order_analysis >= 0.5;
    let builder = base(document, member, "e12.analysis", "§5.1.1", "secondOrderAnalysis", ("Analysis model against α_cr", "Berechnungsmodell gegenüber α_cr"));
    let text = copy(
        format!("α_cr = {alpha:.2} against the first-order limits {elastic:.1} (elastic analysis) and {plastic:.1} (plastic analysis) of EN 1993-1-1, 5.2.1(3); {} analysis declared", if second { "second-order" } else { "first-order" }),
        format!("α_cr = {} gegenüber den Grenzen {} (elastische Berechnung) und {} (plastische Berechnung) für Theorie 1. Ordnung nach EN 1993-1-1, 5.2.1(3); angesetzt: Theorie {}. Ordnung", semio_s_plugin_norm_compliance::german_number(format_args!("{alpha:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{elastic:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{plastic:.1}")), if second { 2 } else { 1 }),
    );
    let builder = if second && alpha < 1.0 {
        builder.minimum(q_dim(alpha), q_dim(1.0)).explanation(copy(format!("{}. The design load exceeds the elastic critical load: the member buckles, whatever theory is used", text.en), format!("{}. Die Bemessungslast überschreitet die ideale Verzweigungslast: Das Bauteil knickt, unabhängig von der Theorie", text.de))).remedy(Remedy::at_least(subject(member, "memberAlphaCr"), q_dim(alpha), q_dim(1.0), copy("Stiffen the member or reduce its load until α_cr is above 1.", "Das Bauteil aussteifen oder entlasten, bis α_cr über 1 liegt.")))
    } else if second {
        builder.informative(q_dim(alpha)).explanation(text)
    } else if alpha < elastic {
        builder.minimum(q_dim(alpha), q_dim(plastic)).explanation(text).remedy(Remedy::exactly(subject(member, "secondOrderAnalysis"), q_dim(0.0), q_dim(1.0), copy("Analyse by second-order theory (set the flag to 1) or stiffen the member until α_cr reaches the limit.", "Nach Theorie 2. Ordnung rechnen (Kennzeichen auf 1) oder das Bauteil aussteifen, bis α_cr die Grenze erreicht.")))
    } else if alpha < plastic {
        builder.minimum(q_dim(alpha), q_dim(plastic)).status(CheckStatus::Warning).explanation(copy(format!("{}. First-order theory is covered for elastic analysis only", text.en), format!("{}. Theorie 1. Ordnung ist nur bei elastischer Berechnung zulässig", text.de)))
    } else {
        builder.minimum(q_dim(alpha), q_dim(plastic)).explanation(text)
    };
    report.push(builder.ndps(&["ndp.en1993.1-1.alpha-cr-first-order.elastic", "ndp.en1993.1-1.alpha-cr-first-order.plastic"]).ndp_reads().build());
}
//#endregion 🔖️ComplianceReport
