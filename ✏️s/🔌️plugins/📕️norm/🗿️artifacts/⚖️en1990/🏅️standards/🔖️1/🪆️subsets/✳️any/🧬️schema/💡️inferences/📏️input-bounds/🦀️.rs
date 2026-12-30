//! 📏️ Input bounds of the EN 1990 report: the snapshot schema declares `minimum: 0` for every number whose sign has no meaning, but mutations and readers accept every finite number. Each value below its bound fails here under the label of its field. See [`super`].

use super::*;

//#region 🔖️ComplianceReport
/// 📏️ One number of the document that must not be negative: the schema definition and field that bound it (an empty definition is the document itself), its value, its path, its check id and the label of its row.
pub struct InputBound {
    pub definition: &'static str,
    pub field: &'static str,
    pub value: f64,
    pub path: String,
    pub id: String,
    label: LocalizedCopy,
}

/// 🗂️ Every bounded number of the document in schema order.
pub fn input_bounds(document: &En1990Snapshot) -> Vec<InputBound> {
    let mut out = Vec::new();
    let mut add = |definition: &'static str, row: Option<(&str, &str)>, label: (&str, &str), fields: &[(&'static str, f64)]| {
        let (path, key) = row.map_or_else(Default::default, |(table, id)| (format!("{table}[id={id}]."), format!("{table}.{id}.")));
        out.extend(fields.iter().map(|&(field, value)| InputBound { definition, field, value, path: format!("{path}{field}"), id: format!("en1990.input.{key}{field}"), label: copy(label.0, label.1) }));
    };
    add("", None, ("Project", "Projekt"), &[
        ("designWorkingLifeYears", document.design_working_life_years),
        ("referencePeriodYears", document.reference_period_years),
    ]);
    for member in &document.members {
        add("Member", Some(("members", member.id.as_str())), (member.label_en.as_str(), member.label_de.as_str()), &[
            ("rdStr", member.rd_str),
            ("rdGeo", member.rd_geo),
            ("rdStrAccidental", member.rd_str_accidental),
            ("rdGeoAccidental", member.rd_geo_accidental),
            ("rdStrSeismic", member.rd_str_seismic),
            ("rdGeoSeismic", member.rd_geo_seismic),
            ("rdEquStab", member.rd_equ_stab),
            ("rdEquDestab", member.rd_equ_destab),
            ("rdFat", member.rd_fat),
            ("span", member.span),
            ("deflectionLimitRatio", member.deflection_limit_ratio),
            ("deflectionLimitRatioW3", member.deflection_limit_ratio_w3),
            ("slsLimitChar", member.sls_limit_char),
            ("slsLimitFreq", member.sls_limit_freq),
            ("slsLimitQp", member.sls_limit_qp),
            ("vibrationFrequency", member.vibration_frequency),
            ("vibrationFrequencyMin", member.vibration_frequency_min),
            ("frameHeight", member.frame_height),
            ("storeyHeight", member.storey_height),
            ("materialStrengthK", member.material_strength_k),
            ("materialConversionFactor", member.material_conversion_factor),
            ("materialPartialFactor", member.material_partial_factor),
            ("materialDesignStrength", member.material_design_strength),
            ("nominalDimension", member.nominal_dimension),
            ("designDimension", member.design_dimension),
            ("memberAlphaCr", member.member_alpha_cr),
            ("secondOrderAnalysis", member.second_order_analysis),
        ]);
    }
    for sls in &document.bridge_sls {
        add("BridgeSls", Some(("bridgeSls", sls.id.as_str())), ("Bridge serviceability", "Brücken-Gebrauchstauglichkeit"), &[
            ("deckAccelerationLimit", sls.deck_acceleration_limit),
            ("deckTwistLimit", sls.deck_twist_limit),
            ("bridgeDeflectionLimit", sls.bridge_deflection_limit),
            ("trackGauge", sls.track_gauge),
            ("lineSpeed", sls.line_speed),
            ("ballastDepth", sls.ballast_depth),
            ("deckMass", sls.deck_mass),
            ("naturalFrequency", sls.natural_frequency),
            ("basicWindSpeed", sls.basic_wind_speed),
            ("dampingRatio", sls.damping_ratio),
        ]);
    }
    for bin in &document.fatigue_spectra {
        add("FatigueSpectrum", Some(("fatigueSpectra", bin.id.as_str())), ("Fatigue spectrum", "Ermüdungskollektiv"), &[
            ("detailCategory", bin.detail_category),
            ("stressRange", bin.stress_range),
            ("cycles", bin.cycles),
        ]);
    }
    for analysis in &document.reliability_analyses {
        add("ReliabilityAnalysis", Some(("reliabilityAnalyses", analysis.id.as_str())), ("Reliability analysis", "Zuverlässigkeitsanalyse"), &[
            ("resistanceMean", analysis.resistance_mean),
            ("resistanceSd", analysis.resistance_sd),
            ("actionSd", analysis.action_sd),
            ("secondActionSd", analysis.second_action_sd),
        ]);
    }
    for series in &document.test_series {
        add("TestSeries", Some(("testSeries", series.id.as_str())), ("Test series", "Versuchsreihe"), &[
            ("mean", series.mean),
            ("stdDev", series.std_dev),
            ("variationKnown", series.variation_known),
            ("conversionFactor", series.conversion_factor),
            ("required", series.required),
            ("theoryVariation", series.theory_variation),
            ("theoryMean", series.theory_mean),
        ]);
    }
    for row in &document.factor_overrides {
        add("FactorOverride", Some(("factorOverrides", row.id.as_str())), ("Factor override", "Überschreibung eines Beiwerts"), &[
            ("value", row.value),
        ]);
    }
    out
}

/// 🚫️ Emits one failing check per number below its bound (or not finite); it compares nothing, so it carries no utilisation.
pub(super) fn push_input_bounds(report: &mut CheckReport, document: &En1990Snapshot) {
    for InputBound { field, value, path, id, label, .. } in input_bounds(document).into_iter().filter(|bound| !(bound.value.is_finite() && bound.value >= 0.0)) {
        let name = quoted(&[field]);
        report.push(missing_input(
            id,
            "EN 1990 input",
            ClauseId::new("EN 1990", "§1", "input"),
            copy(format!("Input {} is 0 or greater", name.en), format!("Eingabe {} ist mindestens 0", name.de)),
            document.annex,
            CheckStatus::Fail,
            vec![(SubjectRef::new(document.project_id.clone(), path, label), copy(format!("Enter {} as 0 or greater.", name.en), format!("{} mit mindestens 0 eintragen.", name.de)))],
            copy(format!("{} = {value} must be 0 or greater; the checks that read it are not valid.", name.en), format!("{} = {} muss mindestens 0 sein; die Nachweise, die den Wert lesen, sind nicht gültig.", name.de, semio_s_plugin_norm_compliance::german_number(format_args!("{value}")))),
        ));
    }
}
//#endregion 🔖️ComplianceReport
