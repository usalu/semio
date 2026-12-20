use crate::*;
use crate::mutation_bridge::apply_iso16757_mutation;
use semio_s_artifact_norm_iso16757_model::{part_1, part_4, part_5, Cardinality, Names};
use semio_s_plugin_norm_compliance::LocalizedText;
use protocol::{ColdMutation, Mutation, SemanticMutation};

/// ↩️ Applies `operation` to `base`, then replays its inverse ON TOP OF the forward document —
/// never against `base` again: an inverse `change-<field>` recomputed against `base` sees the
/// value it is trying to restore already in place, trips the leaf's own `mutation.no-op` guard
/// and yields an EMPTY diff, so the replay silently restored nothing.
fn round_trip(base: &Iso16757Snapshot, operation: &Iso16757Mutation) -> Iso16757Snapshot {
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
async fn change_exchange_process_round_trips() {
    let base = Iso16757Snapshot::reference_fixture();
    let mutation = Iso16757Mutation::ChangeExchangeProcess(change_exchange_process::mutation::ChangeExchangeProcess { new_exchange_process: part_5::ExchangeProcess::ProvideCatalogue });
    let after = round_trip(&base, &mutation);
    assert_eq!(after.exchange_process, part_5::ExchangeProcess::ProvideCatalogue);
}

#[semio_framework_async_macros::async_test]
async fn change_script_limits_round_trips() {
    let base = Iso16757Snapshot::reference_fixture();
    let mutation = Iso16757Mutation::ChangeScriptLimits(change_script_limits::mutation::ChangeScriptLimits { new_max_steps: 1, new_max_recursion: 2, new_timeout_ms: 3 });
    let after = round_trip(&base, &mutation);
    assert_eq!(after.script_limits, part_5::ScriptLimits { max_steps: 1, max_recursion: 2, timeout_ms: 3 });
}

#[semio_framework_async_macros::async_test]
async fn change_and_remove_part_number_input_round_trip() {
    let base = Iso16757Snapshot::reference_fixture();
    let change = Iso16757Mutation::ChangePartNumberInput(change_part_number_input::mutation::ChangePartNumberInput { key: "new-key".into(), new_value: semio_s_artifact_norm_iso16757_model::CatalogueValue::Decimal { value: 7.0 } });
    let after_change = round_trip(&base, &change);
    assert_eq!(after_change.part_number_inputs.get("new-key"), Some(&semio_s_artifact_norm_iso16757_model::CatalogueValue::Decimal { value: 7.0 }));

    let remove = Iso16757Mutation::RemovePartNumberInput(remove_part_number_input::mutation::RemovePartNumberInput { key: "dn".into() });
    let after_remove = round_trip(&base, &remove);
    assert!(!after_remove.part_number_inputs.contains_key("dn"));
}

#[semio_framework_async_macros::async_test]
async fn change_part_number_input_undo_of_a_fresh_key_is_remove() {
    let base = Iso16757Snapshot::reference_fixture();
    let change = Iso16757Mutation::ChangePartNumberInput(change_part_number_input::mutation::ChangePartNumberInput { key: "fresh".into(), new_value: semio_s_artifact_norm_iso16757_model::CatalogueValue::Boolean { value: true } });
    let undo = change.inverse(&base).expect("valid retained mutation inverse fixture");
    assert_eq!(undo, vec![Iso16757Mutation::RemovePartNumberInput(remove_part_number_input::mutation::RemovePartNumberInput { key: "fresh".into() })]);
}

#[semio_framework_async_macros::async_test]
async fn selection_class_and_constraints_round_trip() {
    let base = Iso16757Snapshot::reference_fixture();
    let change_class = Iso16757Mutation::ChangeSelectionClass(change_selection_class::mutation::ChangeSelectionClass { new_class_id: "class-other".into() });
    let after = round_trip(&base, &change_class);
    assert_eq!(after.selection.class_id, "class-other");

    let constraint = part_1::SelectionConstraint { id: "constraint-default".into(), property_id: "prop-other".into(), operator: part_1::ConstraintOperator::NotEqual, value: semio_s_artifact_norm_iso16757_model::CatalogueValue::Text { value: "x".into() } };
    let add = Iso16757Mutation::AddSelectionConstraint(add_selection_constraint::mutation::AddSelectionConstraint { constraint, index: None });
    let after_add = round_trip(&base, &add);
    assert_eq!(after_add.selection.constraints.len(), base.selection.constraints.len() + 1);

    let remove = Iso16757Mutation::RemoveSelectionConstraint(remove_selection_constraint::mutation::RemoveSelectionConstraint { index: 0, expected_id: base.selection.constraints[0].id.clone() });
    let after_remove = round_trip(&base, &remove);
    assert_eq!(after_remove.selection.constraints.len(), base.selection.constraints.len() - 1);
}

#[semio_framework_async_macros::async_test]
async fn rename_catalogue_and_manufacturer_round_trip() {
    let base = Iso16757Snapshot::reference_fixture();
    let rename_catalogue = Iso16757Mutation::RenameCatalogue(rename_catalogue::mutation::RenameCatalogue { new_name: "Renamed Catalogue".into() });
    let after = round_trip(&base, &rename_catalogue);
    assert_eq!(after.catalogue.metadata.names.preferred.text, "Renamed Catalogue");

    let rename_manufacturer = Iso16757Mutation::RenameManufacturer(rename_manufacturer::mutation::RenameManufacturer { new_name: "Renamed Mfg".into() });
    let after = round_trip(&base, &rename_manufacturer);
    assert_eq!(after.catalogue.manufacturer.names.preferred.text, "Renamed Mfg");
}

#[semio_framework_async_macros::async_test]
async fn create_then_retire_product_group_round_trips() {
    let base = Iso16757Snapshot::reference_fixture();
    let product_group = part_1::ProductGroup { id: "group-new".into(), names: Names { preferred: LocalizedText { locale: "en".into(), text: "New Group".into() }, short_name: None, alternatives: Vec::new() }, dictionary_subject_id: None };
    let create = Iso16757Mutation::IntroduceProductGroup(introduce_product_group::mutation::IntroduceProductGroup { product_group: product_group.clone(), index: None });
    let after_create = round_trip(&base, &create);
    assert!(after_create.catalogue.product_groups.iter().any(|group| group.id == "group-new"));

    let undo = create.inverse(&base).expect("valid retained mutation inverse fixture");
    assert_eq!(undo, vec![Iso16757Mutation::RetireProductGroup(retire_product_group::mutation::RetireProductGroup { id: "group-new".into() })]);

    let rename = Iso16757Mutation::RenameProductGroup(rename_product_group::mutation::RenameProductGroup { id: "group-new".into(), new_name: "Renamed".into() });
    let after_rename = round_trip(&after_create, &rename);
    assert_eq!(after_rename.catalogue.product_groups.iter().find(|group| group.id == "group-new").unwrap().names.preferred.text, "Renamed");

    let delete = Iso16757Mutation::RetireProductGroup(retire_product_group::mutation::RetireProductGroup { id: "group-valves".into() });
    let after_delete = round_trip(&base, &delete);
    assert!(!after_delete.catalogue.product_groups.iter().any(|group| group.id == "group-valves"));
}

#[semio_framework_async_macros::async_test]
async fn retire_product_group_of_a_missing_id_has_an_empty_inverse() {
    let base = Iso16757Snapshot::reference_fixture();
    let delete = Iso16757Mutation::RetireProductGroup(retire_product_group::mutation::RetireProductGroup { id: "nope".into() });
    assert!(delete.inverse(&base).expect("valid retained mutation inverse fixture").is_empty(), "deleting an absent id has nothing to undo");
}

#[semio_framework_async_macros::async_test]
async fn create_rename_retire_product_round_trips() {
    let base = Iso16757Snapshot::reference_fixture();
    let product = part_1::Product {
        id: "product-new".into(),
        series_id: "series-cv".into(),
        names: Names { preferred: LocalizedText { locale: "en".into(), text: "New Product".into() }, short_name: None, alternatives: Vec::new() },
        parameter_domains: Vec::new(),
        variants: Vec::new(),
        static_properties: Vec::new(),
        type5: None,
    };
    let create = Iso16757Mutation::IntroduceProduct(introduce_product::mutation::IntroduceProduct { product: product.clone(), index: None });
    let after_create = round_trip(&base, &create);
    assert!(after_create.catalogue.products.iter().any(|p| p.id == "product-new"));

    let rename = Iso16757Mutation::RenameProduct(rename_product::mutation::RenameProduct { id: "product-new".into(), new_name: "Renamed Product".into() });
    let after_rename = round_trip(&after_create, &rename);
    assert_eq!(after_rename.catalogue.products.iter().find(|p| p.id == "product-new").unwrap().names.preferred.text, "Renamed Product");

    let delete = Iso16757Mutation::RetireProduct(retire_product::mutation::RetireProduct { id: "product-cv".into() });
    let after_delete = round_trip(&base, &delete);
    assert!(!after_delete.catalogue.products.iter().any(|p| p.id == "product-cv"));
    let undo = delete.inverse(&base).expect("valid retained mutation inverse fixture");
    assert_eq!(undo.len(), 1);
}

#[semio_framework_async_macros::async_test]
async fn create_then_retire_property_definition_round_trips() {
    let base = Iso16757Snapshot::reference_fixture();
    let definition = part_1::PropertyDefinition {
        id: "prop-new".into(),
        names: Names { preferred: LocalizedText { locale: "en".into(), text: "New Prop".into() }, short_name: None, alternatives: Vec::new() },
        data_type: "text".into(),
        unit: None,
        cardinality: Cardinality::optional(),
        kind: part_1::PropertyKind::Static,
        dictionary_property_id: None,
    };
    let create = Iso16757Mutation::IntroducePropertyDefinition(introduce_property_definition::mutation::IntroducePropertyDefinition { property_definition: definition, index: None });
    let after_create = round_trip(&base, &create);
    assert!(after_create.catalogue.property_definitions.iter().any(|d| d.id == "prop-new"));

    let delete = Iso16757Mutation::RetirePropertyDefinition(retire_property_definition::mutation::RetirePropertyDefinition { id: "prop-new".into() });
    let after_delete = round_trip(&after_create, &delete);
    assert!(!after_delete.catalogue.property_definitions.iter().any(|d| d.id == "prop-new"));
}

#[semio_framework_async_macros::async_test]
async fn create_then_retire_subject_round_trips() {
    let base = Iso16757Snapshot::reference_fixture();
    let subject = part_4::Subject {
        id: "subject-new".into(),
        kind: part_4::SubjectKind::ProductClass,
        names: Names { preferred: LocalizedText { locale: "en".into(), text: "New Subject".into() }, short_name: None, alternatives: Vec::new() },
        definition: LocalizedText { locale: "en".into(), text: "A new subject".into() },
        parent_id: None,
    };
    let create = Iso16757Mutation::IntroduceSubject(introduce_subject::mutation::IntroduceSubject { subject: subject.clone(), index: None });
    let after_create = round_trip(&base, &create);
    assert!(after_create.dictionary.subjects.iter().any(|s| s.id == "subject-new"));

    let delete = Iso16757Mutation::RetireSubject(retire_subject::mutation::RetireSubject { id: "subject-new".into() });
    let after_delete = round_trip(&after_create, &delete);
    assert!(!after_delete.dictionary.subjects.iter().any(|s| s.id == "subject-new"));

    let delete_missing = Iso16757Mutation::RetireSubject(retire_subject::mutation::RetireSubject { id: "nope".into() });
    assert!(delete_missing.inverse(&base).expect("valid retained mutation inverse fixture").is_empty());
}

#[semio_framework_async_macros::async_test]
async fn semantic_kinds_cover_every_variant() {
    assert_eq!(Iso16757Mutation::kinds().len(), 31);
    let mutation = Iso16757Mutation::RenameCatalogue(rename_catalogue::mutation::RenameCatalogue { new_name: "x".into() });
    assert_eq!(mutation.semantics().kind, "rename-catalogue");
    assert_eq!(mutation.semantics().record, "RenamedCatalogue");
}

#[test]
fn create_and_retire_product_class_roundtrip() {
    let base = semio_s_artifact_norm_iso16757_model::Iso16757Snapshot::default();
    let class = semio_s_artifact_norm_iso16757_model::part_1::ProductClass {
        id: "class-test".into(),
        group_id: base.catalogue.product_groups[0].id.clone(),
        parent_id: None,
        names: semio_s_artifact_norm_iso16757_model::Names {
            preferred: semio_s_plugin_norm_compliance::LocalizedText { locale: "en".into(), text: "Test".into() },
            short_name: None,
            alternatives: vec![semio_s_plugin_norm_compliance::LocalizedText { locale: "de".into(), text: "Test".into() }],
        },
        required_property_ids: Vec::new(),
        optional_property_ids: Vec::new(),
    };
    let create = crate::Iso16757Mutation::IntroduceProductClass(semio_s_artifact_norm_iso16757_mut_products::introduce_product_class::mutation::IntroduceProductClass {
        product_class: class.clone(),
        index: None,
    });
    let (after, _) = crate::mutation_bridge::apply_iso16757_mutation(&base, &create).expect("create class");
    assert!(after.catalogue.product_classes.iter().any(|c| c.id == "class-test"));
    let delete = crate::Iso16757Mutation::RetireProductClass(semio_s_artifact_norm_iso16757_mut_products::retire_product_class::mutation::RetireProductClass { id: "class-test".into() });
    let (restored, _) = crate::mutation_bridge::apply_iso16757_mutation(&after, &delete).expect("delete class");
    assert!(restored.catalogue.product_classes.iter().all(|c| c.id != "class-test"));
}

#[test]
fn create_and_retire_geometry_object_roundtrip() {
    use semio_s_artifact_norm_iso16757_model::part_2::{GeometryNode, GeometryObject};
    use semio_s_artifact_norm_iso16757_model::IdMap;
    let base = semio_s_artifact_norm_iso16757_model::Iso16757Snapshot::default();
    let obj = GeometryObject {
        id: "geom-test".into(),
        shape: Some(GeometryNode::Primitive { kind: "box".into(), parameters: IdMap::from([("width".into(), 0.1), ("height".into(), 0.1), ("depth".into(), 0.1)]) }),
        symbolic: None,
        spaces: Vec::new(),
        surfaces: Vec::new(),
        ports: Vec::new(),
        parameter_bindings: IdMap::new(),
    };
    let create = crate::Iso16757Mutation::IntroduceGeometryObject(semio_s_artifact_norm_iso16757_mut_definitions::introduce_geometry_object::mutation::IntroduceGeometryObject { geometry_object: obj });
    let (after, _) = crate::mutation_bridge::apply_iso16757_mutation(&base, &create).expect("create geom");
    assert!(after.geometry.objects.contains_key("geom-test"));
    let delete = crate::Iso16757Mutation::RetireGeometryObject(semio_s_artifact_norm_iso16757_mut_definitions::retire_geometry_object::mutation::RetireGeometryObject { id: "geom-test".into() });
    let (restored, _) = crate::mutation_bridge::apply_iso16757_mutation(&after, &delete).expect("delete geom");
    assert!(!restored.geometry.objects.contains_key("geom-test"));
}

fn applied(base: &Iso16757Snapshot, edit: &semio_s_plugin_norm_app_surface::NormEdit) -> Iso16757Snapshot {
    resolve_edit(base, edit).expect("resolves").iter().fold(base.clone(), |document, mutation| protocol::apply_mutation(&document, mutation).expect("applies").0)
}

#[semio_framework_async_macros::async_test]
async fn a_space_bound_leaf_edit_is_one_atomic_pair_that_changes_exactly_that_leaf() {
    let base = Iso16757Snapshot::reference_fixture();
    let edit = semio_s_plugin_norm_app_surface::NormEdit::SetField { path: "geometry.objects.geom-valve-50.spaces[id=installation].bounds.max[0]".into(), value: semio_framework_value::DslValue::float(0.5) };
    let after = applied(&base, &edit);
    assert_eq!(after.geometry.objects.get("geom-valve-50").expect("object").spaces[0].bounds.max[0], 0.5);
    let mut expected = base.clone();
    expected.geometry.objects.get_mut("geom-valve-50").expect("object").spaces[0].bounds.max[0] = 0.5;
    assert_eq!(after, expected);
    assert!(resolve_edit(&base, &semio_s_plugin_norm_app_surface::NormEdit::SetField { path: "geometry.objects.geom-valve-50.spaces[id=installation].bounds.max[0]".into(), value: semio_framework_value::DslValue::float(base.geometry.objects.get("geom-valve-50").expect("object").spaces[0].bounds.max[0]) }).is_err(), "an unchanged value commits nothing");
}

#[semio_framework_async_macros::async_test]
async fn script_limit_leaves_keep_their_siblings() {
    let base = Iso16757Snapshot::reference_fixture();
    let after = applied(&base, &semio_s_plugin_norm_app_surface::NormEdit::SetField { path: "scriptLimits.maxSteps".into(), value: semio_framework_value::DslValue::uint(77) });
    assert_eq!(after.script_limits, part_5::ScriptLimits { max_steps: 77, ..base.script_limits });
}

#[semio_framework_async_macros::async_test]
async fn geometry_objects_insert_and_remove_by_collection_path() {
    let base = Iso16757Snapshot::reference_fixture();
    let inserted = applied(&base, &semio_s_plugin_norm_app_surface::NormEdit::InsertItem { path: "geometry.objects".into(), index: 1, value: None });
    assert_eq!(inserted.geometry.objects.len(), base.geometry.objects.len() + 1);
    let id = inserted.geometry.objects.keys().find(|id| !base.geometry.objects.contains_key(*id)).expect("new object").clone();
    let removed = applied(&inserted, &semio_s_plugin_norm_app_surface::NormEdit::RemoveItem { path: format!("geometry.objects.{id}"), index: 0 });
    assert_eq!(removed, base);
}


#[semio_framework_async_macros::async_test]
async fn primitive_dimension_and_placement_leaves_are_editable_atomic_pairs() {
    let base = Iso16757Snapshot::reference_fixture();
    for path in ["geometry.objects.geom-valve-50.shape.parameters.width", "geometry.objects.geom-valve-50.spaces[id=installation].bounds.min[2]", "geometry.objects.geom-valve-50.ports[id=port-in].position[1]"] {
        assert!(crate::can_set_field(path), "{path}");
    }
    for path in ["geometry.objects.geom-valve-50.shape", "geometry.objects.geom-valve-50.id", "geometry.objects.geom-valve-50.shape.kind"] {
        assert!(!crate::can_set_field(path), "{path}");
    }
    let after = applied(&base, &semio_s_plugin_norm_app_surface::NormEdit::SetField { path: "geometry.objects.geom-valve-50.shape.parameters.width".into(), value: semio_framework_value::DslValue::float(0.3) });
    let mut expected = base.clone();
    if let Some(semio_s_artifact_norm_iso16757_model::part_2::GeometryNode::Primitive { parameters, .. }) = expected.geometry.objects.get_mut("geom-valve-50").and_then(|o| o.shape.as_mut()) {
        parameters.cold_insert("width".into(), 0.3);
    }
    assert_eq!(after, expected);
}
