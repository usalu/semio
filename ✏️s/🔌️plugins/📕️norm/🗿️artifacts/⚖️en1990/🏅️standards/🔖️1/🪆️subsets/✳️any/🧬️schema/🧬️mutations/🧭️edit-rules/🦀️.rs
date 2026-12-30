//! 🧭️ The `setField` / `insertItem` / `removeItem` / `applyRemedy` vocabulary of the EN1990 editor: which value-tree path raises which concrete kind.

use semio_s_plugin_norm_app_surface_live_core::{IdRemoval, InsertItemRule, NormEdit, NormEditRules, RemoveItemRule, SelectorKey, SetFieldRule};
use semio_s_artifact_norm_en1990_model::En1990Snapshot;
use semio_framework_value::{DslValue, ToValue};
use semio_s_artifact_norm_en1990_mutations::En1990Mutation;

/// 📚 Every path an EN1990 editor edit resolves, one rule per kind that sets, inserts or removes through it.
pub const EDIT_RULES: NormEditRules = NormEditRules {
    set_field_arguments: &[],
    move_item: &[],
    set_field: &[
        SetFieldRule { path: "referencePeriodYears", kind: "change-reference-period-years", selectors: &[], value: "newReferencePeriodYears" },
        SetFieldRule { path: "consequenceClass", kind: "change-consequence-class", selectors: &[], value: "newConsequenceClass" },
        SetFieldRule { path: "altitudeM", kind: "change-altitude-m", selectors: &[], value: "newAltitudeM" },
        SetFieldRule { path: "annex", kind: "change-annex", selectors: &[], value: "newAnnex" },
        SetFieldRule { path: "reliabilityClass", kind: "change-reliability-class", selectors: &[], value: "newReliabilityClass" },
        SetFieldRule { path: "projectId", kind: "change-project-id", selectors: &[], value: "newProjectId" },
        SetFieldRule { path: "supervisionLevel", kind: "change-supervision-level", selectors: &[], value: "newSupervisionLevel" },
        SetFieldRule { path: "designWorkingLifeCategory", kind: "change-design-working-life-category", selectors: &[], value: "newDesignWorkingLifeCategory" },
        SetFieldRule { path: "designWorkingLifeYears", kind: "change-design-working-life-years", selectors: &[], value: "newDesignWorkingLifeYears" },
        SetFieldRule { path: "betaComputed", kind: "change-beta-computed", selectors: &[], value: "newBetaComputed" },
        SetFieldRule { path: "inspectionLevel", kind: "change-inspection-level", selectors: &[], value: "newInspectionLevel" },
        SetFieldRule { path: "permanents[].kind", kind: "change-permanent-kind", selectors: &[SelectorKey::Id("id")], value: "newKind" },
        SetFieldRule { path: "permanents[].gk", kind: "change-permanent-gk", selectors: &[SelectorKey::Id("id")], value: "newGk" },
        SetFieldRule { path: "variables[].category", kind: "change-variable-category", selectors: &[SelectorKey::Id("id")], value: "newCategory" },
        SetFieldRule { path: "variables[].qk", kind: "change-variable-qk", selectors: &[SelectorKey::Id("id")], value: "newQk" },
        SetFieldRule { path: "variables[].group", kind: "change-variable-group", selectors: &[SelectorKey::Id("id")], value: "newGroup" },
        SetFieldRule { path: "accidentals[].ad", kind: "change-accidental-ad", selectors: &[SelectorKey::Id("id")], value: "newAd" },
        SetFieldRule { path: "seismics[].aEk", kind: "change-seismic-a-ek", selectors: &[SelectorKey::Id("id")], value: "newAEk" },
        SetFieldRule { path: "seismics[].importanceClass", kind: "change-seismic-importance-class", selectors: &[SelectorKey::Id("id")], value: "newImportanceClass" },
        SetFieldRule { path: "members[].labelEn", kind: "change-member-label-en", selectors: &[SelectorKey::Id("id")], value: "newLabelEn" },
        SetFieldRule { path: "members[].labelDe", kind: "change-member-label-de", selectors: &[SelectorKey::Id("id")], value: "newLabelDe" },
        SetFieldRule { path: "members[].rdStr", kind: "change-member-rd-str", selectors: &[SelectorKey::Id("id")], value: "newRdStr" },
        SetFieldRule { path: "members[].rdGeo", kind: "change-member-rd-geo", selectors: &[SelectorKey::Id("id")], value: "newRdGeo" },
        SetFieldRule { path: "members[].rdStrAccidental", kind: "change-member-rd-str-accidental", selectors: &[SelectorKey::Id("id")], value: "newRdStrAccidental" },
        SetFieldRule { path: "members[].rdGeoAccidental", kind: "change-member-rd-geo-accidental", selectors: &[SelectorKey::Id("id")], value: "newRdGeoAccidental" },
        SetFieldRule { path: "members[].rdStrSeismic", kind: "change-member-rd-str-seismic", selectors: &[SelectorKey::Id("id")], value: "newRdStrSeismic" },
        SetFieldRule { path: "members[].rdGeoSeismic", kind: "change-member-rd-geo-seismic", selectors: &[SelectorKey::Id("id")], value: "newRdGeoSeismic" },
        SetFieldRule { path: "members[].rdEquStab", kind: "change-member-rd-equ-stab", selectors: &[SelectorKey::Id("id")], value: "newRdEquStab" },
        SetFieldRule { path: "members[].rdEquDestab", kind: "change-member-rd-equ-destab", selectors: &[SelectorKey::Id("id")], value: "newRdEquDestab" },
        SetFieldRule { path: "members[].rdFat", kind: "change-member-rd-fat", selectors: &[SelectorKey::Id("id")], value: "newRdFat" },
        SetFieldRule { path: "members[].span", kind: "change-member-span", selectors: &[SelectorKey::Id("id")], value: "newSpan" },
        SetFieldRule { path: "members[].precamber", kind: "change-member-precamber", selectors: &[SelectorKey::Id("id")], value: "newPrecamber" },
        SetFieldRule { path: "members[].deflectionW1", kind: "change-member-deflection-w1", selectors: &[SelectorKey::Id("id")], value: "newDeflectionW1" },
        SetFieldRule { path: "members[].deflectionW2", kind: "change-member-deflection-w2", selectors: &[SelectorKey::Id("id")], value: "newDeflectionW2" },
        SetFieldRule { path: "members[].deflectionW3", kind: "change-member-deflection-w3", selectors: &[SelectorKey::Id("id")], value: "newDeflectionW3" },
        SetFieldRule { path: "members[].deflectionLimitRatio", kind: "change-member-defl-limit-ratio", selectors: &[SelectorKey::Id("id")], value: "newDeflectionLimitRatio" },
        SetFieldRule { path: "members[].deflectionLimitRatioW3", kind: "change-member-defl-limit-ratio-w3", selectors: &[SelectorKey::Id("id")], value: "newDeflectionLimitRatioW3" },
        SetFieldRule { path: "members[].slsLimitChar", kind: "change-member-sls-limit-char", selectors: &[SelectorKey::Id("id")], value: "newSlsLimitChar" },
        SetFieldRule { path: "members[].slsLimitFreq", kind: "change-member-sls-limit-freq", selectors: &[SelectorKey::Id("id")], value: "newSlsLimitFreq" },
        SetFieldRule { path: "members[].slsLimitQp", kind: "change-member-sls-limit-qp", selectors: &[SelectorKey::Id("id")], value: "newSlsLimitQp" },
        SetFieldRule { path: "members[].vibrationFrequency", kind: "change-member-vibration-frequency", selectors: &[SelectorKey::Id("id")], value: "newVibrationFrequency" },
        SetFieldRule { path: "members[].vibrationFrequencyMin", kind: "change-member-vib-freq-min", selectors: &[SelectorKey::Id("id")], value: "newVibrationFrequencyMin" },
        SetFieldRule { path: "bridgeSls[].memberId", kind: "change-bridge-member-id", selectors: &[SelectorKey::Id("id")], value: "newMemberId" },
        SetFieldRule { path: "bridgeSls[].deckAcceleration", kind: "change-bridge-deck-acceleration", selectors: &[SelectorKey::Id("id")], value: "newDeckAcceleration" },
        SetFieldRule { path: "bridgeSls[].deckAccelerationLimit", kind: "change-bridge-deck-accel-limit", selectors: &[SelectorKey::Id("id")], value: "newDeckAccelerationLimit" },
        SetFieldRule { path: "bridgeSls[].deckTwist", kind: "change-bridge-deck-twist", selectors: &[SelectorKey::Id("id")], value: "newDeckTwist" },
        SetFieldRule { path: "bridgeSls[].deckTwistLimit", kind: "change-bridge-deck-twist-limit", selectors: &[SelectorKey::Id("id")], value: "newDeckTwistLimit" },
        SetFieldRule { path: "bridgeSls[].bridgeDeflection", kind: "change-bridge-deflection", selectors: &[SelectorKey::Id("id")], value: "newBridgeDeflection" },
        SetFieldRule { path: "bridgeSls[].bridgeDeflectionLimit", kind: "change-bridge-deflection-limit", selectors: &[SelectorKey::Id("id")], value: "newBridgeDeflectionLimit" },
        SetFieldRule { path: "effects[].memberId", kind: "change-effect-member-id", selectors: &[SelectorKey::Index("index")], value: "newMemberId" },
        SetFieldRule { path: "effects[].actionId", kind: "change-effect-action-id", selectors: &[SelectorKey::Index("index")], value: "newActionId" },
        SetFieldRule { path: "effects[].influence", kind: "change-effect-influence", selectors: &[SelectorKey::Index("index")], value: "newInfluence" },
        SetFieldRule { path: "fatigueSpectra[].memberId", kind: "change-fatigue-member-id", selectors: &[SelectorKey::Id("id")], value: "newMemberId" },
        SetFieldRule { path: "fatigueSpectra[].detailCategory", kind: "change-fatigue-detail-category", selectors: &[SelectorKey::Id("id")], value: "newDetailCategory" },
        SetFieldRule { path: "fatigueSpectra[].stressRange", kind: "change-fatigue-stress-range", selectors: &[SelectorKey::Id("id")], value: "newStressRange" },
        SetFieldRule { path: "fatigueSpectra[].cycles", kind: "change-fatigue-cycles", selectors: &[SelectorKey::Id("id")], value: "newCycles" },
        SetFieldRule { path: "reliabilityAnalyses[].resistanceDistribution", kind: "change-reliability-resistance-dist", selectors: &[SelectorKey::Id("id")], value: "newResistanceDistribution" },
        SetFieldRule { path: "reliabilityAnalyses[].resistanceMean", kind: "change-reliability-resistance-mean", selectors: &[SelectorKey::Id("id")], value: "newResistanceMean" },
        SetFieldRule { path: "reliabilityAnalyses[].resistanceSd", kind: "change-reliability-resistance-sd", selectors: &[SelectorKey::Id("id")], value: "newResistanceSd" },
        SetFieldRule { path: "reliabilityAnalyses[].actionDistribution", kind: "change-reliability-action-dist", selectors: &[SelectorKey::Id("id")], value: "newActionDistribution" },
        SetFieldRule { path: "reliabilityAnalyses[].actionMean", kind: "change-reliability-action-mean", selectors: &[SelectorKey::Id("id")], value: "newActionMean" },
        SetFieldRule { path: "reliabilityAnalyses[].actionSd", kind: "change-reliability-action-sd", selectors: &[SelectorKey::Id("id")], value: "newActionSd" },
        SetFieldRule { path: "testSeries[].quantity", kind: "change-test-quantity", selectors: &[SelectorKey::Id("id")], value: "newQuantity" },
        SetFieldRule { path: "testSeries[].pairs", kind: "change-test-pairs", selectors: &[SelectorKey::Id("id")], value: "newPairs" },
        SetFieldRule { path: "testSeries[].distribution", kind: "change-test-distribution", selectors: &[SelectorKey::Id("id")], value: "newDistribution" },
        SetFieldRule { path: "testSeries[].sampleSize", kind: "change-test-sample-size", selectors: &[SelectorKey::Id("id")], value: "newSampleSize" },
        SetFieldRule { path: "testSeries[].mean", kind: "change-test-mean", selectors: &[SelectorKey::Id("id")], value: "newMean" },
        SetFieldRule { path: "testSeries[].stdDev", kind: "change-test-std-dev", selectors: &[SelectorKey::Id("id")], value: "newStdDev" },
        SetFieldRule { path: "testSeries[].variationKnown", kind: "change-test-variation-known", selectors: &[SelectorKey::Id("id")], value: "newVariationKnown" },
        SetFieldRule { path: "testSeries[].conversionFactor", kind: "change-test-conversion-factor", selectors: &[SelectorKey::Id("id")], value: "newConversionFactor" },
        SetFieldRule { path: "testSeries[].required", kind: "change-test-required", selectors: &[SelectorKey::Id("id")], value: "newRequired" },
        SetFieldRule { path: "testSeries[].theoryVariation", kind: "change-test-theory-variation", selectors: &[SelectorKey::Id("id")], value: "newTheoryVariation" },
        SetFieldRule { path: "placements[].x", kind: "change-placement-x", selectors: &[SelectorKey::Id("id")], value: "newX" },
        SetFieldRule { path: "placements[].y", kind: "change-placement-y", selectors: &[SelectorKey::Id("id")], value: "newY" },
        SetFieldRule { path: "placements[].z", kind: "change-placement-z", selectors: &[SelectorKey::Id("id")], value: "newZ" },
        SetFieldRule { path: "placements[].yaw", kind: "change-placement-yaw", selectors: &[SelectorKey::Id("id")], value: "newYaw" },
        SetFieldRule { path: "structureKind", kind: "change-structure-kind", selectors: &[], value: "newStructureKind" },
        SetFieldRule { path: "cases[].labelEn", kind: "change-case-label-en", selectors: &[SelectorKey::Id("caseId")], value: "newValue" },
        SetFieldRule { path: "cases[].labelDe", kind: "change-case-label-de", selectors: &[SelectorKey::Id("caseId")], value: "newValue" },
        SetFieldRule { path: "cases[].entryId", kind: "change-case-entry-id", selectors: &[SelectorKey::Id("caseId")], value: "newValue" },
        SetFieldRule { path: "cases[].numbers[].value", kind: "change-case-number", selectors: &[SelectorKey::Id("caseId"), SelectorKey::Id("key")], value: "value" },
        SetFieldRule { path: "cases[].texts[].value", kind: "change-case-text", selectors: &[SelectorKey::Id("caseId"), SelectorKey::Id("key")], value: "value" },
        SetFieldRule { path: "members[].frameHeight", kind: "change-member-frame-height", selectors: &[SelectorKey::Id("id")], value: "newFrameHeight" },
        SetFieldRule { path: "members[].frameDrift", kind: "change-member-frame-drift", selectors: &[SelectorKey::Id("id")], value: "newFrameDrift" },
        SetFieldRule { path: "members[].storeyHeight", kind: "change-member-storey-height", selectors: &[SelectorKey::Id("id")], value: "newStoreyHeight" },
        SetFieldRule { path: "members[].storeyDrift", kind: "change-member-storey-drift", selectors: &[SelectorKey::Id("id")], value: "newStoreyDrift" },
        SetFieldRule { path: "bridgeSls[].trackGauge", kind: "change-bridge-track-gauge", selectors: &[SelectorKey::Id("id")], value: "newTrackGauge" },
        SetFieldRule { path: "bridgeSls[].lineSpeed", kind: "change-bridge-line-speed", selectors: &[SelectorKey::Id("id")], value: "newLineSpeed" },
        SetFieldRule { path: "bridgeSls[].ballastDepth", kind: "change-bridge-ballast-depth", selectors: &[SelectorKey::Id("id")], value: "newBallastDepth" },
        SetFieldRule { path: "bridgeSls[].deckMass", kind: "change-bridge-deck-mass", selectors: &[SelectorKey::Id("id")], value: "newDeckMass" },
        SetFieldRule { path: "bridgeSls[].naturalFrequency", kind: "change-bridge-natural-frequency", selectors: &[SelectorKey::Id("id")], value: "newNaturalFrequency" },
        SetFieldRule { path: "bridgeSls[].endRotation", kind: "change-bridge-end-rotation", selectors: &[SelectorKey::Id("id")], value: "newEndRotation" },
        SetFieldRule { path: "bridgeSls[].basicWindSpeed", kind: "change-bridge-basic-wind-speed", selectors: &[SelectorKey::Id("id")], value: "newBasicWindSpeed" },
        SetFieldRule { path: "members[].materialStrengthK", kind: "change-member-material-strength-k", selectors: &[SelectorKey::Id("id")], value: "newMaterialStrengthK" },
        SetFieldRule { path: "members[].materialConversionFactor", kind: "change-member-material-conv-factor", selectors: &[SelectorKey::Id("id")], value: "newMaterialConversionFactor" },
        SetFieldRule { path: "members[].materialPartialFactor", kind: "change-member-mat-partial-factor", selectors: &[SelectorKey::Id("id")], value: "newMaterialPartialFactor" },
        SetFieldRule { path: "members[].materialDesignStrength", kind: "change-member-mat-design-strength", selectors: &[SelectorKey::Id("id")], value: "newMaterialDesignStrength" },
        SetFieldRule { path: "members[].nominalDimension", kind: "change-member-nominal-dimension", selectors: &[SelectorKey::Id("id")], value: "newNominalDimension" },
        SetFieldRule { path: "members[].dimensionTolerance", kind: "change-member-dimension-tolerance", selectors: &[SelectorKey::Id("id")], value: "newDimensionTolerance" },
        SetFieldRule { path: "members[].designDimension", kind: "change-member-design-dimension", selectors: &[SelectorKey::Id("id")], value: "newDesignDimension" },
        SetFieldRule { path: "members[].memberAlphaCr", kind: "change-member-member-alpha-cr", selectors: &[SelectorKey::Id("id")], value: "newMemberAlphaCr" },
        SetFieldRule { path: "members[].secondOrderAnalysis", kind: "change-member-second-order-analysis", selectors: &[SelectorKey::Id("id")], value: "newSecondOrderAnalysis" },
        SetFieldRule { path: "bridgeSls[].dampingRatio", kind: "change-bridge-damping-ratio", selectors: &[SelectorKey::Id("id")], value: "newDampingRatio" },
        SetFieldRule { path: "factorOverrides[].factor", kind: "change-factor-override-factor", selectors: &[SelectorKey::Id("id")], value: "newFactor" },
        SetFieldRule { path: "factorOverrides[].target", kind: "change-factor-override-target", selectors: &[SelectorKey::Id("id")], value: "newTarget" },
        SetFieldRule { path: "factorOverrides[].value", kind: "change-factor-override-value", selectors: &[SelectorKey::Id("id")], value: "newValue" },
        SetFieldRule { path: "factorOverrides[].justification", kind: "change-factor-override-justif", selectors: &[SelectorKey::Id("id")], value: "newJustification" },
        SetFieldRule { path: "trafficGroups[].group", kind: "change-traffic-group-group", selectors: &[SelectorKey::Id("id")], value: "newGroup" },
        SetFieldRule { path: "trafficGroups[].variableId", kind: "change-traffic-group-variable-id", selectors: &[SelectorKey::Id("id")], value: "newVariableId" },
        SetFieldRule { path: "reliabilityAnalyses[].memberId", kind: "change-reliability-member-id", selectors: &[SelectorKey::Id("id")], value: "newMemberId" },
    ],
    insert_item: &[
        InsertItemRule { path: "permanents", kind: "insert-permanent", selectors: &[], index: "index", item: "item" },
        InsertItemRule { path: "seismics", kind: "insert-seismic", selectors: &[], index: "index", item: "item" },
        InsertItemRule { path: "accidentals", kind: "insert-accidental", selectors: &[], index: "index", item: "item" },
        InsertItemRule { path: "effects", kind: "insert-effect", selectors: &[], index: "index", item: "item" },
        InsertItemRule { path: "variables", kind: "insert-variable", selectors: &[], index: "index", item: "item" },
        InsertItemRule { path: "members", kind: "insert-member", selectors: &[], index: "index", item: "item" },
        InsertItemRule { path: "bridgeSls", kind: "insert-bridge-sls", selectors: &[], index: "index", item: "item" },
        InsertItemRule { path: "fatigueSpectra", kind: "insert-fatigue-spectrum", selectors: &[], index: "index", item: "item" },
        InsertItemRule { path: "reliabilityAnalyses", kind: "insert-reliability-analysis", selectors: &[], index: "index", item: "item" },
        InsertItemRule { path: "testSeries", kind: "insert-test-series", selectors: &[], index: "index", item: "item" },
        InsertItemRule { path: "placements", kind: "insert-placement", selectors: &[], index: "index", item: "item" },
        InsertItemRule { path: "cases", kind: "insert-case", selectors: &[], index: "index", item: "case" },
        InsertItemRule { path: "factorOverrides", kind: "insert-factor-override", selectors: &[], index: "index", item: "item" },
        InsertItemRule { path: "trafficGroups", kind: "insert-traffic-group", selectors: &[], index: "index", item: "item" },
    ],
    remove_item: &[
        RemoveItemRule { path: "effects", kind: "remove-effect", selectors: &[], index: "index" },
        RemoveItemRule { path: "permanents", kind: "remove-permanent", selectors: &[], index: "index" },
        RemoveItemRule { path: "variables", kind: "remove-variable", selectors: &[], index: "index" },
        RemoveItemRule { path: "seismics", kind: "remove-seismic", selectors: &[], index: "index" },
        RemoveItemRule { path: "accidentals", kind: "remove-accidental", selectors: &[], index: "index" },
        RemoveItemRule { path: "members", kind: "remove-member", selectors: &[], index: "index" },
        RemoveItemRule { path: "bridgeSls", kind: "remove-bridge-sls", selectors: &[], index: "index" },
        RemoveItemRule { path: "fatigueSpectra", kind: "remove-fatigue-spectrum", selectors: &[], index: "index" },
        RemoveItemRule { path: "reliabilityAnalyses", kind: "remove-reliability-analysis", selectors: &[], index: "index" },
        RemoveItemRule { path: "testSeries", kind: "remove-test-series", selectors: &[], index: "index" },
        RemoveItemRule { path: "placements", kind: "remove-placement", selectors: &[], index: "index" },
        RemoveItemRule { path: "factorOverrides", kind: "remove-factor-override", selectors: &[], index: "index" },
        RemoveItemRule { path: "trafficGroups", kind: "remove-traffic-group", selectors: &[], index: "index" },
    ],
};

/// 🆔️ Every collection of this family removed by row id, never by position.
pub const ID_REMOVALS: &[IdRemoval] = &[
        IdRemoval { path: "cases", kind: "remove-case", selectors: &[], id: "id" },
];

/// 🌱️ The starter row of an empty collection: the first row the insert tool places has no sibling to copy, so it is the neutral row of the kind with the id `<collection>-<index + 1>` (and the member or action ids of the document where the row links to them).
pub fn starter_row(document: &En1990Snapshot, collection: &str, index: usize) -> Option<DslValue> {
    use semio_s_artifact_norm_en1990_model::*;
    let id = format!("{collection}-{}", index + 1);
    let member = document.members.first().map(|member| member.id.clone()).unwrap_or_default();
    Some(match collection {
        "accidentals" => AccidentalAction { id, ad: 0.0 }.to_value(),
        "seismics" => SeismicAction { id, a_ek: 0.0, importance_class: ImportanceClass::II }.to_value(),
        "bridgeSls" => BridgeSls { id, member_id: member, deck_acceleration: 0.0, deck_acceleration_limit: 0.0, deck_twist: 0.0, deck_twist_limit: 0.0, bridge_deflection: 0.0, bridge_deflection_limit: 0.0, track_gauge: 0.0, line_speed: 0.0, ballast_depth: 0.0, deck_mass: 0.0, natural_frequency: 0.0, end_rotation: 0.0, basic_wind_speed: 0.0, damping_ratio: 0.0 }.to_value(),
        "placements" => Placement { id, x: 0.0, y: 0.0, z: 0.0, yaw: 0.0 }.to_value(),
        "fatigueSpectra" => FatigueSpectrum { id, member_id: member, detail_category: 0.0, stress_range: 0.0, cycles: 0.0 }.to_value(),
        "reliabilityAnalyses" => ReliabilityAnalysis { id, resistance_distribution: DistributionKind::Lognormal, resistance_mean: 0.0, resistance_sd: 0.0, action_distribution: DistributionKind::Gumbel, action_mean: 0.0, action_sd: 0.0, second_action_distribution: DistributionKind::Normal, second_action_mean: 0.0, second_action_sd: 0.0, member_id: String::new() }.to_value(),
        "testSeries" => TestSeries { id, quantity: String::new(), distribution: TestDistribution::Lognormal, sample_size: 0, mean: 0.0, std_dev: 0.0, variation_known: 0.0, conversion_factor: 1.0, required: 0.0, pairs: String::new(), theory_variation: 0.0, theory_mean: 0.0 }.to_value(),
        "factorOverrides" => FactorOverride { id, factor: FactorKind::Gamma, target: String::new(), value: 1.0, justification: String::new() }.to_value(),
        "trafficGroups" => TrafficGroup { id, group: LoadGroup::GR1A, variable_id: document.variables.first().map(|variable| variable.id.clone()).unwrap_or_default() }.to_value(),
        _ => return None,
    })
}

/// 🎯️ Resolves an editor edit into concrete kind mutations: row-id removals by [`ID_REMOVALS`], every other path through [`EDIT_RULES`]; an insertion without a row places the [`starter_row`] of its collection.
pub fn resolve_edit(document: &En1990Snapshot, edit: &NormEdit) -> Result<Vec<En1990Mutation>, String> {
    let seeded;
    let edit = match edit {
        NormEdit::InsertItem { path, index, value: None } => match starter_row(document, path, *index) {
            Some(row) => {
                seeded = NormEdit::InsertItem { path: path.clone(), index: *index, value: Some(row) };
                &seeded
            }
            None => edit,
        },
        _ => edit,
    };
    EDIT_RULES.resolve_with_id_removals(ID_REMOVALS, document, edit)
}
