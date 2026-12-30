use semio_s_artifact_norm_vdi3805_model::{CatalogueProduct, GenericAttributes};
use crate::*;
use protocol::{ColdMutation, Mutation, SemanticMutation};
use semio_framework_value::retained_clone::ordered_map::RetainedOrderedMap;

/// ↩️ Applies `operation` to `base`, then replays its inverse from last to first, as the shared mutation laws do, ON TOP OF the forward document —
/// never against `base` again: an inverse `change-<field>` recomputed against `base` sees the
/// value it is trying to restore already in place, trips the leaf's own `mutation.no-op` guard
/// and yields an EMPTY diff, so the replay silently restored nothing.
fn round_trip(base: &Vdi3805Snapshot, operation: &Vdi3805Mutation) -> Vdi3805Snapshot {
    let (forward, _messages) = protocol::apply_mutation(base, operation).expect("valid mutation");
    let mut restored = forward.clone();
    let back = operation.inverse(base).expect("valid retained mutation inverse fixture");
    assert!(back.len() <= protocol::Mutation::inverse_rows(operation), "the leaf schema declares {} inverse row(s) and the inverse yields {}: a publication would be refused", protocol::Mutation::inverse_rows(operation), back.len());
    for back in back.into_iter().rev() {
        let (next, _messages) = protocol::apply_mutation(&restored, &back).expect("valid inverse mutation");
        restored = next;
    }
    assert_eq!(&restored, base, "inverse(base) must restore the pre-mutation document");
    forward
    }

#[semio_framework_async_macros::async_test]
async fn change_manufacturer_file_round_trips() {
    let base = Vdi3805Snapshot::default();
    let mut new_file = base.catalog.file.clone();
    new_file.manufacturer = "ACME".into();
    let mutation = Vdi3805Mutation::ChangeManufacturerFile(change_manufacturer_file::ChangeManufacturerFile { new_manufacturer_file: new_file.clone() });
    let after = round_trip(&base, &mutation);
    assert_eq!(after.catalog.file.manufacturer, "ACME");
}

#[semio_framework_async_macros::async_test]
async fn change_correction_as_of_and_strict_mode_round_trip() {
    let base = Vdi3805Snapshot::default();
    let correction = Vdi3805Mutation::ChangeCorrectionAsOf(change_correction_as_of::ChangeCorrectionAsOf { new_correction_as_of: semio_s_artifact_norm_vdi3805_model::EditionId::new(2025, 3) });
    let after = round_trip(&base, &correction);
    assert_eq!(after.correction_as_of, semio_s_artifact_norm_vdi3805_model::EditionId::new(2025, 3));

    let strict = Vdi3805Mutation::ChangeStrictMode(change_strict_mode::ChangeStrictMode { new_strict_mode: true });
    let after = round_trip(&base, &strict);
    assert!(after.strict_mode);
}

#[semio_framework_async_macros::async_test]
async fn change_and_remove_edition_profile_round_trip() {
    let base = Vdi3805Snapshot::default();
    let change = Vdi3805Mutation::ChangeEditionProfile(change_edition_profile::ChangeEditionProfile { sheet: "8".into(), new_choice: semio_s_artifact_norm_vdi3805_model::EditionProfileChoice::Legacy });
    let after_change = round_trip(&base, &change);
    assert_eq!(after_change.edition_profile.get("8"), Some(&semio_s_artifact_norm_vdi3805_model::EditionProfileChoice::Legacy));

    let remove = Vdi3805Mutation::RemoveEditionProfile(remove_edition_profile::RemoveEditionProfile { sheet: "8".into() });
    let after_remove = round_trip(&after_change, &remove);
    assert!(!after_remove.edition_profile.contains_key("8"));
}

#[semio_framework_async_macros::async_test]
async fn change_edition_profile_undo_of_a_fresh_sheet_is_remove() {
    let base = Vdi3805Snapshot::default();
    let change = Vdi3805Mutation::ChangeEditionProfile(change_edition_profile::ChangeEditionProfile { sheet: "fresh".into(), new_choice: semio_s_artifact_norm_vdi3805_model::EditionProfileChoice::Current });
    let undo = change.inverse(&base).expect("valid retained mutation inverse fixture");
    assert_eq!(undo, vec![Vdi3805Mutation::RemoveEditionProfile(remove_edition_profile::RemoveEditionProfile { sheet: "fresh".into() })]);
}

#[semio_framework_async_macros::async_test]
async fn create_rename_replace_configuration_remove_product_round_trip() {
    let base = Vdi3805Snapshot::default();
    let product = CatalogueProduct {
        id: "VLV-NEW".into(),
        identity: semio_s_artifact_norm_vdi3805_model::ProductIdentity { manufacturer_code: "DEMO".into(), product_group: "HV".into(), article_number: "VLV-NEW".into() },
        title: semio_s_artifact_norm_vdi3805_model::bilingual("Neu", "New"),
        sheet: semio_s_artifact_norm_vdi3805_model::SheetId(3),
        records: Vec::new(),
        configuration: semio_s_artifact_norm_vdi3805_model::Configuration { id: "cfg.new".into(), attributes: semio_s_artifact_norm_vdi3805_model::SheetAttributes::Generic(GenericAttributes::default()), geometry_ref: None, function_refs: Vec::new() },
        accessories: Vec::new(),
        components: Vec::new(),
        extensions: semio_s_artifact_norm_vdi3805_model::ExtensionBag::default(),
    };
    let create = Vdi3805Mutation::AddProduct(add_product::AddProduct { product: product.clone(), index: None });
    let after_create = round_trip(&base, &create);
    assert!(after_create.catalog.products.iter().any(|p| p.identity.article_number == "VLV-NEW"));
    assert!(after_create.index().entries.iter().any(|e| e.product_id == "VLV-NEW"));

    let undo = create.inverse(&base).expect("valid retained mutation inverse fixture");
    assert_eq!(undo, vec![Vdi3805Mutation::RemoveProduct(remove_product::RemoveProduct { id: "VLV-NEW".into() })]);

    let rename = Vdi3805Mutation::RenameProduct(rename_product::RenameProduct { id: "VLV-NEW".into(), new_title: semio_s_artifact_norm_vdi3805_model::bilingual("Umbenannt", "Renamed") });
    let after_rename = round_trip(&after_create, &rename);
    assert_eq!(semio_s_artifact_norm_vdi3805_model::text_in(&after_rename.catalog.products.iter().find(|p| p.identity.article_number == "VLV-NEW").unwrap().title, "en"), "Renamed");
    assert_eq!(after_rename.index().entries.iter().find(|e| e.product_id == "VLV-NEW").unwrap().tags, vec!["Umbenannt".to_string(), "Renamed".to_string()]);

    let replace = Vdi3805Mutation::ChangeProductConfiguration(change_product_configuration::ChangeProductConfiguration {
        id: "VLV-NEW".into(),
        new_configuration: semio_s_artifact_norm_vdi3805_model::Configuration {
            id: "cfg.new".into(),
            attributes: semio_s_artifact_norm_vdi3805_model::SheetAttributes::ValveHeating(semio_s_artifact_norm_vdi3805_model::ValveHeatingAttributes::from_kvs_m3_h(80, 8.0, "PN16", "flange", 0.3, 0.7)),
            geometry_ref: None,
            function_refs: Vec::new(),
        },
    });
    let after_replace = round_trip(&after_create, &replace);
    assert_eq!(after_replace.index().entries.iter().find(|e| e.product_id == "VLV-NEW").unwrap().dn, Some(80));

    let delete = Vdi3805Mutation::RemoveProduct(remove_product::RemoveProduct { id: "VLV-50-001".into() });
    let after_delete = round_trip(&base, &delete);
    assert!(!after_delete.catalog.products.iter().any(|p| p.identity.article_number == "VLV-50-001"));
    assert!(!after_delete.index().entries.iter().any(|e| e.product_id == "VLV-50-001"));
}

#[semio_framework_async_macros::async_test]
async fn remove_product_of_a_missing_id_has_an_empty_inverse() {
    let base = Vdi3805Snapshot::default();
    let delete = Vdi3805Mutation::RemoveProduct(remove_product::RemoveProduct { id: "nope".into() });
    assert!(delete.inverse(&base).expect("valid retained mutation inverse fixture").is_empty(), "deleting an absent id has nothing to undo");
}

#[semio_framework_async_macros::async_test]
async fn geometry_lifecycle_round_trips() {
    let base = Vdi3805Snapshot::default();
    let geometry = semio_s_artifact_norm_vdi3805_model::ParametricGeometry { id: "geom-new".into(), bbox: semio_s_artifact_norm_vdi3805_model::BoundingBox::from_size(1.0, 1.0, 1.0), connections: Vec::new(), parameters: RetainedOrderedMap::new() };
    let create = Vdi3805Mutation::AddGeometry(add_geometry::AddGeometry { geometry: geometry.clone() });
    let after_create = round_trip(&base, &create);
    assert!(after_create.geometry.contains_key("geom-new"));

    let resize = Vdi3805Mutation::ResizeGeometry(resize_geometry::ResizeGeometry { id: "geom-new".into(), new_bbox: semio_s_artifact_norm_vdi3805_model::BoundingBox::from_size(2.0, 2.0, 2.0) });
    let after_resize = round_trip(&after_create, &resize);
    assert_eq!(after_resize.geometry.get("geom-new").unwrap().bbox.max_x, 2.0);

    let connection = semio_s_artifact_norm_vdi3805_model::ConnectionPoint { id: "c1".into(), medium: "water".into(), position: [0.0, 0.0, 0.0], direction: [1.0, 0.0, 0.0], diameter_mm: None };
    let add_conn = Vdi3805Mutation::AddGeometryConnection(add_geometry_connection::AddGeometryConnection { id: "geom-new".into(), connection: connection.clone(), index: None });
    let after_add = round_trip(&after_create, &add_conn);
    assert_eq!(after_add.geometry.get("geom-new").unwrap().connections.len(), 1);

    let remove_conn = Vdi3805Mutation::RemoveGeometryConnection(remove_geometry_connection::RemoveGeometryConnection { id: "geom-new".into(), connection_id: "c1".into() });
    let after_remove = round_trip(&after_add, &remove_conn);
    assert!(after_remove.geometry.get("geom-new").unwrap().connections.is_empty());

    let mut params = RetainedOrderedMap::new();
    params.cold_insert("scale".into(), 2.0);
    let replace_params = Vdi3805Mutation::ChangeGeometryParameters(change_geometry_parameters::ChangeGeometryParameters { id: "geom-new".into(), new_parameters: params.clone() });
    let after_params = round_trip(&after_create, &replace_params);
    assert_eq!(after_params.geometry.get("geom-new").unwrap().parameters, params);

    let delete = Vdi3805Mutation::RemoveGeometry(remove_geometry::RemoveGeometry { id: "geom-valve-50".into() });
    let after_delete = round_trip(&base, &delete);
    assert!(!after_delete.geometry.contains_key("geom-valve-50"));
    let undo = delete.inverse(&base).expect("valid retained mutation inverse fixture");
    assert_eq!(undo.len(), 1);
}

#[semio_framework_async_macros::async_test]
async fn curve_lifecycle_round_trips() {
    let base = Vdi3805Snapshot::default();
    let curve = semio_s_artifact_norm_vdi3805_model::CharacteristicCurve {
        id: "curve-new".into(),
        x_unit: semio_s_artifact_norm_vdi3805_model::VdiUnit::delta("%", semio_s_artifact_norm_vdi3805_model::VdiQuantityKind::Dimensionless, 0.01),
        y_unit: semio_s_artifact_norm_vdi3805_model::VdiUnit::absolute("m3/h", semio_s_artifact_norm_vdi3805_model::VdiQuantityKind::Volume, 1.0),
        points: vec![semio_s_artifact_norm_vdi3805_model::CurvePoint { x: 0.0, y: 0.0 }],
    };
    let create = Vdi3805Mutation::AddCurve(add_curve::AddCurve { curve: curve.clone() });
    let after_create = round_trip(&base, &create);
    assert!(after_create.curves.contains_key("curve-new"));

    let new_points = vec![semio_s_artifact_norm_vdi3805_model::CurvePoint { x: 0.0, y: 0.0 }, semio_s_artifact_norm_vdi3805_model::CurvePoint { x: 100.0, y: 9.0 }];
    let replace = Vdi3805Mutation::ChangeCurvePoints(change_curve_points::ChangeCurvePoints { id: "curve-new".into(), new_points: new_points.clone() });
    let after_replace = round_trip(&after_create, &replace);
    assert_eq!(after_replace.curves.get("curve-new").unwrap().points, new_points);

    let delete = Vdi3805Mutation::RemoveCurve(remove_curve::RemoveCurve { id: "curve-kvs".into() });
    let after_delete = round_trip(&base, &delete);
    assert!(!after_delete.curves.contains_key("curve-kvs"));
}

#[semio_framework_async_macros::async_test]
async fn semantic_kinds_cover_every_variant() {
    assert_eq!(Vdi3805Mutation::kinds().len(), 24);
    let mutation = Vdi3805Mutation::ChangeStrictMode(change_strict_mode::ChangeStrictMode { new_strict_mode: true });
    assert_eq!(mutation.semantics().kind, "change-strict-mode");
    assert_eq!(mutation.semantics().record, "ChangedStrictMode");
}

// 🧪️ NOTE: `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧪️test/🦀️kit.rs`'s shared
// `assert_mutation_inverse_law`/`assert_mutation_diff_absorb_law` law helpers were deliberately
// NOT wired into this facet's tests — `semio-s-plugin-norm`'s `Cargo.toml` has no existing
// dependency on that test context crate (grepped: no `test context` import anywhere in this crate, and
// sibling facet `iso16757`'s migration made the same call), and step (e) of the fan-out recipe
// says to skip rather than add a new Cargo dependency. The `round_trip` helper above and its
// per-variant assertions already exercise the same diff/inverse laws directly.

#[test]
fn a_radiator_attribute_edit_is_one_mutation_that_rewrites_the_native_record() {
    use semio_s_artifact_norm_vdi3805_model::{attributes_from_records, conforming_radiator_dataset, SheetAttributes};
    let base = conforming_radiator_dataset();
    let edit = semio_s_plugin_norm_app_surface::NormEdit::SetField { path: "catalog.products[id=RAD-600].configuration.attributes.lengthM".into(), value: semio_framework_value::DslValue::float(0.8) };
    let steps = resolve_edit(&base, &edit).expect("resolves");
    let [step] = steps.as_slice() else { panic!("one mutation") };
    assert!(matches!(step, Vdi3805Mutation::ChangeProductConfiguration(_)));
    let (next, _) = apply_vdi3805_mutation(&base, step).expect("applies");
    let product = &next.catalog.products[0];
    let SheetAttributes::Radiator(typed) = &product.configuration.attributes else { panic!("radiator") };
    let SheetAttributes::Radiator(native) = attributes_from_records(product.sheet, &product.records) else { panic!("radiator records") };
    assert_eq!((typed.length_m, native.length_m), (0.8, 0.8), "the typed attribute and the native 210 record agree");
    let undo = inverse_vdi3805_mutation(step, &base).expect("inverse");
    let restored = undo.iter().rev().fold(next, |document, step| apply_vdi3805_mutation(&document, step).expect("undoes").0);
    assert_eq!(restored, base, "the inverse restores the attribute and its record");
}

#[test]
fn a_configuration_edit_leaves_a_diverged_record_alone() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_radiator_dataset, SheetAttributes};
    let mut base = conforming_radiator_dataset();
    base.catalog.products[0].records.iter_mut().filter(|r| r.family.0 == "210").for_each(|r| r.fields[2] = "123456".into());
    let SheetAttributes::Radiator(mut attributes) = base.catalog.products[0].configuration.attributes.clone() else { panic!("radiator") };
    attributes.length_m = 0.8;
    let mut configuration = base.catalog.products[0].configuration.clone();
    configuration.attributes = SheetAttributes::Radiator(attributes);
    let step = Vdi3805Mutation::ChangeProductConfiguration(change_product_configuration::ChangeProductConfiguration { id: "RAD-600".into(), new_configuration: configuration });
    let (next, _) = apply_vdi3805_mutation(&base, &step).expect("applies");
    assert_eq!(next.catalog.products[0].records, base.catalog.products[0].records, "a record that never mirrored the attributes is not rewritten");
}

#[test]
fn undoing_a_configuration_edit_brings_a_differing_record_and_a_stated_zero_back() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_valve_dataset, SheetAttributes, StatedZero, ValveHeatingAttributes};
    type Set = fn(&mut ValveHeatingAttributes);
    let cases: [(&str, &str, &str, bool, Set, &[&str]); 4] = [
        ("the attribute is set to the value of its record", "VLV-50-001", "dn=80", false, |a| a.dn = 80, &["change-product-records", "change-product-configuration"]),
        ("the record spells the same value differently", "VLV-50-001", "authority_max=0.70", false, |a| a.dn = 80, &["change-product-records", "change-product-configuration"]),
        ("the stated zero is set to the value of its record", "VLV-50-001", "authority_min=0.3", true, |a| a.authority_min = 0.3, &["change-stated-zero", "change-product-records", "change-product-configuration"]),
        ("the product id is not the article number", "VALVE", "dn=80", false, |a| a.dn = 80, &["add-product", "remove-product"]),
    ];
    for (what, id, record, stated, set, kinds) in cases {
        let mut base = conforming_valve_dataset();
        let product = &mut base.catalog.products[0];
        product.id = id.into();
        let (name, value) = record.split_once('=').unwrap();
        let fields = &mut product.records.iter_mut().find(|r| r.family.0 == "210").expect("210 record").fields;
        let at = fields.iter().position(|field| field == name).expect("record field") + 1;
        fields[at] = value.into();
        if stated {
            let SheetAttributes::ValveHeating(attributes) = &mut product.configuration.attributes else { panic!("valve") };
            attributes.authority_min = 0.0;
            base.stated_zeros = Some(vec![StatedZero { path: format!("catalog.products[id={id}].configuration.attributes.authorityMin"), reason: "Data sheet".into() }]);
        }
        let mut configuration = base.catalog.products[0].configuration.clone();
        let SheetAttributes::ValveHeating(attributes) = &mut configuration.attributes else { panic!("valve") };
        set(attributes);
        let step = Vdi3805Mutation::ChangeProductConfiguration(change_product_configuration::ChangeProductConfiguration { id: "VLV-50-001".into(), new_configuration: configuration });
        let after = round_trip(&base, &step);
        assert!(after.stated().is_empty(), "{what}");
        assert_eq!(step.inverse(&base).expect("inverse").iter().map(|back| back.semantics().kind).collect::<Vec<_>>(), kinds, "{what}");
    }
}

#[test]
fn a_curve_point_edit_replaces_the_typed_points_and_undoes() {
    #[derive(semio_framework_value_derive::FromValue)]
    #[value(rename_all = "camelCase")]
    struct CurveEdit {
        path: String,
        unsupported_path: String,
        index: usize,
        value: f64,
        before: Vec<semio_s_artifact_norm_vdi3805_model::CurvePoint>,
        mutation: Vdi3805Mutation,
    }
    let fixture: CurveEdit = semio_framework_pack_json::from_json_str(
        include_str!("../../../../🧪️tests/🧫️fixtures/📈️indexed-curve-edit/🔣️.json"),
        semio_framework_pack_json::JsonMemberPolicy::Reject,
    ).expect("indexed curve edit fixture");
    let base = semio_s_artifact_norm_vdi3805_model::conforming_valve_dataset();
    let Vdi3805Mutation::ChangeCurvePoints(expected) = &fixture.mutation else { panic!("expected a typed curve mutation") };
    assert_eq!(base.curves.get(&expected.id).expect("curve").points, fixture.before);
    assert!(can_set_field(&fixture.path));
    assert!(!can_set_field(&fixture.unsupported_path));
    let edit = semio_s_plugin_norm_app_surface::NormEdit::SetField { path: fixture.path, value: semio_framework_value::DslValue::float(fixture.value) };
    let steps = resolve_edit(&base, &edit).expect("point edit resolves");
    assert_eq!(steps, [fixture.mutation.clone()]);
    let next = round_trip(&base, &fixture.mutation);
    let points = &next.curves.get(&expected.id).expect("curve").points;
    assert_eq!(points, &expected.new_points);
    assert_eq!(points[fixture.index].y, fixture.value);
}

#[test]
fn product_record_event_round_trips_and_appends_fields() {
    use semio_framework_value::DslValue;
    use semio_s_plugin_norm_app_surface::NormEdit;
    let base = Vdi3805Snapshot::default();
    let product = &base.catalog.products[0];
    let record = &product.records[0];
    let path = format!("catalog.products[id={}].records[0].fields[{}]", product.id, record.fields.len());
    let steps = resolve_edit(&base, &NormEdit::SetField { path, value: DslValue::String("extra".into()) }).expect("append record field");
    let [Vdi3805Mutation::ChangeProductRecords(payload)] = steps.as_slice() else { panic!("record mutation") };
    assert_eq!(payload.record_index, 0);
    assert_eq!(payload.new_fields.last().map(String::as_str), Some("extra"));
    let changed = round_trip(&base, &steps[0]);
    assert_eq!(changed.catalog.products[0].records[0].fields.last().map(String::as_str), Some("extra"));
}

#[test]
fn edits_to_different_source_records_preserve_each_other() {
    let mut base = Vdi3805Snapshot::default();
    let product = &mut base.catalog.products[0];
    let record = product.records[0].clone();
    product.records.push(record.clone());
    let id = product.id.clone();
    let mut first = record.fields.clone();
    let mut second = record.fields.clone();
    first.push("first".into());
    second.push("second".into());
    let left = Vdi3805Mutation::ChangeProductRecords(change_product_records::ChangeProductRecords { id: id.clone(), record_index: 0, new_fields: first.clone() });
    let right = Vdi3805Mutation::ChangeProductRecords(change_product_records::ChangeProductRecords { id, record_index: product.records.len() - 1, new_fields: second.clone() });
    let (after_left, _) = protocol::apply_mutation(&base, &left).expect("first record edit");
    let (after_both, _) = protocol::apply_mutation(&after_left, &right).expect("second record edit");
    assert_eq!(after_both.catalog.products[0].records[0].fields, first);
    assert_eq!(after_both.catalog.products[0].records.last().unwrap().fields, second);
}

#[test]
fn a_missing_native_record_can_be_created_and_undone() {
    use semio_framework_value::DslValue;
    use semio_s_plugin_norm_app_surface::NormEdit;
    let base = Vdi3805Snapshot::default();
    let product = &base.catalog.products[0];
    let path = format!("catalog.products[id={}].records[{}].fields[0]", product.id, product.records.len());
    let steps = resolve_edit(&base, &NormEdit::SetField { path, value: DslValue::String("710.52".into()) }).expect("create source record");
    let [Vdi3805Mutation::ChangeProductRecords(payload)] = steps.as_slice() else { panic!("record mutation") };
    assert_eq!(payload.record_index, product.records.len());
    let changed = round_trip(&base, &steps[0]);
    let record = changed.catalog.products[0].records.last().unwrap();
    assert_eq!(record.family.0, "710.52");
    assert_eq!(record.fields, ["710.52"]);
    assert_eq!(changed.catalog.file.record_count, base.catalog.file.record_count + 1);
    let path = format!("catalog.products[id={}].records[{}].fields[1]", product.id, product.records.len());
    let steps = resolve_edit(&changed, &NormEdit::SetField { path, value: DslValue::String("123".into()) }).expect("populate new source record");
    let populated = round_trip(&changed, &steps[0]);
    assert_eq!(populated.catalog.products[0].records.last().unwrap().fields, ["710.52", "123"]);
}

#[test]
fn author_part18_pipe_fitting_record_sequentially() {
    use semio_framework_value::DslValue;
    use semio_s_plugin_norm_app_surface::NormEdit;
    let mut document = semio_s_artifact_norm_vdi3805_model::conforming_blatt_dataset(18);
    let id = document.catalog.products[0].id.clone();
    let index = document.catalog.products[0].records.len();
    for (field, value) in ["710.12", "1", "42", "NIPP", "2999", "DN", "25"].into_iter().enumerate() {
        let path = format!("catalog.products[id={id}].records[{index}].fields[{field}]");
        let steps = resolve_edit(&document, &NormEdit::SetField { path, value: DslValue::String(value.into()) }).expect("author pipe fitting field");
        document = round_trip(&document, &steps[0]);
    }
    assert_eq!(document.catalog.products[0].records[index].fields, ["710.12", "1", "42", "NIPP", "2999", "DN", "25"]);
}

#[test]
fn author_part18_insulation_record_in_published_order() {
    use semio_framework_value::DslValue;
    use semio_s_plugin_norm_app_surface::NormEdit;
    let mut document = semio_s_artifact_norm_vdi3805_model::conforming_blatt_dataset(18);
    let id = document.catalog.products[0].id.clone();
    let index = document.catalog.products[0].records.len();
    let values = ["710.51", "1", "10", "20", "0.25", "42", "30", "0.1", "1", "1"];
    for (field, value) in values.iter().enumerate() {
        let path = format!("catalog.products[id={id}].records[{index}].fields[{field}]");
        let steps = resolve_edit(&document, &NormEdit::SetField { path, value: DslValue::String((*value).into()) }).expect("author insulation field");
        document = round_trip(&document, &steps[0]);
    }
    assert_eq!(document.catalog.products[0].records[index].fields, values);
}

#[test]
fn author_sparse_part18_floor_covering_record() {
    use semio_framework_value::DslValue;
    use semio_s_plugin_norm_app_surface::NormEdit;
    let mut document = semio_s_artifact_norm_vdi3805_model::conforming_blatt_dataset(18);
    let id = document.catalog.products[0].id.clone();
    let index = document.catalog.products[0].records.len();
    let values = ["710.82", "1", "", "999", "0.12", "10", "Cork"];
    for (field, value) in values.iter().enumerate() {
        let path = format!("catalog.products[id={id}].records[{index}].fields[{field}]");
        let steps = resolve_edit(&document, &NormEdit::SetField { path, value: DslValue::String((*value).into()) }).expect("author floor-covering field");
        document = round_trip(&document, &steps[0]);
    }
    assert_eq!(document.catalog.products[0].records[index].fields, values);
}

#[test]
fn author_sparse_part18_performance_references() {
    use semio_framework_value::DslValue;
    use semio_s_plugin_norm_app_surface::NormEdit;
    let mut document = semio_s_artifact_norm_vdi3805_model::conforming_blatt_dataset(18);
    let id = document.catalog.products[0].id.clone();
    let index = document.catalog.products[0].records.len();
    let mut values = vec![""; 23];
    values[0] = "710.21"; values[1] = "1"; values[21] = "42"; values[22] = "43";
    for (field, value) in values.iter().enumerate() {
        let path = format!("catalog.products[id={id}].records[{index}].fields[{field}]");
        let steps = resolve_edit(&document, &NormEdit::SetField { path, value: DslValue::String((*value).into()) }).expect("author performance field");
        document = round_trip(&document, &steps[0]);
    }
    assert_eq!(document.catalog.products[0].records[index].fields, values);
}

#[test]
fn author_sparse_part18_panel_capabilities() {
    use semio_framework_value::DslValue;
    use semio_s_plugin_norm_app_surface::NormEdit;
    let mut document = semio_s_artifact_norm_vdi3805_model::conforming_blatt_dataset(18);
    let id = document.catalog.products[0].id.clone();
    let index = document.catalog.products[0].records.iter().position(|record| record.family.0 == "700").unwrap();
    let initial = document.catalog.products[0].records[index].fields.len();
    for field in initial..19 {
        let value = match field { 15 => "2", 16 => "1", 17 => "0", 18 => "1", _ => "" };
        let path = format!("catalog.products[id={id}].records[{index}].fields[{field}]");
        let steps = resolve_edit(&document, &NormEdit::SetField { path, value: DslValue::String(value.into()) }).expect("author panel capability field");
        document = round_trip(&document, &steps[0]);
    }
    assert_eq!(&document.catalog.products[0].records[index].fields[15..19], ["2", "1", "0", "1"]);
}

#[test]
fn author_part18_operating_mode_and_sparse_register() {
    use semio_framework_value::DslValue;
    use semio_s_plugin_norm_app_surface::NormEdit;
    let mut document = semio_s_artifact_norm_vdi3805_model::conforming_blatt_dataset(18);
    let id = document.catalog.products[0].id.clone();
    let mut register = vec![""; 18];
    register[0] = "710.07"; register[1] = "1"; register[13] = "0.85"; register[16] = "0"; register[17] = "42";
    for values in [vec!["400", "2"], register, vec!["800", "example"]] {
        let index = document.catalog.products[0].records.len();
        for (field, value) in values.iter().enumerate() {
            let path = format!("catalog.products[id={id}].records[{index}].fields[{field}]");
            let steps = resolve_edit(&document, &NormEdit::SetField { path, value: DslValue::String((*value).into()) }).expect("author operating record field");
            document = round_trip(&document, &steps[0]);
        }
        assert_eq!(document.catalog.products[0].records[index].fields, values);
    }
}

#[test]
fn author_part20_installation_and_construction() {
    use semio_framework_value::DslValue;
    use semio_s_plugin_norm_app_surface::NormEdit;
    let mut document = semio_s_artifact_norm_vdi3805_model::conforming_blatt_dataset(20);
    let id = document.catalog.products[0].id.clone();
    for values in [vec!["300", "4"], vec!["400", "3"], vec!["970.01", "opaque"]] {
        let index = document.catalog.products[0].records.len();
        for (field, value) in values.iter().enumerate() {
            let path = format!("catalog.products[id={id}].records[{index}].fields[{field}]");
            let steps = resolve_edit(&document, &NormEdit::SetField { path, value: DslValue::String((*value).into()) }).expect("author storage variant field");
            document = round_trip(&document, &steps[0]);
        }
        assert_eq!(document.catalog.products[0].records[index].fields, values);
    }
}

#[test]
fn source_record_edits_reject_colliding_product_identities() {
    use semio_framework_value::DslValue;
    use semio_s_plugin_norm_app_surface::NormEdit;
    let mut base = Vdi3805Snapshot::default();
    let id = base.catalog.products[0].id.clone();
    base.catalog.products[0].identity.article_number = "different".into();
    base.catalog.products[1].identity.article_number = id.clone();
    let before = serde_json::to_value(&base).unwrap();
    for (record, field) in [(0, 1), (base.catalog.products[0].records.len(), 0)] {
        let path = format!("catalog.products[id={id}].records[{record}].fields[{field}]");
        assert!(resolve_edit(&base, &NormEdit::SetField { path, value: DslValue::String("710.15".into()) }).is_err());
    }
    let mutation = Vdi3805Mutation::ChangeProductRecords(change_product_records::ChangeProductRecords { id, record_index: 0, new_fields: vec!["100".into(), "wrong".into()] });
    if let Ok((after, _)) = protocol::apply_mutation(&base, &mutation) {
        assert_eq!(serde_json::to_value(after).unwrap(), before);
    }
}

#[test]
fn source_record_identity_fixture_matches_editor_resolution() {
    use semio_framework_value::DslValue;
    use semio_s_plugin_norm_app_surface::NormEdit;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🪪️identity-collision/🔣️.json")).unwrap();
    let mut base = Vdi3805Snapshot::default();
    let template = base.catalog.products[0].clone();
    base.catalog.products = fixture["products"].as_array().unwrap().iter().map(|row| {
        let mut product = template.clone();
        product.id = row["id"].as_str().unwrap().into();
        product.identity.article_number = row["articleNumber"].as_str().unwrap().into();
        product
    }).collect();
    for case in fixture["cases"].as_array().unwrap() {
        let path = format!("catalog.products[id={}].records[0].fields[1]", case["id"].as_str().unwrap());
        let edit = NormEdit::SetField { path, value: DslValue::String("changed".into()) };
        assert_eq!(resolve_edit(&base, &edit).is_ok(), case["allowed"].as_bool().unwrap());
    }
}

/// 🎬️ Resolves `edit`, folds its kinds in order and proves that the inverses, replayed backwards, restore `base`.
fn edited(base: &Vdi3805Snapshot, edit: semio_s_plugin_norm_app_surface::NormEdit) -> Vdi3805Snapshot {
    let steps = resolve_edit(base, &edit).unwrap_or_else(|error| panic!("{edit:?}: {error}"));
    let mut documents = vec![base.clone()];
    for step in &steps {
        documents.push(apply_vdi3805_mutation(documents.last().unwrap(), step).expect("applies").0);
    }
    let after = documents.last().unwrap().clone();
    let restored = steps.iter().zip(&documents).rev().fold(after.clone(), |document, (step, before)| inverse_vdi3805_mutation(step, before).expect("inverse").iter().rev().fold(document, |document, back| apply_vdi3805_mutation(&document, back).expect("undoes").0));
    assert_eq!(&restored, base, "{edit:?} undoes");
    after
}

fn set(base: &Vdi3805Snapshot, path: &str, value: semio_framework_value::DslValue) -> Vdi3805Snapshot {
    assert!(can_set_field(path), "{path}");
    edited(base, semio_s_plugin_norm_app_surface::NormEdit::SetField { path: path.into(), value })
}

fn text(value: &str) -> semio_framework_value::DslValue {
    semio_framework_value::DslValue::String(value.into())
}

#[test]
fn map_rows_are_written_by_selector_and_by_key() {
    use semio_framework_value::DslValue;
    let base = Vdi3805Snapshot::default();
    for path in ["curves[id=curve-kvs].points[0].y", "curves.curve-kvs.points[0].y"] {
        assert_eq!(set(&base, path, DslValue::float(1.25)).curves.get(&"curve-kvs".to_string()).unwrap().points[0].y, 1.25);
    }
    assert_eq!(set(&base, "curves.curve-kvs.xUnit.symbol", text("l/s")).curves.get(&"curve-kvs".to_string()).unwrap().x_unit.symbol, "l/s");
    let geometry = "geom-valve-50".to_string();
    assert_eq!(set(&base, "geometry.geom-valve-50.bbox.maxX", DslValue::float(0.5)).geometry.get(&geometry).unwrap().bbox.max_x, 0.5);
    let connection = base.geometry.get(&geometry).unwrap().connections[0].id.clone();
    let row = format!("geometry[id={geometry}].connections[id={connection}]");
    assert_eq!(set(&base, &format!("{row}.position[1]"), DslValue::float(0.02)).geometry.get(&geometry).unwrap().connections[0].position[1], 0.02);
    assert_eq!(set(&base, &format!("{row}.medium"), text("glycol")).geometry.get(&geometry).unwrap().connections[0].medium, "glycol");
    let renamed = set(&base, &format!("{row}.id"), text("supply"));
    let points = &renamed.geometry.get(&geometry).unwrap().connections;
    assert_eq!((points[0].id.as_str(), points.len()), ("supply", base.geometry.get(&geometry).unwrap().connections.len()));
}

#[test]
fn a_repeated_connection_id_is_repaired_by_replacing_the_geometry() {
    let mut base = Vdi3805Snapshot::default();
    let geometry = "geom-valve-50".to_string();
    let row = base.geometry.get_mut("geom-valve-50").unwrap();
    let copy = row.connections[0].clone();
    row.connections.push(copy);
    let last = row.connections.len() - 1;
    let after = set(&base, &format!("geometry[id={geometry}].connections[{last}].id"), text("spare"));
    assert_eq!(after.geometry.get(&geometry).unwrap().connections[last].id, "spare");
}

#[test]
fn an_edition_profile_is_selected_replaced_and_removed() {
    use semio_framework_value::DslValue;
    use semio_s_artifact_norm_vdi3805_model::EditionProfileChoice;
    let base = Vdi3805Snapshot::default();
    let key = "5".to_string();
    let current = set(&base, "editionProfile.5", text("current"));
    assert_eq!(current.edition_profile.get(&key), Some(&EditionProfileChoice::Current));
    assert_eq!(set(&current, "editionProfile[id=5]", text("legacy")).edition_profile.get(&key), Some(&EditionProfileChoice::Legacy));
    assert_eq!(set(&current, "editionProfile.5", DslValue::Null), base);
    let refused = semio_s_plugin_norm_app_surface::NormEdit::SetField { path: "editionProfile.999".into(), value: text("current") };
    assert!(resolve_edit(&base, &refused).is_err());
}

#[test]
fn product_parts_keep_the_product_in_place() {
    use semio_framework_value::DslValue;
    use semio_s_plugin_norm_app_surface::NormEdit;
    let base = Vdi3805Snapshot::default();
    let row = format!("catalog.products[id={}]", base.catalog.products[0].id);
    let other = base.catalog.products[1].id.clone();
    let grouped = set(&base, &format!("{row}.identity.productGroup"), text("XX"));
    assert_eq!(grouped.catalog.products[0].identity.product_group, "XX");
    assert_eq!(grouped.catalog.products[1], base.catalog.products[1]);
    for (list, field) in [("accessories", "accessoryId"), ("components", "componentId")] {
        let path = format!("{row}.{list}");
        assert!(can_insert_item(&path) && can_remove_item(&path));
        let mut bare = base.clone();
        bare.catalog.products[0].accessories.clear();
        bare.catalog.products[0].components.clear();
        let linked = edited(&bare, NormEdit::InsertItem { path: path.clone(), index: 0, value: None });
        let product = &linked.catalog.products[0];
        let id = if list == "accessories" { &product.accessories[0].accessory_id } else { &product.components[0].component_id };
        assert_eq!(id, &other);
        assert_ne!(set(&linked, &format!("{path}[0].{field}"), text("missing")), linked);
        assert_ne!(set(&linked, &format!("{path}[0].quantity"), DslValue::uint(3)), linked);
        assert_eq!(edited(&linked, NormEdit::RemoveItem { path, index: 0 }), bare);
    }
}

#[test]
fn nested_lists_gain_and_lose_rows() {
    use semio_s_plugin_norm_app_surface::NormEdit;
    let base = Vdi3805Snapshot::default();
    let count = |document: &Vdi3805Snapshot| (document.curves.get(&"curve-kvs".to_string()).unwrap().points.len(), document.geometry.get(&"geom-valve-50".to_string()).unwrap().connections.len());
    let (points, connections) = count(&base);
    let longer = edited(&base, NormEdit::InsertItem { path: "curves.curve-kvs.points".into(), index: points, value: None });
    assert_eq!(count(&longer), (points + 1, connections));
    assert_eq!(edited(&longer, NormEdit::RemoveItem { path: format!("curves[id=curve-kvs].points[{points}]"), index: 0 }), base);
    let connected = edited(&base, NormEdit::InsertItem { path: "geometry.geom-valve-50.connections".into(), index: connections, value: None });
    assert_eq!(count(&connected), (points, connections + 1));
    assert_eq!(edited(&connected, NormEdit::RemoveItem { path: "geometry.geom-valve-50.connections".into(), index: connections }), base);
}

#[test]
fn products_that_share_an_article_number_are_refused_and_a_repeated_id_is_repaired() {
    use semio_s_plugin_norm_app_surface::NormEdit;
    let mut base = Vdi3805Snapshot::default();
    let copy = base.catalog.products[0].clone();
    base.catalog.products.push(copy);
    let last = base.catalog.products.len() - 1;
    for index in [0, last] {
        let removal = NormEdit::RemoveItem { path: format!("catalog.products[{index}]"), index };
        assert!(resolve_edit(&base, &removal).unwrap_err().contains("several products"));
    }
    base.catalog.products[last].identity.article_number = "VLV-OTHER".into();
    let repaired = set(&base, &format!("catalog.products[{last}].id"), text("VLV-OTHER"));
    assert_eq!(repaired.catalog.products[last].id, "VLV-OTHER");
    let taken = base.catalog.products[0].identity.article_number.clone();
    let collision = NormEdit::SetField { path: format!("catalog.products[{last}].identity.articleNumber"), value: text(&taken) };
    assert!(resolve_edit(&base, &collision).unwrap_err().contains("another product"));
}

/// ➕️ A product added to a sheet belongs to it and carries the attributes the sheet lists; a sheet the registry does not know is refused.
#[test]
fn a_product_is_added_to_every_sheet_of_the_registry() {
    use semio_framework_value::DslValue;
    use semio_s_artifact_norm_vdi3805_model::{attributes_from_records, SHEET_ENTRIES};
    use semio_s_plugin_norm_app_surface::NormEdit;
    let base = Vdi3805Snapshot::default();
    let insertion = |sheet: f64| NormEdit::InsertItem { path: "catalog.products".into(), index: base.catalog.products.len(), value: Some(DslValue::Object(vec![("sheet".into(), DslValue::float(sheet))])) };
    for entry in SHEET_ENTRIES {
        let after = edited(&base, insertion(f64::from(entry.id.0)));
        let added = after.catalog.products.last().expect("added");
        assert_eq!((added.sheet, added.configuration.attributes.kind()), (entry.id, attributes_from_records(entry.id, &[]).kind()));
        assert!(!added.id.is_empty() && added.id == added.identity.article_number);
    }
    for sheet in [0.0, 4.5, 150.0] {
        assert!(resolve_edit(&base, &insertion(sheet)).is_err(), "{sheet}");
    }
}

#[test]
fn native_records_are_added_and_removed_at_every_place() {
    use semio_framework_value::ToValue;
    use semio_s_artifact_norm_vdi3805_model::{NativeRecord, RecordFamilyId};
    use semio_s_plugin_norm_app_surface::NormEdit;
    let base = Vdi3805Snapshot::default();
    let path = format!("catalog.products[id={}].records", base.catalog.products[0].id);
    assert!(can_remove_item(&path) && !can_insert_item(&path));
    assert!(resolve_edit(&base, &NormEdit::InsertItem { path: path.clone(), index: 0, value: None }).is_err());
    let held = base.catalog.products[0].records.len();
    let bare = edited(&base, NormEdit::RemoveItem { path: format!("{path}[0]"), index: 0 });
    assert_eq!((bare.catalog.products[0].records.len(), bare.catalog.file.record_count), (held - 1, base.catalog.file.record_count - 1));
    let identity = base.catalog.products[0].records[0].to_value();
    assert_eq!(edited(&bare, NormEdit::InsertItem { path: path.clone(), index: held - 1, value: Some(identity) }), base, "record 100 opens the product");
    for index in [0, held] {
        let record = NativeRecord { family: RecordFamilyId("800".into()), fields: vec!["800".into(), "text".into()], extensions: Default::default() };
        let longer = edited(&base, NormEdit::InsertItem { path: path.clone(), index, value: Some(record.to_value()) });
        assert_eq!(longer.catalog.products[0].records[index], record);
        assert_eq!(edited(&longer, NormEdit::RemoveItem { path: path.clone(), index }), base);
    }
}

#[test]
fn a_record_takes_its_family_code_back() {
    let mut base = Vdi3805Snapshot::default();
    base.catalog.products[0].records[0].fields[0] = "999".into();
    let path = format!("catalog.products[id={}].records[0].fields[0]", base.catalog.products[0].id);
    assert_eq!(set(&base, &path, text("100")), Vdi3805Snapshot::default());
}

#[test]
fn a_missing_geometry_scale_is_added() {
    use semio_framework_value::DslValue;
    let mut base = Vdi3805Snapshot::default();
    base.geometry.get_mut("geom-valve-50").unwrap().parameters.cold_remove("scale");
    let after = set(&base, "geometry[id=geom-valve-50].parameters.scale", DslValue::float(1.0));
    assert_eq!(after.geometry.get("geom-valve-50").unwrap().parameters.get("scale"), Some(&1.0));
}

#[test]
fn choosing_the_kind_of_the_sheet_reads_the_attributes_from_the_records() {
    use semio_s_artifact_norm_vdi3805_model::{GenericAttributes, SheetAttributes};
    let mut base = Vdi3805Snapshot::default();
    base.catalog.products[0].configuration.attributes = SheetAttributes::Generic(GenericAttributes::default());
    let path = format!("catalog.products[id={}].configuration.attributes.kind", base.catalog.products[0].id);
    assert_eq!(set(&base, &path, text("valveHeating")), Vdi3805Snapshot::default());
    let refused = crate::resolve_edit(&base, &semio_s_plugin_norm_app_surface::NormEdit::SetField { path, value: text("radiator") });
    assert!(refused.is_err_and(|error| error.contains("sheet 2")));
}

fn row_ids() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧭️row-ids/🔣️.json")).expect("row id fixture")
}

/// 🧭️ The first products of the reference document under the ids of a fixture row, each with its own article number.
fn renamed_products(ids: &serde_json::Value) -> Vdi3805Snapshot {
    let mut document = Vdi3805Snapshot::default();
    for (index, id) in ids.as_array().unwrap().iter().enumerate() {
        document.catalog.products[index].id = id.as_str().unwrap().into();
    }
    document
}

#[test]
fn every_product_has_a_path_that_edits_it() {
    use semio_s_plugin_norm_app_surface::NormEdit;
    for case in row_ids()["products"].as_array().unwrap() {
        let base = renamed_products(&case["ids"]);
        let paths: Vec<String> = case["paths"].as_array().unwrap().iter().map(|path| path.as_str().unwrap().into()).collect();
        assert_eq!(base.catalog.product_paths()[..paths.len()], paths);
        for (index, path) in paths.iter().enumerate() {
            assert_eq!(base.catalog.product_path(&base.catalog.products[index]), *path);
            assert_eq!(set(&base, &format!("{path}.identity.productGroup"), text("XX")).catalog.products[index].identity.product_group, "XX");
            assert_eq!(set(&base, &format!("{path}.extensions.fields.note"), text("v")).catalog.products[index].extensions.fields.get("note").map(String::as_str), Some("v"));
            assert_eq!(set(&base, &format!("{path}.records[0].extensions.fields.note"), text("v")).catalog.products[index].records[0].extensions.fields.get("note").map(String::as_str), Some("v"));
            assert_eq!(edited(&base, NormEdit::RemoveItem { path: path.clone(), index }).catalog.products.len(), base.catalog.products.len() - 1);
        }
    }
}

#[test]
fn a_geometry_or_curve_id_without_a_path_is_refused_in_both_languages() {
    use semio_s_plugin_norm_app_surface::NormEdit;
    let base = Vdi3805Snapshot::default();
    for case in row_ids()["mapIds"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let accepted = case["accepted"].as_bool().unwrap();
        let geometry = semio_s_artifact_norm_vdi3805_model::ParametricGeometry { id: id.into(), ..base.geometry.get("geom-valve-50").unwrap().clone() };
        let curve = semio_s_artifact_norm_vdi3805_model::CharacteristicCurve { id: id.into(), ..base.curves.get("curve-kvs").unwrap().clone() };
        for mutation in [Vdi3805Mutation::AddGeometry(add_geometry::AddGeometry { geometry }), Vdi3805Mutation::AddCurve(add_curve::AddCurve { curve })] {
            let raised = <Vdi3805Mutation as ColdMutation<Vdi3805Snapshot>>::diff(&mutation, &base);
            let refusal = raised.messages().iter().find(|message| message.code.0 == "mutation.invariant").map(|message| message.message.to_string());
            assert_eq!(refusal.is_none(), accepted, "{id}: {refusal:?}");
            assert!(refusal.is_none_or(|text| text.contains("must not") && text.contains("darf nicht")));
        }
        for path in ["geometry[id=geom-valve-50].id", "curves[id=curve-kvs].id"] {
            let renamed = resolve_edit(&base, &NormEdit::SetField { path: path.into(), value: text(id) });
            assert_eq!(renamed.is_ok(), accepted, "{path} = {id}: {renamed:?}");
        }
    }
}

#[test]
fn extension_fields_are_added_changed_and_removed_at_every_owner() {
    use semio_framework_value::DslValue;
    use semio_s_artifact_norm_vdi3805_model::ExtensionBag;
    use semio_s_plugin_norm_app_surface::NormEdit;
    let base = Vdi3805Snapshot::default();
    let row = base.catalog.product_paths()[0].clone();
    let owners: [(String, &str, fn(&Vdi3805Snapshot) -> &ExtensionBag); 4] = [
        ("catalog".into(), "change-catalog-extensions", |document| &document.catalog.extensions),
        ("catalog.file".into(), "change-manufacturer-file", |document| &document.catalog.file.extensions),
        (row.clone(), "remove-product", |document| &document.catalog.products[0].extensions),
        (format!("{row}.records[0]"), "change-record-extensions", |document| &document.catalog.products[0].records[0].extensions),
    ];
    for (owner, kind, bag) in owners {
        let map = format!("{owner}.extensions.fields");
        for name in row_ids()["extensionNames"].as_array().unwrap() {
            let name = name.as_str().unwrap();
            let refused = |path: &str, value: DslValue, held: &Vdi3805Snapshot| resolve_edit(held, &NormEdit::SetField { path: path.into(), value }).unwrap_err();
            let steps = resolve_edit(&base, &NormEdit::SetField { path: map.clone(), value: text(name) }).expect("adds");
            assert_eq!(steps[0].semantics().kind, kind);
            let added = set(&base, &map, text(name));
            assert_eq!(bag(&added).fields.get(name).map(String::as_str), Some(""));
            assert!(refused(&map, text(name), &added).contains("gibt es bereits"));
            let written = set(&added, &format!("{map}.{name}"), text("4 Wochen"));
            assert_eq!(bag(&written).fields.get(name).map(String::as_str), Some("4 Wochen"));
            assert_eq!(set(&added, &format!("{map}[id={name}]"), text("4 Wochen")), written);
            assert_eq!(set(&written, &format!("{map}.{name}"), DslValue::Null), base);
            assert!(refused(&format!("{map}.{name}"), DslValue::Null, &base).contains("does not exist"));
            assert!(refused(&format!("{map}.{name}"), DslValue::Bool(true), &written).contains("enthält Text"));
        }
        assert!(resolve_edit(&base, &NormEdit::SetField { path: map, value: text(" ") }).unwrap_err().contains("braucht einen Namen"));
    }
}

#[test]
fn doubling_the_kvs_of_the_demo_reaches_the_committed_vector() {
    let committed = |text: &str| serde_json::from_str::<Vdi3805Snapshot>(text).expect("committed document");
    let before = committed(include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎛️change-product-configuration/✅apply/🔣️.before.json"));
    let after = committed(include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎛️change-product-configuration/✅apply/🔣️.after.json"));
    assert_eq!(before, semio_s_artifact_norm_vdi3805_model::conforming_valve_dataset());
    assert_eq!(set(&before, "catalog.products[id=VLV-50-001].configuration.attributes.kvsM3S", semio_framework_value::DslValue::float(0.0025)), after);
}
