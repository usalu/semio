//! 🧪️ The streamed catalogue library equals the batch export and its Part 21 writer byte for byte, whatever the page size.

use super::*;
use crate::part_libraries::part_5::export_ifc_step;
use semio_s_artifact_norm_iso16757_model::part_1::{DescriptiveObject, PropertyValue};
use semio_s_artifact_norm_iso16757_model::{CatalogueUnit, DimensionSignature, Iso16757Snapshot};

#[derive(Default)]
struct Orders { rows: [Vec<usize>; 7], products: Vec<Option<u64>>, references: Vec<Option<u64>> }

impl Orders {
    fn build(&mut self, catalogue: &Catalogue, orders: &[IfcOrder]) {
        for order in orders {
            let mut rows: Vec<usize> = (0..order.extent(catalogue)).collect();
            rows.sort_by(|left, right| order.compare(catalogue, self, *left, *right));
            self.rows[*order as usize] = rows;
        }
    }
}

impl IfcCatalogueOrders for Orders {
    fn row(&self, order: IfcOrder, rank: usize) -> Option<usize> { self.rows[order as usize].get(rank).copied() }
    fn product_entity(&self, product: usize) -> Option<u64> { self.products[product] }
    fn reference_entity(&self, rank: usize) -> Option<u64> { self.references[rank] }
}

fn stream(catalogue: &Catalogue, page: usize, work: usize) -> Result<String, IfcLibraryError> {
    let mut orders = Orders { products: vec![None; catalogue.products.len()], references: vec![None; catalogue.property_definitions.len()], ..Default::default() };
    orders.build(catalogue, &IfcOrder::SOURCE);
    let (mut walk, mut bytes, mut derived) = (IfcCatalogueWalk::default(), Vec::new(), false);
    while !walk.is_complete() {
        if walk.is_checked() && !derived {
            orders.build(catalogue, &IfcOrder::DERIVED);
            derived = true;
        }
        if let Some(note) = walk.note() {
            let slot = match note {
                IfcNote::Product { product, entity } => (&mut orders.products[product], entity),
                IfcNote::Reference { rank, entity } => (&mut orders.references[rank], entity),
            };
            assert!(slot.0.replace(slot.1).is_none(), "{note:?} is published once");
            walk.accept_note();
        }
        let mut buffer = vec![0; page];
        let written = walk.write(catalogue, &orders, &mut buffer, work)?;
        bytes.extend_from_slice(&buffer[..written]);
    }
    Ok(String::from_utf8(bytes).expect("Part 21 text is ASCII"))
}

fn value(id: &str, value: CatalogueValue) -> PropertyValue { PropertyValue { definition_id: id.into(), value, function_id: None } }

fn edit(catalogue: &mut Catalogue, name: &str) {
    let long = |bytes| "x".repeat(bytes);
    match name {
        "properties" => {
            let mut length = catalogue.property_definitions[0].clone();
            length.unit = Some(CatalogueUnit { symbol: "mm".into(), dimension: DimensionSignature::LENGTH, si_factor: 0.001 });
            let mut mass = length.clone();
            (length.id, mass.id) = ("z-length".into(), "a-mass".into());
            mass.unit = Some(CatalogueUnit { symbol: "g".into(), dimension: DimensionSignature::MASS, si_factor: 0.001 });
            let (mut first, mut second) = (length.clone(), length.clone());
            (first.id, first.unit, first.dictionary_property_id) = ("m-text".into(), None, Some("0f0f0f0f-1111-2222-3333-444444444444".into()));
            (second.id, second.unit, second.dictionary_property_id) = ("b-text".into(), None, Some("0f0f0f0f-1111-2222-3333-555555555555".into()));
            catalogue.property_definitions.extend([length, mass, first, second]);
            catalogue.products[0].static_properties = vec![
                value("z-length", CatalogueValue::Decimal { value: 12.5 }), value("m-text", CatalogueValue::Text { value: "text".into() }),
                value("b-text", CatalogueValue::Identifier { value: "id".into() }), value("a-mass", CatalogueValue::Decimal { value: 2500.0 }),
                value("undefined", CatalogueValue::Boolean { value: true }), value("count", CatalogueValue::Integer { value: -3 }),
                value("ratio", CatalogueValue::Decimal { value: -0.000_012_5 }), value("list", CatalogueValue::List { items: vec![] }),
            ];
        }
        "sharedIdentifier" => {
            let identifier = Some("0f0f0f0f-1111-2222-3333-444444444444".to_owned());
            for definition in catalogue.property_definitions.iter_mut().rev().take(4) { definition.dictionary_property_id.clone_from(&identifier); }
        }
        "shareValues" => {
            let id = catalogue.products[0].series_id.clone();
            let series = catalogue.product_series.iter_mut().find(|series| series.id == id).unwrap();
            series.shared_property_values.cold_insert("z-length".into(), CatalogueValue::Decimal { value: 99.0 });
            series.shared_property_values.cold_insert("aa-shared".into(), CatalogueValue::Integer { value: 7 });
        }
        "functionBound" => catalogue.products[0].static_properties[0].function_id = Some("function".into()),
        "moreProducts" => for id in ["zz", "0", "é"] {
            let mut product = catalogue.products[0].clone();
            product.id = id.into();
            product.static_properties.truncate(id.len());
            catalogue.products.push(product);
        },
        "escapes" => {
            catalogue.products[0].names.preferred.text = "it's a \\ Größe 界😀 é😀".into();
            catalogue.products[0].static_properties[1].value = CatalogueValue::Text { value: "'\\äöü\n".into() };
        }
        "longText" => catalogue.products[0].static_properties[1].value = CatalogueValue::Text { value: "ä".repeat(IFC_TEXT_BYTES / 2) },
        "tooLongText" => catalogue.products[0].static_properties[1].value = CatalogueValue::Text { value: long(IFC_TEXT_BYTES + 1) },
        "documents" => catalogue.descriptive_objects = ["b", "a"].map(|id| DescriptiveObject { id: id.into(), uri: format!("https://example.invalid/{id}"), media_type: "application/pdf".into(), language: None, checksum: None }).into(),
        "reverse" => {
            catalogue.product_classes.reverse();
            catalogue.product_series.reverse();
            catalogue.property_definitions.reverse();
            catalogue.products.reverse();
            catalogue.descriptive_objects.reverse();
        }
        "noVersion" => catalogue.dictionary.version.clear(),
        "noDictionary" => catalogue.dictionary.id.clear(),
        "noProducts" => catalogue.products.clear(),
        "noClasses" => catalogue.product_classes.clear(),
        "duplicateClass" => catalogue.product_classes.push(catalogue.product_classes[0].clone()),
        "duplicateSeries" => catalogue.product_series.push(catalogue.product_series[0].clone()),
        "duplicateDefinition" => catalogue.property_definitions.push(catalogue.property_definitions[0].clone()),
        "duplicateProduct" => catalogue.products.push(catalogue.products[0].clone()),
        "duplicateDocument" => catalogue.descriptive_objects.push(catalogue.descriptive_objects[0].clone()),
        "missingSeries" => catalogue.products[0].series_id = "missing".into(),
        "duplicateValue" => { let row = catalogue.products[0].static_properties[0].clone(); catalogue.products[0].static_properties.push(row); }
        "notFinite" => catalogue.products[0].static_properties[0].value = CatalogueValue::Decimal { value: f64::NAN },
        "blankProductName" => catalogue.products[0].names.preferred.text = " ".into(),
        "blankClassName" => catalogue.product_classes[0].names.preferred.text.clear(),
        "blankManufacturer" => catalogue.manufacturer.id.clear(),
        "longProductId" => catalogue.products[0].id = long(IFC_IDENTIFIER_BYTES + 1),
        _ => panic!("unknown catalogue edit {name}"),
    }
}

#[test]
fn every_page_size_writes_the_batch_export() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../walk-cases.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let mut catalogue = Iso16757Snapshot::reference_fixture().catalogue;
        for name in case["edits"].as_array().unwrap() { edit(&mut catalogue, name.as_str().unwrap()); }
        let expected = export_ifc_step(&catalogue).map_err(|error| error.messages());
        assert_eq!(expected.is_ok(), case["outcome"] == "export", "{}: {expected:?}", case["id"]);
        for (page, work) in [(4096, 512), (1, 1), (7, 64)] {
            let actual = stream(&catalogue, page, work).map_err(|error| error.messages());
            assert!(actual == expected, "{} with pages of {page} bytes:\n{actual:?}\n{expected:?}", case["id"]);
        }
    }
}

#[test]
fn a_later_refusal_reports_the_prefix_already_written() {
    let mut catalogue = Iso16757Snapshot::reference_fixture().catalogue;
    catalogue.product_classes.truncate(1);
    catalogue.product_classes[0].id = "a-valid".into();
    let mut invalid = catalogue.product_classes[0].clone();
    invalid.id = "zzz-invalid".into();
    invalid.names.preferred.text.clear();
    catalogue.product_classes.push(invalid);
    let mut orders = Orders::default();
    orders.build(&catalogue, &IfcOrder::SOURCE);
    let mut walk = IfcCatalogueWalk { phase: Phase::Classes, ..Default::default() };
    let mut page = [0; 4096];
    let (_error, written) = walk.write_progress(&catalogue, &orders, &mut page, 64).expect_err("second class is invalid");
    assert!(written > 0);
    assert!(std::str::from_utf8(&page[..written]).unwrap().contains("IFCGROUP"));
}
