//! 🕳️ The optional fields of the document as rows of the properties window and of the sheets. An empty one is absent from the value tree, so no window would ever offer it; here it stands as an empty row, like the unset inputs of a design case. The document itself is not touched.

use semio_framework_value::DslValue;
use semio_s_plugin_norm_app_surface::case_input_tree;

/// 🕳️ Every optional field of the document, each list of rows written as `[]`.
pub const OPTIONAL_FIELDS: [&str; 19] = [
    "footings[].baseInterfaceFrictionDeg",
    "footings[].baseInterfaceReference",
    "footings[].loadCases[].precautionReference",
    "footings[].loadCases[].precautionAssessment",
    "footings[].loadCases[].precautionConclusion",
    "retainingWalls[].backfillSlopeDeg",
    "retainingWalls[].backBatterDeg",
    "retainingWalls[].baseFrictionDeg",
    "retainingWalls[].backfillSaturatedGamma",
    "retainingWalls[].weightArm",
    "slopes[].crestLoad",
    "footings[].loadCases[].horizontalPermanentLengthwise",
    "footings[].loadCases[].momentPermanentLengthwise",
    "footings[].loadCases[].variableActions[].horizontalLengthwise",
    "footings[].loadCases[].variableActions[].momentLengthwise",
    "pileGroups[].blockBearingFactor",
    "piles[].shaftMobilisationSettlement",
    "embeddedWalls[].passiveMobilisation",
    "anchors[].spacing",
];

/// 🪟️ The value tree the properties window shows: the unset case inputs and the empty optional fields as empty rows.
pub fn window_tree(tree: &DslValue) -> DslValue {
    sheet_tree(case_input_tree::<semio_s_artifact_norm_en1997_checks::catalogue::En1997Cases>(tree))
}

/// 🖐️ The value tree the sheets show: the empty optional fields as empty rows.
pub fn sheet_tree(tree: DslValue) -> DslValue {
    OPTIONAL_FIELDS.iter().fold(tree, |tree, path| with_empty_row(&tree, path))
}

/// 🕳️ `value` with `null` at `path` wherever the row exists and the field does not.
fn with_empty_row(value: &DslValue, path: &str) -> DslValue {
    let DslValue::Object(entries) = value else { return value.clone() };
    let Some((list, rest)) = path.split_once("[].") else {
        if entries.iter().any(|(key, _)| key == path) {
            return value.clone();
        }
        return DslValue::object(entries.iter().cloned().chain([(path.to_owned(), DslValue::Null)]));
    };
    DslValue::object(entries.iter().map(|(key, child)| match child {
        DslValue::Array(rows) if key == list => (key.clone(), DslValue::Array(rows.iter().map(|row| with_empty_row(row, rest)).collect())),
        _ => (key.clone(), child.clone()),
    }))
}
