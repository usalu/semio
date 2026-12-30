/// 🧾️ The reference catalogue with at least one entry in every list and every optional entry made, so a law that edits each entry reaches all of them.
pub fn every_list() -> Iso16757Snapshot {
    use semio_s_artifact_norm_iso16757_model::{part_1, part_2, part_4, Cardinality, CatalogueUnit, CatalogueValue, DimensionSignature};
    let decimal = |value: f64| CatalogueValue::Decimal { value };
    let millimetre = || CatalogueUnit { symbol: "mm".into(), dimension: DimensionSignature::LENGTH, si_factor: 0.001 };
    let evidence = |assessed_at: &str| part_1::Type5Evidence {
        geometry_id: "geom-valve-50".into(),
        recognition: Some(part_1::RecognitionAssessment { result: part_1::RecognitionResult::Recognized, assessed_class_id: "class-valve".into(), assessed_geometry_fingerprint: "fingerprint".into(), assessor: "assessor".into(), assessed_at: assessed_at.into() }),
    };
    let mut document = Iso16757Snapshot::reference_fixture();
    let dictionary = &mut document.dictionary;
    let mut child = dictionary.subjects[0].clone();
    (child.id, child.parent_id) = ("subject-ball-valve".into(), Some("subject-valve".into()));
    dictionary.meta_subjects.push(part_4::Subject { id: "subject-meta".into(), ..child.clone() });
    dictionary.subjects.push(child);
    dictionary.relationships = [("rel-subtype", part_4::RelationshipKind::IsSubtypeOf), ("rel-part", part_4::RelationshipKind::HasPart), ("rel-block", part_4::RelationshipKind::HasBlock)]
        .map(|(id, kind)| part_4::Relationship { id: id.into(), kind, source_id: "subject-ball-valve".into(), target_id: "subject-valve".into(), cardinality: Cardinality::required() })
        .to_vec();
    dictionary.properties[0].value_constraints[0].allowed_values = vec!["50".into(), "80".into()];
    let catalogue = &mut document.catalogue;
    (catalogue.metadata.lifecycle.valid_from, catalogue.metadata.lifecycle.valid_to) = (Some("2025-01-01".into()), Some("2026-01-01".into()));
    let mut class = catalogue.product_classes[0].clone();
    (class.id, class.parent_id, class.optional_property_ids) = ("class-ball-valve".into(), Some("class-valve".into()), vec!["prop-dn".into()]);
    catalogue.product_classes.push(class);
    catalogue.product_series[0].shared_property_values.cold_insert("prop-dn".into(), decimal(50.0));
    let mut spare = catalogue.products[0].clone();
    spare.id = "product-spare".into();
    let product = &mut catalogue.products[0];
    product.static_properties.push(part_1::PropertyValue { definition_id: "prop-dn".into(), value: CatalogueValue::Quantity { value: 50.0, unit: millimetre() }, function_id: Some("dn".into()) });
    product.type5 = Some(evidence("2026-01-01T00:00:00Z"));
    product.variants[0].type5 = Some(evidence("2026-01-02T00:00:00Z"));
    product.variants[0].property_values.push(part_1::PropertyValue { definition_id: "prop-dn".into(), value: CatalogueValue::Controlled { value: "50".into(), list_id: "dn-list".into() }, function_id: None });
    catalogue.products.push(spare);
    catalogue.accessories.cold_insert("product-cv".into(), vec![part_1::AccessoryRelationship { accessory_product_id: "product-spare".into(), required: true, quantity: Cardinality::required(), compatibility_condition: Some("dn = 50".into()) }]);
    catalogue.compositions.cold_insert("product-cv".into(), vec![part_1::CompositionRelationship { component_product_id: "product-spare".into(), quantity: 1 }]);
    catalogue.descriptive_objects.push(part_1::DescriptiveObject { id: "media-manual".into(), media_type: "application/pdf".into(), uri: "https://example.invalid/manual.pdf".into(), language: Some("en".into()), checksum: Some("sha256:00".into()) });
    catalogue.extensions.fields.cold_insert("note".into(), semio_framework_value::DslValue::String("extension".into()));
    let valve = document.geometry.objects.get_mut("geom-valve-50").expect("object");
    valve.surfaces.push(part_2::SurfaceDefinition { id: "surface-top".into(), purpose: "label".into(), bounds: valve.spaces[0].bounds.clone() });
    let mut twin = valve.clone();
    let part = |geometry_id: &str| part_2::GeometryNode::Reference { geometry_id: geometry_id.into() };
    twin.id = "geom-twin".into();
    twin.symbolic = twin.shape.take();
    twin.shape = Some(part_2::GeometryNode::Boolean {
        operator: part_2::BooleanOperator::Union,
        children: vec![part("geom-valve-50"), part_2::GeometryNode::Transform { translation: [1.0, 0.0, 0.0], rotation_deg: [0.0, 0.0, 90.0], child: Box::new(part("geom-valve-50")) }],
    });
    document.geometry.objects.cold_insert("geom-twin".into(), twin);
    document.selection.constraints.push(part_1::SelectionConstraint { id: "constraint-range".into(), property_id: "prop-dn".into(), operator: part_1::ConstraintOperator::InRange, value: CatalogueValue::Range { min: 20.0, max: 80.0, unit: Some(millimetre()) } });
    document
}
