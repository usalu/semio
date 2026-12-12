use semio_s_artifact_norm_vdi3805_model::{CatalogueProduct, GenericAttributes};
use crate::*;
use protocol::{ColdMutation, Mutation, SemanticMutation};
use semio_framework_value::retained_clone::ordered_map::RetainedOrderedMap;

/// ↩️ Applies `operation` to `base`, then replays its inverse ON TOP OF the forward document —
/// never against `base` again: an inverse `change-<field>` recomputed against `base` sees the
/// value it is trying to restore already in place, trips the leaf's own `mutation.no-op` guard
/// and yields an EMPTY diff, so the replay silently restored nothing.
fn round_trip(base: &Vdi3805Snapshot, operation: &Vdi3805Mutation) -> Vdi3805Snapshot {
    let (forward, _messages) = protocol::apply_mutation(base, operation).expect("valid mutation");
    let mut restored = forward.clone();
    for back in operation.inverse(base).expect("valid retained mutation inverse fixture") {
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
    let geometry = semio_s_artifact_norm_vdi3805_model::ParametricGeometry { id: "geom.new".into(), bbox: semio_s_artifact_norm_vdi3805_model::BoundingBox::from_size(1.0, 1.0, 1.0), connections: Vec::new(), parameters: RetainedOrderedMap::new() };
    let create = Vdi3805Mutation::AddGeometry(add_geometry::AddGeometry { geometry: geometry.clone() });
    let after_create = round_trip(&base, &create);
    assert!(after_create.geometry.contains_key("geom.new"));

    let resize = Vdi3805Mutation::ResizeGeometry(resize_geometry::ResizeGeometry { id: "geom.new".into(), new_bbox: semio_s_artifact_norm_vdi3805_model::BoundingBox::from_size(2.0, 2.0, 2.0) });
    let after_resize = round_trip(&after_create, &resize);
    assert_eq!(after_resize.geometry.get("geom.new").unwrap().bbox.max_x, 2.0);

    let connection = semio_s_artifact_norm_vdi3805_model::ConnectionPoint { id: "c1".into(), medium: "water".into(), position: [0.0, 0.0, 0.0], direction: [1.0, 0.0, 0.0], diameter_mm: None };
    let add_conn = Vdi3805Mutation::AddGeometryConnection(add_geometry_connection::AddGeometryConnection { id: "geom.new".into(), connection: connection.clone(), index: None });
    let after_add = round_trip(&after_create, &add_conn);
    assert_eq!(after_add.geometry.get("geom.new").unwrap().connections.len(), 1);

    let remove_conn = Vdi3805Mutation::RemoveGeometryConnection(remove_geometry_connection::RemoveGeometryConnection { id: "geom.new".into(), connection_id: "c1".into() });
    let after_remove = round_trip(&after_add, &remove_conn);
    assert!(after_remove.geometry.get("geom.new").unwrap().connections.is_empty());

    let mut params = RetainedOrderedMap::new();
    params.cold_insert("scale".into(), 2.0);
    let replace_params = Vdi3805Mutation::ChangeGeometryParameters(change_geometry_parameters::ChangeGeometryParameters { id: "geom.new".into(), new_parameters: params.clone() });
    let after_params = round_trip(&after_create, &replace_params);
    assert_eq!(after_params.geometry.get("geom.new").unwrap().parameters, params);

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
        id: "curve.new".into(),
        x_unit: semio_s_artifact_norm_vdi3805_model::VdiUnit::delta("%", semio_s_artifact_norm_vdi3805_model::VdiQuantityKind::Dimensionless, 0.01),
        y_unit: semio_s_artifact_norm_vdi3805_model::VdiUnit::absolute("m3/h", semio_s_artifact_norm_vdi3805_model::VdiQuantityKind::Volume, 1.0),
        points: vec![semio_s_artifact_norm_vdi3805_model::CurvePoint { x: 0.0, y: 0.0 }],
    };
    let create = Vdi3805Mutation::AddCurve(add_curve::AddCurve { curve: curve.clone() });
    let after_create = round_trip(&base, &create);
    assert!(after_create.curves.contains_key("curve.new"));

    let new_points = vec![semio_s_artifact_norm_vdi3805_model::CurvePoint { x: 0.0, y: 0.0 }, semio_s_artifact_norm_vdi3805_model::CurvePoint { x: 100.0, y: 9.0 }];
    let replace = Vdi3805Mutation::ChangeCurvePoints(change_curve_points::ChangeCurvePoints { id: "curve.new".into(), new_points: new_points.clone() });
    let after_replace = round_trip(&after_create, &replace);
    assert_eq!(after_replace.curves.get("curve.new").unwrap().points, new_points);

    let delete = Vdi3805Mutation::RemoveCurve(remove_curve::RemoveCurve { id: "curve-kvs".into() });
    let after_delete = round_trip(&base, &delete);
    assert!(!after_delete.curves.contains_key("curve-kvs"));
}

#[semio_framework_async_macros::async_test]
async fn semantic_kinds_cover_every_variant() {
    assert_eq!(Vdi3805Mutation::kinds().len(), 19);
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
    let restored = undo.iter().fold(next, |document, step| apply_vdi3805_mutation(&document, step).expect("undoes").0);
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
