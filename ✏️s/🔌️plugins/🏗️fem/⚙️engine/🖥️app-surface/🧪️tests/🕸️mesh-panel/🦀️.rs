use super::mesh_panel_spec::*;
use super::{fit_count, FemMeshLabels, FEM_MESH_LABELS_IDENTICAL_BY_DESIGN};

/// 🔢️ LAW: an open bound excludes its end, a closed one includes it, and a whole row refuses a fraction.
#[test]
fn a_number_spec_admits_exactly_its_interval() {
    assert!(MIN_ANGLE.admits(0.0) && MIN_ANGLE.admits(33.0) && !MIN_ANGLE.admits(33.5) && !MIN_ANGLE.admits(-0.1));
    assert!(!CORNER_ANGLE.admits(180.0) && !CORNER_ANGLE.admits(360.0) && CORNER_ANGLE.admits(200.0));
    assert!(SIZE_RATIO.admits(1.0) && !SIZE_RATIO.admits(0.0) && !SIZE_RATIO.admits(1.01));
    assert!(MAX_ELEMENTS.admits(1.0) && !MAX_ELEMENTS.admits(0.0) && !MAX_ELEMENTS.admits(10.5));
    assert!(GROWTH_RATE.admits(1.0) && !GROWTH_RATE.admits(0.99) && GROWTH_RATE.admits(1.0e9));
    assert!(!TOLERANCE.admits(0.0) && TOLERANCE.admits(1.0e-12) && !TOLERANCE.admits(f64::NAN) && !TOLERANCE.admits(f64::INFINITY));
}

/// 📐️ LAW: the range reads in mathematical notation and the default without a trailing `.0`.
#[test]
fn range_and_default_read_as_text() {
    assert_eq!(MIN_ANGLE.range_text(), "[0, 33]");
    assert_eq!(CORNER_ANGLE.range_text(), "(180, 360)");
    assert_eq!(SIZE_RATIO.range_text(), "(0, 1]");
    assert_eq!(GROWTH_RATE.range_text(), "[1, \u{221e})");
    assert_eq!(MAX_ELEMENTS.default_text().as_deref(), Some("50000"));
    assert_eq!(GLOBAL_SIZE.default_text(), None);
    assert_eq!(GROWTH_RATE.default_text().as_deref(), Some("1.3"));
}

/// 🔑️ LAW: every row names a distinct command field, so two rows can never write the same setting.
#[test]
fn every_row_names_a_distinct_field() {
    let mut fields: Vec<&str> = MESH_NUMBER_SPECS.iter().chain(SOLVER_NUMBER_SPECS.iter()).map(|spec| spec.field).collect();
    let total = fields.len();
    fields.sort_unstable();
    fields.dedup();
    assert_eq!(fields.len(), total);
}

/// 🇩🇪️ LAW: no mesh label ships English in its German slot, and the identity list names only declared fields that really are identical.
#[test]
fn the_mesh_labels_are_translated_except_those_identical_by_design() {
    let identical: std::collections::BTreeSet<&str> = FEM_MESH_LABELS_IDENTICAL_BY_DESIGN.iter().copied().collect();
    assert!(identical.is_subset(&FemMeshLabels::FIELD_NAMES.iter().copied().collect()));
    let mut english = Vec::new();
    FemMeshLabels::NATIVE_EN.for_each_label(|field, text| english.push((field, text.as_str().to_owned())));
    let mut index = 0;
    FemMeshLabels::NATIVE_DE.for_each_label(|field, text| {
        let (english_field, english_text) = &english[index];
        index += 1;
        assert_eq!(*english_field, field);
        assert!(!text.as_str().is_empty() && !english_text.is_empty(), "{field}: empty label");
        if identical.contains(field) {
            assert_eq!(english_text.as_str(), text.as_str(), "{field}: declared identical, so it must be");
        } else {
            assert_ne!(english_text.as_str(), text.as_str(), "{field}: the German slot holds the English text");
        }
    });
    assert_eq!(index, FemMeshLabels::FIELD_NAMES.len());
}

/// 🗣️ LAW: the reuse axes repeat the native ones, because the mesh vocabulary has no second spelling.
#[test]
fn the_reuse_labels_repeat_the_native_ones() {
    let mut native = Vec::new();
    FemMeshLabels::NATIVE_EN.for_each_label(|field, text| native.push((field, text.as_str().to_owned())));
    let mut index = 0;
    FemMeshLabels::REUSE_EN.for_each_label(|field, text| {
        assert_eq!(native[index], (field, text.as_str().to_owned()));
        index += 1;
    });
    let mut german = Vec::new();
    FemMeshLabels::NATIVE_DE.for_each_label(|field, text| german.push((field, text.as_str().to_owned())));
    index = 0;
    FemMeshLabels::REUSE_DE.for_each_label(|field, text| {
        assert_eq!(german[index], (field, text.as_str().to_owned()));
        index += 1;
    });
}

/// 📏️ LAW: reports are admitted in order while they and the more-reports notice fit the document node limit; all of them fit when none is cut.
#[test]
fn reports_are_admitted_under_the_document_node_limit() {
    let limit = semio_ui_contract::UI_DOCUMENT_NODES;
    assert_eq!(fit_count(40, &[30, 30, 30]), 2);
    assert_eq!(fit_count(40, &[30, 30]), 2);
    assert_eq!(fit_count(limit, &[2]), 0);
    assert_eq!(fit_count(0, &[]), 0);
    assert_eq!(fit_count(limit - 30, &[30]), 1);
    assert!(40 + 30 + 30 + 2 <= limit);
}
