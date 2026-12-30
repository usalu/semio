
use super::*;
use semio_s_artifact_norm_en1990_model::En1990Snapshot;

#[test]
fn every_editable_leaf_has_en_de_field_meta() {
    let wildcards = [
        "annex",
        "projectId",
        "structureKind",
        "altitudeM",
        "consequenceClass",
        "reliabilityClass",
        "designWorkingLifeCategory",
        "designWorkingLifeYears",
        "referencePeriodYears",
        "supervisionLevel",
        "inspectionLevel",
        "betaComputed",
        "permanents",
        "permanents[].id",
        "permanents[].kind",
        "permanents[].gk",
        "variables",
        "variables[].id",
        "variables[].category",
        "variables[].qk",
        "accidentals",
        "accidentals[].id",
        "accidentals[].ad",
        "seismics",
        "seismics[].id",
        "seismics[].aEk",
        "seismics[].importanceClass",
        "members",
        "members[].id",
        "members[].labelEn",
        "members[].labelDe",
        "members[].rdStr",
        "members[].rdGeo",
        "members[].rdStrAccidental",
        "members[].rdGeoAccidental",
        "members[].rdStrSeismic",
        "members[].rdGeoSeismic",
        "members[].rdEquStab",
        "members[].rdEquDestab",
        "members[].rdFat",
        "members[].span",
        "members[].precamber",
        "members[].deflectionW1",
        "members[].deflectionW2",
        "members[].deflectionW3",
        "members[].deflectionLimitRatio",
        "members[].deflectionLimitRatioW3",
        "members[].slsLimitChar",
        "members[].slsLimitFreq",
        "members[].slsLimitQp",
        "members[].vibrationFrequency",
        "members[].vibrationFrequencyMin",
        "members[].frameHeight",
        "members[].frameDrift",
        "members[].storeyHeight",
        "members[].storeyDrift",
        "members[].materialStrengthK",
        "members[].materialConversionFactor",
        "members[].materialPartialFactor",
        "members[].materialDesignStrength",
        "members[].nominalDimension",
        "members[].dimensionTolerance",
        "members[].designDimension",
        "members[].memberAlphaCr",
        "members[].secondOrderAnalysis",
        "bridgeSls",
        "bridgeSls[].id",
        "bridgeSls[].memberId",
        "bridgeSls[].deckAcceleration",
        "bridgeSls[].deckAccelerationLimit",
        "bridgeSls[].deckTwist",
        "bridgeSls[].deckTwistLimit",
        "bridgeSls[].bridgeDeflection",
        "bridgeSls[].bridgeDeflectionLimit",
        "bridgeSls[].trackGauge",
        "bridgeSls[].lineSpeed",
        "bridgeSls[].ballastDepth",
        "bridgeSls[].deckMass",
        "bridgeSls[].naturalFrequency",
        "bridgeSls[].endRotation",
        "bridgeSls[].basicWindSpeed",
        "bridgeSls[].dampingRatio",
        "effects",
        "effects[].memberId",
        "effects[].actionId",
        "effects[].influence",
        "variables[].group",
        "fatigueSpectra",
        "reliabilityAnalyses",
        "testSeries",
        "fatigueSpectra[].id",
        "fatigueSpectra[].memberId",
        "fatigueSpectra[].detailCategory",
        "fatigueSpectra[].stressRange",
        "fatigueSpectra[].cycles",
        "reliabilityAnalyses[].id",
        "reliabilityAnalyses[].resistanceDistribution",
        "reliabilityAnalyses[].resistanceMean",
        "reliabilityAnalyses[].resistanceSd",
        "reliabilityAnalyses[].actionDistribution",
        "reliabilityAnalyses[].actionMean",
        "reliabilityAnalyses[].actionSd",
        "testSeries[].id",
        "testSeries[].quantity",
        "testSeries[].distribution",
        "testSeries[].sampleSize",
        "testSeries[].mean",
        "testSeries[].stdDev",
        "testSeries[].variationKnown",
        "testSeries[].conversionFactor",
        "testSeries[].required",
        "placements",
        "placements[].id",
        "placements[].x",
        "placements[].y",
        "placements[].z",
        "placements[].yaw",
        "factorOverrides",
        "factorOverrides[].id",
        "factorOverrides[].factor",
        "factorOverrides[].target",
        "factorOverrides[].value",
        "factorOverrides[].justification",
        "trafficGroups",
        "trafficGroups[].id",
        "trafficGroups[].group",
        "trafficGroups[].variableId",
    ];
    for path in wildcards {
        let meta = en1990_field_meta(path).unwrap_or_else(|| panic!("missing field meta for {path}"));
        assert!(!meta.label.en.is_empty(), "empty en for {path}");
        assert!(!meta.label.de.is_empty(), "empty de for {path}");
        if let Some(choices) = meta.choices() {
            for c in choices {
                assert!(!c.label_en.is_empty(), "empty choice en for {path}");
                assert!(!c.label_de.is_empty(), "empty choice de for {path}");
                assert!(
                    c.label_en != c.value || c.value.len() <= 5,
                    "choice label must be human text for {path} value={}",
                    c.value
                );
            }
        }
    }
    let doc = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let concrete = [
        "projectId",
        "structureKind",
        "designWorkingLifeCategory",
        "permanents[id=G-sup].gk",
        "variables[id=Q-office].category",
        "variables[id=Q-office].qk",
        "members[id=beam-B1].rdStr",
        "members[id=beam-B1].rdGeo",
        "bridgeSls[].deckAcceleration",
        "effects[].influence",
    ];
    for path in concrete {
        let meta = en1990_field_meta(path).unwrap_or_else(|| panic!("missing field meta for concrete {path}"));
        assert!(!meta.label.en.is_empty(), "empty en for {path}");
        assert!(!meta.label.de.is_empty(), "empty de for {path}");
    }
    let _ = doc;
}

/// 🏷️ The report calls every table and field as the editor does; only a note in brackets at the end of an editor label may be missing.
#[test]
fn the_report_names_the_fields_as_the_editor_labels_them() {
    let same = |report: &str, editor: &str| editor == report || editor.strip_prefix(report).is_some_and(|note| note.starts_with(" (") && note.ends_with(')'));
    let mut seen = std::collections::BTreeSet::new();
    for (path, en, de) in semio_s_artifact_norm_en1990_inferences::field_names::LABELS {
        let label = describe_en1990_field(path).unwrap_or_else(|| panic!("{path}")).label;
        assert!(same(en, &label.en) && same(de, &label.de), "{path}: {en} | {de} against {label:?}");
        assert!(seen.insert(path.rsplit("].").next()), "{path} is named twice");
    }
}
