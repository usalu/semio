//! 📚️ Part 1 of the ISO 16757 snapshot: the product catalogue with manufacturers, groups, classes, series, properties, variants, products, relationships, selection and BIM embedding. See [`super`].

use super::catalogue_core::{Cardinality, CatalogueId, CatalogueUnit, CatalogueValue, DictionaryRef, ExtensionBag, IdMap, Lifecycle, Names};

/// 🏭️ Manufacturer metadata.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct Manufacturer {
    pub id: String,
    pub names: Names,
}

/// 📦️ Product group declaration.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct ProductGroup {
    pub id: String,
    pub names: Names,
    pub dictionary_subject_id: Option<String>,
}

/// 🏷️ Product class in a hierarchy.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct ProductClass {
    pub id: String,
    pub group_id: String,
    pub parent_id: Option<String>,
    pub names: Names,
    pub required_property_ids: Vec<String>,
    pub optional_property_ids: Vec<String>,
}

/// 📚️ Product series sharing geometry and properties.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct ProductSeries {
    pub id: String,
    pub class_id: String,
    pub names: Names,
    pub shared_property_values: IdMap<CatalogueValue>,
    pub geometry_id: Option<String>,
}

/// 🔧️ Variant parameter domain.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct ParameterDomain {
    pub parameter_id: String,
    pub allowed_values: Vec<CatalogueValue>,
    pub default_value: Option<CatalogueValue>,
}

/// 🧮️ Property definition.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct PropertyDefinition {
    pub id: String,
    pub names: Names,
    pub data_type: String,
    pub unit: Option<CatalogueUnit>,
    pub cardinality: Cardinality,
    pub kind: PropertyKind,
    pub dictionary_property_id: Option<String>,
}

/// 📊️ Property kind per Part 1 §5.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
pub enum PropertyKind {
    Static,
    Dynamic,
    Selection,
    External,
}

/// 📋️ Property value on a product or variant.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct PropertyValue {
    pub definition_id: String,
    pub value: CatalogueValue,
    pub function_id: Option<String>,
}

/// 🔍️ Recorded product-class recognition outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub enum RecognitionResult {
    #[dsl(key = "recognized")]
    Recognized,
    #[dsl(key = "notRecognized")]
    NotRecognized,
}

/// 🧾️ Recognition decision and its provenance.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase", validate = "Self::admit", validate_controlled = "Self::admit_controlled")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct RecognitionAssessment {
    pub result: RecognitionResult,
    pub assessed_class_id: String,
    pub assessed_geometry_fingerprint: String,
    pub assessor: String,
    pub assessed_at: String,
}

impl RecognitionAssessment {
    /// 🛂️ Refuses an assessment time the schema's pattern refuses.
    pub fn admit(&self) -> Result<(), semio_framework_value::ValueError> {
        if valid_type5_assessed_at(&self.assessed_at) { Ok(()) } else { Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "the assessment time is not a UTC calendar instant")) }
    }

    fn admit_controlled(&self, control: &mut semio_framework_value::native_decoding::NativeDecodeControl<'_>) -> Result<(), semio_framework_value::ValueError> {
        control.step()?;
        self.admit()
    }
}

/// 🖼️ Type 5 geometry and optional recognition evidence.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct Type5Evidence { pub geometry_id: String, #[value(required)] pub recognition: Option<RecognitionAssessment> }

/// 📅️ Accepts a valid UTC Gregorian assessment timestamp.
pub fn valid_type5_assessed_at(value: &str) -> bool {
    let b = value.as_bytes();
    if b.len() < 20 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[13] != b':' || b[16] != b':' || b[b.len() - 1] != b'Z' { return false; }
    if b.len() != 20 && (b.len() < 22 || b[19] != b'.' || !b[20..b.len()-1].iter().all(u8::is_ascii_digit)) { return false; }
    let number = |a: usize, z: usize| -> Option<u32> { let mut n = 0; for c in &b[a..z] { if !c.is_ascii_digit() { return None; } n = n * 10 + u32::from(c - b'0'); } Some(n) };
    let (Some(year), Some(month), Some(day), Some(hour), Some(minute), Some(second)) = (number(0,4), number(5,7), number(8,10), number(11,13), number(14,16), number(17,19)) else { return false; };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month { 1|3|5|7|8|10|12 => 31, 4|6|9|11 => 30, 2 if leap => 29, 2 => 28, _ => 0 };
    year > 0 && day > 0 && day <= days && hour < 24 && minute < 60 && second < 60
}

/// 🧩️ Product variant with parameters.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct ProductVariant {
    pub id: String,
    pub parameter_values: IdMap<CatalogueValue>,
    pub property_values: Vec<PropertyValue>,
    pub article_number: Option<String>,
    pub geometry_id: Option<String>,
    pub type5: Option<Type5Evidence>,
}

/// 📦️ Catalogue product (generic or resolved).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct Product {
    pub id: String,
    pub series_id: String,
    pub names: Names,
    pub parameter_domains: Vec<ParameterDomain>,
    pub variants: Vec<ProductVariant>,
    pub static_properties: Vec<PropertyValue>,
    pub type5: Option<Type5Evidence>,
}

/// 🔍️ Product index for selection.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct ProductIndex {
    pub id: String,
    pub product_id: String,
    pub variant_id: Option<String>,
    pub search_tags: Vec<String>,
}

/// 🔗️ Accessory relationship.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct AccessoryRelationship {
    pub accessory_product_id: String,
    pub required: bool,
    pub quantity: Cardinality,
    pub compatibility_condition: Option<String>,
}

/// 🧱️ Composition relationship (`hasPart`).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct CompositionRelationship {
    pub component_product_id: String,
    pub quantity: u32,
}

/// 🖼️ Geometry reference.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct GeometryReference {
    pub geometry_id: String,
    pub lod: Option<String>,
}

/// 📄️ Descriptive media object.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct DescriptiveObject {
    pub id: String,
    pub media_type: String,
    pub uri: String,
    pub language: Option<String>,
    pub checksum: Option<String>,
}

/// 📚️ Full catalogue document.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct Catalogue {
    pub id: CatalogueId,
    pub metadata: CatalogueMetadata,
    pub manufacturer: Manufacturer,
    pub dictionary: DictionaryRef,
    #[dsl(table)]
    pub product_groups: Vec<ProductGroup>,
    #[dsl(table)]
    pub product_classes: Vec<ProductClass>,
    #[dsl(table)]
    pub product_series: Vec<ProductSeries>,
    #[dsl(table)]
    pub products: Vec<Product>,
    #[dsl(table)]
    pub product_indexes: Vec<ProductIndex>,
    #[dsl(table)]
    pub property_definitions: Vec<PropertyDefinition>,
    pub accessories: IdMap<Vec<AccessoryRelationship>>,
    pub compositions: IdMap<Vec<CompositionRelationship>>,
    #[dsl(table)]
    pub descriptive_objects: Vec<DescriptiveObject>,
    pub extensions: ExtensionBag,
}

/// 📋️ Catalogue metadata.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct CatalogueMetadata {
    pub names: Names,
    pub lifecycle: Lifecycle,
    pub edition_profile: EditionProfile,
}

/// 📑️ Supported ISO 16757 edition profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
pub enum EditionProfile {
    #[dsl(key = "part1_2015")]
    Part1_2015,
    #[dsl(key = "part2_2016")]
    Part2_2016,
    #[dsl(key = "part4_2025")]
    Part4_2025,
    #[dsl(key = "part5_2025")]
    Part5_2025,
    #[dsl(key = "fullPublished")]
    FullPublished,
}

/// 🎯️ Selection constraint on a property.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct SelectionConstraint {
    #[cfg_attr(any(test, feature = "test-support"), serde(default))]
    pub id: String,
    pub property_id: String,
    pub operator: ConstraintOperator,
    pub value: CatalogueValue,
}

/// ⚖️ Constraint operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
pub enum ConstraintOperator {
    Equal,
    #[dsl(key = "notEqual")]
    NotEqual,
    #[dsl(key = "lessThan")]
    LessThan,
    #[dsl(key = "greaterThan")]
    GreaterThan,
    #[dsl(key = "inRange")]
    InRange,
}

/// 🔎️ Selection request.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct SelectionRequest {
    pub class_id: String,
    pub constraints: Vec<SelectionConstraint>,
    pub series_id: Option<String>,
}

/// 🙅️ Why a product index does not match the selection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SelectionMiss {
    MissingProperty { index: String, property: String },
    ConstraintNotMet { index: String, property: String },
}

impl SelectionMiss {
    /// 🗣️ The cause in English and German, as a part of a sentence.
    pub fn words(&self) -> (String, String) {
        match self {
            Self::MissingProperty { index, property } => (format!("the product of index '{index}' has no property '{property}'"), format!("das Produkt des Index '{index}' hat keine Eigenschaft '{property}'")),
            Self::ConstraintNotMet { index, property } => (format!("the property '{property}' of index '{index}' does not meet its constraint"), format!("die Eigenschaft '{property}' des Index '{index}' erfüllt ihre Bedingung nicht")),
        }
    }
}

/// ✅️ Selection outcome.
#[derive(Clone, Debug, PartialEq)]
pub struct SelectionResult {
    pub matches: Vec<ProductIndex>,
    pub ambiguity: bool,
    pub misses: Vec<SelectionMiss>,
}

/// 🏗️ BIM embedding workflow state.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct BimEmbedding {
    pub selected_index_id: String,
    pub frozen_parameters: std::collections::HashMap<String, CatalogueValue>,
    pub resolved_properties: Vec<PropertyValue>,
    pub resolved_article_number: Option<String>,
    pub resolved_geometry_id: Option<String>,
    pub catalogue_provenance: CatalogueId,
    pub dictionary_provenance: DictionaryRef,
}
