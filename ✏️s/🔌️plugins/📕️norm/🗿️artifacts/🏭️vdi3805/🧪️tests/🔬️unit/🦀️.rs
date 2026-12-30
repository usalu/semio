use crate::*;
use semio_s_artifact_norm_vdi3805_model::BuildingSystemNumber;
use semio_s_artifact_norm_vdi3805_model::SecurityLimits;
use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;
use semio_s_artifact_norm_vdi3805_model::VdiUnit;
use semio_s_artifact_norm_vdi3805_model::VdiQuantityKind;
use semio_s_artifact_norm_vdi3805_model::BoundingBox;
use semio_s_artifact_norm_vdi3805_model::CharacteristicCurve;
use semio_s_artifact_norm_vdi3805_model::SchemaStatus;
use semio_s_artifact_norm_vdi3805_model::Domain;
use semio_s_artifact_norm_vdi3805_model::RecordFamilyId;

#[test]
fn part32_native_import_preserves_empty_setting_fields_for_assessment() {
    use semio_s_artifact_norm_vdi3805_inferences::evaluate;
    use semio_s_artifact_norm_vdi3805_io::text::snapshot::{parse_native_text, serialize_native_text};
    use semio_s_artifact_norm_vdi3805_model::conforming_blatt_dataset;
    use semio_s_plugin_norm_compliance::CheckStatus;

    let text = concat!(
        "010;3805;DEMO;420.10.1;2019-07-01;UTF-8;3\n",
        "100;DEMO;MANIFOLD;OUTLET-1;32\n",
        "710.31;1;open;;0;1.5;65;;\n",
        "710.32;2;factory;;0;;;0.25;bad\n",
    );
    let mut document = conforming_blatt_dataset(32);
    document.correction_as_of = EditionId::new(2019, 7);
    document.catalog = parse_native_text(text, SecurityLimits::default()).unwrap();
    let round_trip = parse_native_text(&serialize_native_text(&document.catalog), SecurityLimits::default()).unwrap();
    assert_eq!(round_trip.products[0].records, document.catalog.products[0].records);
    let report = evaluate(&document);
    for (family, status) in [("710.31", CheckStatus::Pass), ("710.32", CheckStatus::Fail)] {
        let id = format!("vdi3805.32.record.{family}.OUTLET-1.");
        assert_eq!(report.checks.iter().find(|check| check.id.starts_with(&id)).unwrap().status, status);
    }
}

#[semio_framework_async_macros::async_test]
async fn building_system_number_parse_render() {
    let bsn = BuildingSystemNumber::parse("420.10.1").expect("parse");
    assert_eq!(bsn.render(), "420.10.1");
}

#[semio_framework_async_macros::async_test]
async fn building_system_number_parse_rejects_wrong_part_count() {
    let err = BuildingSystemNumber::parse("420.10").unwrap_err();
    assert!(matches!(err, NormError::InvalidValue { field, .. } if field == "building_system_number"));
}

#[semio_framework_async_macros::async_test]
async fn building_system_number_parse_rejects_non_numeric_sequence() {
    let err = BuildingSystemNumber::parse("420.10.abc").unwrap_err();
    assert!(matches!(err, NormError::InvalidValue { field, .. } if field == "building_system_number.sequence"));
}

#[semio_framework_async_macros::async_test]
async fn security_limits_validate_text_rejects_oversized_input() {
    let limits = SecurityLimits { max_file_bytes: 8, ..SecurityLimits::default() };
    let err = limits.validate_text("this text is way longer than eight bytes").unwrap_err();
    assert!(matches!(err, NormError::InvalidValue { field, .. } if field == "file"));
}

#[semio_framework_async_macros::async_test]
async fn security_limits_validate_text_accepts_within_bound() {
    let limits = SecurityLimits::default();
    assert!(limits.validate_text("short").is_ok());
}

#[semio_framework_async_macros::async_test]
async fn characteristic_curve_interpolates() {
    let doc = Vdi3805Snapshot::default();
    let curve = doc.curves.get("curve-kvs").expect("curve");
    let y = curve.interpolate(50.0);
    assert!((y - 2.25).abs() < 1e-6);
}

#[semio_framework_async_macros::async_test]
async fn characteristic_curve_interpolate_handles_edges() {
    let empty = CharacteristicCurve { id: "empty".into(), x_unit: VdiUnit::delta("%", VdiQuantityKind::Dimensionless, 0.01), y_unit: VdiUnit::absolute("m3/h", VdiQuantityKind::Volume, 1.0), points: Vec::new() };
    assert_eq!(empty.interpolate(10.0), 0.0);

    let doc = Vdi3805Snapshot::default();
    let curve = doc.curves.get("curve-kvs").expect("curve");
    assert_eq!(curve.interpolate(-10.0), curve.points[0].y);
    assert_eq!(curve.interpolate(1000.0), curve.points[curve.points.len() - 1].y);
}

#[semio_framework_async_macros::async_test]
async fn bounding_box_overlaps_detects_intersection_and_gap() {
    let a = BoundingBox::from_size(1.0, 1.0, 1.0);
    let b = BoundingBox { min_x: 0.5, min_y: 0.5, min_z: 0.5, max_x: 1.5, max_y: 1.5, max_z: 1.5 };
    assert!(a.overlaps(b, 0.0));
    let c = BoundingBox { min_x: 5.0, min_y: 5.0, min_z: 5.0, max_x: 6.0, max_y: 6.0, max_z: 6.0 };
    assert!(!a.overlaps(c, 0.0));
}

#[semio_framework_async_macros::async_test]
async fn geometry_bbox_volume() {
    let doc = Vdi3805Snapshot::default();
    let geom = doc.geometry.get("geom-valve-50").expect("geom");
    let bbox = geom.evaluate_bbox();
    assert!((bbox.volume_m3() - 0.003).abs() < 1e-6);
}

#[semio_framework_async_macros::async_test]
async fn catalog_index_filters_by_dn() {
    let doc = Vdi3805Snapshot::default();
    let index = doc.index();
    let matches = index.filter_by_dn(50);
    assert_eq!(matches.len(), 2);
    let ids: Vec<_> = matches.iter().map(|m| m.product_id.as_str()).collect();
    assert!(ids.contains(&"VLV-50-001"));
    assert!(ids.contains(&"ACT-01"));
}

#[semio_framework_async_macros::async_test]
async fn catalog_index_filter_by_sheet_and_tag() {
    let doc = Vdi3805Snapshot::default();
    let index = doc.index();
    let by_sheet = index.filter_by_sheet(SheetId(2));
    assert_eq!(by_sheet.len(), 2);
    let by_tag = index.filter_by_tag("control valve");
    assert_eq!(by_tag.len(), 1);
    assert!(index.filter_by_tag("nonexistent-tag").is_empty());
}

#[semio_framework_async_macros::async_test]
async fn correction_overlay_applicability() {
    let registry = SchemaCatalog::current();
    let corrections = registry.corrections_for_sheet(SheetId(2));
    let corr = corrections.first().expect("part 2 correction");
    assert_eq!(corr.id, "02-0001");
    assert_eq!(corr.base_edition, EditionId::new(2021, 12));
    assert!(!corr.applies_as_of(EditionId::new(2022, 10)));
    assert!(corr.applies_as_of(EditionId::new(2022, 11)));
    assert!(corr.applies_as_of(EditionId::new(2024, 1)));
    assert!(!corr.applies_as_of(EditionId::new(2010, 1)));
}

#[test]
fn air_filter_registry_excludes_unverified_correction() {
    let registry = SchemaCatalog::current();
    assert_eq!(registry.sheet(SheetId(10)).unwrap().current_edition, Some(EditionId::new(2003, 7)));
    assert!(!registry.corrections_for_sheet(SheetId(10)).iter().any(|entry| entry.id == "part-10-corr-2020-04"));
}

#[test]
fn part29_registry_matches_published_correction_identifiers_and_dates() {
    let registry = SchemaCatalog::current();
    let entries = registry.corrections_for_sheet(SheetId(29));
    assert_eq!(entries.len(), 8);
    for line in include_str!("🧫️fixtures/part29-registry.tsv").lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let entry = entries.iter().find(|entry| entry.id == fields[0]);
        assert_eq!(entry.is_some(), fields[1] == "1", "{}", fields[0]);
        if let Some(entry) = entry {
            let date: u32 = fields[4].parse().unwrap();
            assert_eq!(entry.base_edition.key(), fields[2].parse::<u32>().unwrap());
            assert_eq!(entry.effective.key(), fields[3].parse::<u32>().unwrap());
            assert_eq!(entry.applies_as_of(EditionId::new((date / 100) as u16, (date % 100) as u8)), fields[5] == "1");
        }
    }
}

#[test]
fn correction_registry_uses_published_editions_and_dates() {
    let registry = SchemaCatalog::current();
    for (sheet, id) in [(5, "part-05-corr-2021-09"), (17, "part-17-corr-2017-09"), (18, "part-18-corr-2017-08"), (20, "part-20-corr-2016-06"), (21, "part-21-corr-2016-05"), (22, "part-22-corr-2016-04"), (23, "part-23-corr-2015-03"), (24, "part-24-corr-2015-02"), (32, "part-32-corr-2019-07")] {
        assert!(registry.corrections_for_sheet(SheetId(sheet)).iter().all(|entry| entry.id != id));
    }
    let part_32_november = ["32-0007", "32-0009"]
        .map(|id| (32, id, EditionId::new(2013, 11), EditionId::new(2016, 11), EditionId::new(2016, 10)));
    let part_32_april = ["32-0016", "32-0017"]
        .map(|id| (32, id, EditionId::new(2013, 11), EditionId::new(2019, 4), EditionId::new(2019, 3)));
    let part_32_july = ["32-0019", "32-0020", "32-0021", "32-0022"]
        .map(|id| (32, id, EditionId::new(2013, 11), EditionId::new(2019, 7), EditionId::new(2019, 6)));
    let part_23 = (23, "23-0004", EditionId::new(2019, 3), EditionId::new(2026, 6), EditionId::new(2026, 5));
    let part_20 = (20, "20-0005", EditionId::new(2017, 2), EditionId::new(2019, 1), EditionId::new(2018, 12));
    let part_20_variants = ["20-0013", "20-0015", "20-0016"].map(|id| (20, id, EditionId::new(2017, 2), EditionId::new(2019, 1), EditionId::new(2018, 12)));
    let part_18 = ["18-0001", "18-0002", "18-0003", "18-0004"].map(|id| (18, id, EditionId::new(2013, 9), EditionId::new(2013, 9), EditionId::new(2013, 8)));
    let part_18_fitting = (18, "18-0017", EditionId::new(2013, 9), EditionId::new(2019, 4), EditionId::new(2019, 3));
    let part_18_floor = (18, "18-0007", EditionId::new(2013, 9), EditionId::new(2014, 8), EditionId::new(2014, 7));
    let part_18_capabilities = ["18-0006", "18-0008", "18-0009"].map(|id| (18, id, EditionId::new(2013, 9), EditionId::new(2014, 8), EditionId::new(2014, 7)));
    let part_18_refs = [(18, "18-0010", EditionId::new(2013, 9), EditionId::new(2016, 2), EditionId::new(2016, 1)), (18, "18-0011", EditionId::new(2013, 9), EditionId::new(2016, 10), EditionId::new(2016, 9))];
    let part_18_modes = ["18-0014", "18-0015"].map(|id| (18, id, EditionId::new(2013, 9), EditionId::new(2019, 4), EditionId::new(2019, 3)));
    let part_24 = ["24-0001", "24-0002", "24-0003", "24-0004", "24-0005"]
        .map(|id| (24, id, EditionId::new(2019, 4), EditionId::new(2020, 10), EditionId::new(2020, 9)));
    let part_5 = [
        ("05-0003", 2021, 3), ("05-0004", 2021, 3), ("05-0005", 2021, 3), ("05-0006", 2021, 3),
        ("05-0015", 2021, 8), ("05-0016", 2021, 8), ("05-0018", 2022, 9),
    ].map(|(id, year, month)| (5, id, EditionId::new(2020, 3), EditionId::new(year, month), EditionId::new(year, month - 1)));
    for (sheet, id, base, effective, before) in part_5.into_iter().chain(part_18).chain(part_18_refs).chain(part_18_capabilities).chain(part_18_modes).chain(part_20_variants).chain([part_18_floor, part_18_fitting, part_20, part_23]).chain(part_24).chain(part_32_november).chain(part_32_april).chain(part_32_july) {
        let entries = registry.corrections_for_sheet(SheetId(sheet));
        let entry = entries.iter().find(|entry| entry.id == id).unwrap();
        assert_eq!((entry.base_edition, entry.effective), (base, effective));
        assert!(!entry.applies_as_of(before));
        assert!(entry.applies_as_of(effective));
    }
}

#[semio_framework_async_macros::async_test]
async fn schema_registry_with_status_and_sheet_lookup() {
    let registry = SchemaCatalog::with_status(SchemaStatus::Reserved);
    assert!(registry.sheets().iter().all(|s| s.status == SchemaStatus::Reserved));
    let full = SchemaCatalog::current();
    let sheet = full.sheet(SheetId(2)).expect("sheet 2");
    assert_eq!(sheet.title_en, "Heating valve assemblies");
    assert!(full.sheet(SheetId(9999)).is_none());
}

#[semio_framework_async_macros::async_test]
async fn schema_registry_sheets_in_domain_and_reserved_numbers() {
    let registry = SchemaCatalog::current();
    let heating = registry.sheets_in_domain(Domain::Heating);
    assert!(heating.iter().any(|s| s.id == SheetId(2)));
    let reserved = registry.reserved_numbers();
    assert!(reserved.contains(&15));
    assert!(!reserved.contains(&2));
}

#[semio_framework_async_macros::async_test]
async fn sheet_id_part_str_and_edition_id_key() {
    assert_eq!(SheetId(42).part_str(), "42");
    assert!(EditionId::new(2023, 3).key() > EditionId::new(2022, 6).key());
}

#[semio_framework_async_macros::async_test]
async fn schema_status_is_operative() {
    assert!(SchemaStatus::Published.is_operative());
    assert!(SchemaStatus::Checked.is_operative());
    assert!(!SchemaStatus::Draft.is_operative());
    assert!(!SchemaStatus::Reserved.is_operative());
}

#[semio_framework_async_macros::async_test]
async fn record_family_id_all_known_contains_expected() {
    let known = RecordFamilyId::all_known();
    assert!(known.contains(&RecordFamilyId::R010));
    assert!(known.contains(&RecordFamilyId::R970_41));
}

#[semio_framework_async_macros::async_test]
async fn manufacturer_catalog_product_for_sheet() {
    let doc = Vdi3805Snapshot::default();
    assert!(doc.catalog.product_for_sheet(SheetId(2)).is_some());
    assert!(doc.catalog.product_for_sheet(SheetId(3)).is_none());
}
