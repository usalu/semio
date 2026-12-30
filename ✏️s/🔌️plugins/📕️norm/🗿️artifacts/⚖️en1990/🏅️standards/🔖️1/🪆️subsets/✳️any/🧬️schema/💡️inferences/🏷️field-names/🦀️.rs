//! 🏷️ Field names of the EN 1990 report: what a sentence calls a table or a field of the document, in the words of the editor and without their notes in brackets. See [`super`].

use super::*;

/// 🗂️ Document path, English and German label of every table and field a sentence names; the field names are unique in this list.
pub const LABELS: &[(&str, &str, &str)] = &[
    ("designWorkingLifeYears", "Design working life", "Nutzungsdauer"),
    ("referencePeriodYears", "Reference period T", "Bezugszeitraum T"),
    ("altitudeM", "Site altitude", "Standort-Höhe über NN"),
    ("supervisionLevel", "Supervision level", "Überwachungsstufe"),
    ("inspectionLevel", "Inspection level", "Inspektionsstufe"),
    ("permanents", "Permanent actions", "Ständige Einwirkungen"),
    ("variables", "Variable actions", "Veränderliche Einwirkungen"),
    ("accidentals", "Accidental actions", "Außergewöhnliche Einwirkungen"),
    ("seismics", "Seismic actions", "Seismische Einwirkungen"),
    ("members", "Members", "Bauteile"),
    ("members[].rdStr", "R_d STR", "R_d STR"),
    ("members[].rdGeo", "R_d GEO", "R_d GEO"),
    ("members[].rdStrAccidental", "R_d STR accidental", "R_d STR außergewöhnlich"),
    ("members[].rdGeoAccidental", "R_d GEO accidental", "R_d GEO außergewöhnlich"),
    ("members[].rdStrSeismic", "R_d STR seismic", "R_d STR Erdbeben"),
    ("members[].rdGeoSeismic", "R_d GEO seismic", "R_d GEO Erdbeben"),
    ("members[].rdEquStab", "R_d EQU stabilizing", "R_d EQU stabilisierend"),
    ("members[].rdEquDestab", "R_d EQU destabilizing", "R_d EQU destabilisierend"),
    ("members[].rdFat", "R_d FAT", "R_d FAT"),
    ("members[].span", "Span", "Spannweite"),
    ("members[].deflectionW1", "Deflection w1", "Durchbiegung w1"),
    ("members[].deflectionW3", "Deflection w3", "Durchbiegung w3"),
    ("members[].deflectionLimitRatio", "Deflection limit w_net,fin ≤ L/…", "Durchbiegungsgrenze w_net,fin ≤ L/…"),
    ("members[].deflectionLimitRatioW3", "Deflection limit w3 ≤ L/…", "Durchbiegungsgrenze w3 ≤ L/…"),
    ("members[].slsLimitChar", "SLS criterion C_d, characteristic", "GZG-Kriterium C_d, charakteristisch"),
    ("members[].slsLimitFreq", "SLS criterion C_d, frequent", "GZG-Kriterium C_d, häufig"),
    ("members[].slsLimitQp", "SLS criterion C_d, quasi-permanent", "GZG-Kriterium C_d, quasi-ständig"),
    ("members[].vibrationFrequency", "Natural frequency", "Eigenfrequenz"),
    ("members[].vibrationFrequencyMin", "Min. frequency", "Mindestfrequenz"),
    ("members[].frameHeight", "Frame height H", "Rahmenhöhe H"),
    ("members[].storeyHeight", "Storey height h", "Geschosshöhe h"),
    ("members[].materialStrengthK", "Characteristic material strength X_k", "Charakteristische Materialfestigkeit X_k"),
    ("members[].materialConversionFactor", "Conversion factor η", "Umrechnungsfaktor η"),
    ("members[].materialPartialFactor", "Material partial factor γ_m", "Teilsicherheitsbeiwert des Materials γ_m"),
    ("members[].materialDesignStrength", "Declared design strength X_d", "Angesetzte Bemessungsfestigkeit X_d"),
    ("members[].nominalDimension", "Nominal dimension a_nom", "Nennmaß a_nom"),
    ("members[].designDimension", "Declared design dimension a_d", "Angesetztes Bemessungsmaß a_d"),
    ("members[].memberAlphaCr", "Elastic critical load factor α_cr", "Verzweigungslastfaktor α_cr"),
    ("members[].secondOrderAnalysis", "Second-order analysis used", "Theorie 2. Ordnung angesetzt"),
    ("bridgeSls", "Bridge SLS criteria", "Brücken-GZG-Kriterien"),
    ("bridgeSls[].deckAcceleration", "Deck acceleration", "Deckbeschleunigung"),
    ("bridgeSls[].deckAccelerationLimit", "Deck acceleration limit", "Grenzbeschleunigung Deck"),
    ("bridgeSls[].deckTwist", "Deck twist", "Deckverwindung"),
    ("bridgeSls[].deckTwistLimit", "Deck twist limit", "Grenzverwindung Deck"),
    ("bridgeSls[].bridgeDeflection", "Bridge vertical deflection", "Vertikale Brückendurchbiegung"),
    ("bridgeSls[].bridgeDeflectionLimit", "Bridge deflection limit", "Grenzdurchbiegung Brücke"),
    ("bridgeSls[].trackGauge", "Track gauge", "Spurweite"),
    ("bridgeSls[].lineSpeed", "Maximum line speed", "Höchstgeschwindigkeit der Strecke"),
    ("bridgeSls[].ballastDepth", "Ballast depth", "Schotterhöhe"),
    ("bridgeSls[].deckMass", "Deck mass per length", "Deckmasse je Meter"),
    ("bridgeSls[].naturalFrequency", "Deck natural frequency", "Eigenfrequenz des Decks"),
    ("bridgeSls[].basicWindSpeed", "Basic wind speed v_b", "Basiswindgeschwindigkeit v_b"),
    ("bridgeSls[].dampingRatio", "Deck damping ratio ζ", "Dämpfungsgrad ζ des Decks"),
    ("fatigueSpectra", "Fatigue spectrum bins", "Ermüdungskollektiv-Klassen"),
    ("fatigueSpectra[].detailCategory", "Detail category Δσ_C", "Kerbfall Δσ_C"),
    ("fatigueSpectra[].stressRange", "Stress range Δσ", "Spannungsschwingbreite Δσ"),
    ("fatigueSpectra[].cycles", "Cycles n", "Lastwechsel n"),
    ("reliabilityAnalyses", "Reliability analyses", "Zuverlässigkeitsanalysen"),
    ("reliabilityAnalyses[].resistanceMean", "Resistance mean μ_R", "Mittelwert Widerstand μ_R"),
    ("reliabilityAnalyses[].resistanceSd", "Resistance standard deviation σ_R", "Standardabweichung Widerstand σ_R"),
    ("reliabilityAnalyses[].actionMean", "Action mean μ_E", "Mittelwert Einwirkung μ_E"),
    ("reliabilityAnalyses[].actionSd", "Action standard deviation σ_E", "Standardabweichung Einwirkung σ_E"),
    ("reliabilityAnalyses[].secondActionMean", "Second action mean μ_E2", "Mittelwert der zweiten Einwirkung μ_E2"),
    ("reliabilityAnalyses[].secondActionSd", "Second action standard deviation σ_E2", "Standardabweichung der zweiten Einwirkung σ_E2"),
    ("testSeries", "Test series", "Versuchsreihen"),
    ("testSeries[].mean", "Sample mean m", "Stichprobenmittel m"),
    ("testSeries[].stdDev", "Sample standard deviation s", "Stichprobenstandardabweichung s"),
    ("testSeries[].variationKnown", "Known coefficient of variation V_X", "Bekannter Variationskoeffizient V_X"),
    ("testSeries[].conversionFactor", "Conversion factor η_d", "Umrechnungsfaktor η_d"),
    ("testSeries[].required", "Required design value", "Geforderter Bemessungswert"),
    ("testSeries[].theoryVariation", "Theory scatter V_rt", "Streuung der Basisvariablen V_rt"),
    ("testSeries[].theoryMean", "Theory mean", "Rechenwert des Modells"),
    ("placements", "Placements", "Platzierungen"),
    ("cases", "Design cases", "Bemessungsfälle"),
    ("factorOverrides", "Factor overrides", "Faktorüberschreibungen"),
    ("factorOverrides[].value", "Override value", "Überschreibungswert"),
    ("trafficGroups", "Traffic load groups", "Verkehrslastgruppen"),
];

/// 🏷️ The label of a table or a field by its name in the document.
pub fn field_name(name: &str) -> LocalizedCopy {
    let row = LABELS.iter().find(|(path, ..)| path.rsplit("].").next() == Some(name));
    debug_assert!(row.is_some(), "{name} has no label");
    row.map_or_else(|| copy(name, name), |(_, en, de)| copy(*en, *de))
}

/// 💬️ The labels of several fields in the quotation marks of each language, separated by commas.
pub(super) fn quoted(names: &[&str]) -> LocalizedCopy {
    let labels: Vec<LocalizedCopy> = names.iter().map(|name| field_name(name)).collect();
    let listed = |parts: Vec<String>| parts.join(", ");
    copy(listed(labels.iter().map(|label| format!("“{}”", label.en)).collect()), listed(labels.iter().map(|label| format!("„{}“", label.de)).collect()))
}
