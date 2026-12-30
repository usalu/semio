//! 🩹️ Positional list deltas of the ISO 16757 diff: the keyed sparse patches and row deltas of the catalogue lists (product groups, classes, series, products, indexes, property definitions, subjects). See [`super`].

use super::*;

/// 🩹️ Sparse patch of the `catalogue.product_groups` row addressed by its key.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Iso16757ProductGroupsPatch {
    pub name: Option<String>,
}

impl protocol::list_delta::RowPatch<semio_s_artifact_norm_iso16757_model::part_1::ProductGroup> for Iso16757ProductGroupsPatch {
    fn commit_into(&self, row: &mut semio_s_artifact_norm_iso16757_model::part_1::ProductGroup, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.name {
            row.names.preferred.text = value.clone();
        }
        Ok(())
    }

    fn absorb(&mut self, later: Self) {
        if later.name.is_some() {
            self.name = later.name;
        }
    }

    fn inverse(&self, row: &semio_s_artifact_norm_iso16757_model::part_1::ProductGroup) -> Self {
        Self {
            name: self.name.as_ref().map(|_| row.names.preferred.text.clone()),
        }
    }

    fn is_empty(&self) -> bool {
        self.name.is_none()
    }
}

/// 🔑️ Key extractor of the foreign `ProductGroup` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Iso16757ProductGroupsRowsKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_iso16757_model::part_1::ProductGroup> for Iso16757ProductGroupsRowsKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_iso16757_model::part_1::ProductGroup) -> String {
        row.id.clone()
    }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `catalogue.product_groups` list (rows keyed by `id`).
    pub Iso16757ProductGroupsRows { removal: Iso16757ProductGroupsRemoved, insertion: Iso16757ProductGroupsInserted, relocation: Iso16757ProductGroupsMoved, modification: Iso16757ProductGroupsModified, row: semio_s_artifact_norm_iso16757_model::part_1::ProductGroup, patch: Iso16757ProductGroupsPatch, list: Vec<semio_s_artifact_norm_iso16757_model::part_1::ProductGroup>, key: String = by Iso16757ProductGroupsRowsKey }
}

/// 🩹️ Sparse patch of the `catalogue.product_classes` row addressed by its key.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Iso16757ProductClassesPatch {
    pub group_id: Option<String>,
    pub parent_id: Option<Iso16757ProductClassesPatchParentIdValue>,
    pub names: Option<semio_s_artifact_norm_iso16757_model::Names>,
    pub required_property_ids: Option<Vec<String>>,
    pub optional_property_ids: Option<Vec<String>>,
}

impl protocol::list_delta::RowPatch<semio_s_artifact_norm_iso16757_model::part_1::ProductClass> for Iso16757ProductClassesPatch {
    fn commit_into(&self, row: &mut semio_s_artifact_norm_iso16757_model::part_1::ProductClass, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.group_id {
            row.group_id = value.clone();
        }
        if let Some(value) = &self.parent_id {
            row.parent_id = value.value.clone();
        }
        if let Some(value) = &self.names {
            row.names = value.clone();
        }
        if let Some(value) = &self.required_property_ids {
            row.required_property_ids = value.clone();
        }
        if let Some(value) = &self.optional_property_ids {
            row.optional_property_ids = value.clone();
        }
        Ok(())
    }

    fn absorb(&mut self, later: Self) {
        if later.group_id.is_some() {
            self.group_id = later.group_id;
        }
        if later.parent_id.is_some() {
            self.parent_id = later.parent_id;
        }
        if later.names.is_some() {
            self.names = later.names;
        }
        if later.required_property_ids.is_some() {
            self.required_property_ids = later.required_property_ids;
        }
        if later.optional_property_ids.is_some() {
            self.optional_property_ids = later.optional_property_ids;
        }
    }

    fn inverse(&self, row: &semio_s_artifact_norm_iso16757_model::part_1::ProductClass) -> Self {
        Self {
            group_id: self.group_id.as_ref().map(|_| row.group_id.clone()),
            parent_id: self.parent_id.as_ref().map(|_| Iso16757ProductClassesPatchParentIdValue { value: row.parent_id.clone() }),
            names: self.names.as_ref().map(|_| row.names.clone()),
            required_property_ids: self.required_property_ids.as_ref().map(|_| row.required_property_ids.clone()),
            optional_property_ids: self.optional_property_ids.as_ref().map(|_| row.optional_property_ids.clone()),
        }
    }

    fn is_empty(&self) -> bool {
        self.group_id.is_none() && self.parent_id.is_none() && self.names.is_none() && self.required_property_ids.is_none() && self.optional_property_ids.is_none()
    }
}

/// 🔑️ Key extractor of the foreign `ProductClass` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Iso16757ProductClassesRowsKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_iso16757_model::part_1::ProductClass> for Iso16757ProductClassesRowsKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_iso16757_model::part_1::ProductClass) -> String {
        row.id.clone()
    }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `catalogue.product_classes` list (rows keyed by `id`).
    pub Iso16757ProductClassesRows { removal: Iso16757ProductClassesRemoved, insertion: Iso16757ProductClassesInserted, relocation: Iso16757ProductClassesMoved, modification: Iso16757ProductClassesModified, row: semio_s_artifact_norm_iso16757_model::part_1::ProductClass, patch: Iso16757ProductClassesPatch, list: Vec<semio_s_artifact_norm_iso16757_model::part_1::ProductClass>, key: String = by Iso16757ProductClassesRowsKey }
}

/// 🩹️ Sparse patch of the `catalogue.product_series` row addressed by its key.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Iso16757ProductSeriesPatch {
    pub class_id: Option<String>,
    pub names: Option<semio_s_artifact_norm_iso16757_model::Names>,
    pub shared_property_values: Option<semio_s_artifact_norm_iso16757_model::IdMap<semio_s_artifact_norm_iso16757_model::CatalogueValue>>,
    pub geometry_id: Option<Iso16757ProductSeriesPatchGeometryIdValue>,
}

impl protocol::list_delta::RowPatch<semio_s_artifact_norm_iso16757_model::part_1::ProductSeries> for Iso16757ProductSeriesPatch {
    fn commit_into(&self, row: &mut semio_s_artifact_norm_iso16757_model::part_1::ProductSeries, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.class_id {
            row.class_id = value.clone();
        }
        if let Some(value) = &self.names {
            row.names = value.clone();
        }
        if let Some(value) = &self.shared_property_values {
            row.shared_property_values = value.clone();
        }
        if let Some(value) = &self.geometry_id {
            row.geometry_id = value.value.clone();
        }
        Ok(())
    }

    fn absorb(&mut self, later: Self) {
        if later.class_id.is_some() {
            self.class_id = later.class_id;
        }
        if later.names.is_some() {
            self.names = later.names;
        }
        if later.shared_property_values.is_some() {
            self.shared_property_values = later.shared_property_values;
        }
        if later.geometry_id.is_some() {
            self.geometry_id = later.geometry_id;
        }
    }

    fn inverse(&self, row: &semio_s_artifact_norm_iso16757_model::part_1::ProductSeries) -> Self {
        Self {
            class_id: self.class_id.as_ref().map(|_| row.class_id.clone()),
            names: self.names.as_ref().map(|_| row.names.clone()),
            shared_property_values: self.shared_property_values.as_ref().map(|_| row.shared_property_values.clone()),
            geometry_id: self.geometry_id.as_ref().map(|_| Iso16757ProductSeriesPatchGeometryIdValue { value: row.geometry_id.clone() }),
        }
    }

    fn is_empty(&self) -> bool {
        self.class_id.is_none() && self.names.is_none() && self.shared_property_values.is_none() && self.geometry_id.is_none()
    }
}

/// 🔑️ Key extractor of the foreign `ProductSeries` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Iso16757ProductSeriesRowsKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_iso16757_model::part_1::ProductSeries> for Iso16757ProductSeriesRowsKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_iso16757_model::part_1::ProductSeries) -> String {
        row.id.clone()
    }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `catalogue.product_series` list (rows keyed by `id`).
    pub Iso16757ProductSeriesRows { removal: Iso16757ProductSeriesRemoved, insertion: Iso16757ProductSeriesInserted, relocation: Iso16757ProductSeriesMoved, modification: Iso16757ProductSeriesModified, row: semio_s_artifact_norm_iso16757_model::part_1::ProductSeries, patch: Iso16757ProductSeriesPatch, list: Vec<semio_s_artifact_norm_iso16757_model::part_1::ProductSeries>, key: String = by Iso16757ProductSeriesRowsKey }
}

/// 🖼️ Explicit replacement or clearing of Type 5 evidence.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct Iso16757Type5Update { #[value(required)] pub value: Option<semio_s_artifact_norm_iso16757_model::part_1::Type5Evidence> }

/// 🧩️ Type 5 evidence replacement for a variant identified within its product.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
pub struct Iso16757VariantType5Update { pub id: String, pub evidence: Iso16757Type5Update }

/// 🩹️ Sparse patch of the `catalogue.products` row addressed by its key.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct Iso16757ProductsPatch {
    pub name: Option<String>,
    pub type5: Option<Iso16757Type5Update>,
    pub variant_type5: Vec<Iso16757VariantType5Update>,
}

impl protocol::list_delta::RowPatch<semio_s_artifact_norm_iso16757_model::part_1::Product> for Iso16757ProductsPatch {
    fn commit_into(&self, row: &mut semio_s_artifact_norm_iso16757_model::part_1::Product, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        if self.variant_type5.iter().any(|update| !row.variants.iter().any(|variant| variant.id == update.id)) {
            return Err(protocol::MutationApplyError::new("mutation.apply.missing-target", "Variant does not exist"));
        }
        if let Some(value) = &self.name {
            row.names.preferred.text = value.clone();
        }
        if let Some(update) = &self.type5 { row.type5 = update.value.clone(); }
        for update in &self.variant_type5 {
            let variant = row.variants.iter_mut().find(|variant| variant.id == update.id).ok_or_else(|| protocol::MutationApplyError::new("mutation.apply.missing-target", "Variant does not exist"))?;
            variant.type5 = update.evidence.value.clone();
        }
        Ok(())
    }

    fn absorb(&mut self, later: Self) {
        if later.name.is_some() {
            self.name = later.name;
        }
        if later.type5.is_some() { self.type5 = later.type5; }
        for update in later.variant_type5 {
            if let Some(existing) = self.variant_type5.iter_mut().find(|item| item.id == update.id) { *existing = update; } else { self.variant_type5.push(update); }
        }
    }

    fn inverse(&self, row: &semio_s_artifact_norm_iso16757_model::part_1::Product) -> Self {
        Self {
            name: self.name.as_ref().map(|_| row.names.preferred.text.clone()),
            type5: self.type5.as_ref().map(|_| Iso16757Type5Update { value: row.type5.clone() }),
            variant_type5: self.variant_type5.iter().filter_map(|update| row.variants.iter().find(|variant| variant.id == update.id).map(|variant| Iso16757VariantType5Update { id: update.id.clone(), evidence: Iso16757Type5Update { value: variant.type5.clone() } })).collect(),
        }
    }

    fn is_empty(&self) -> bool {
        self.name.is_none() && self.type5.is_none() && self.variant_type5.is_empty()
    }
}

/// 🔑️ Key extractor of the foreign `Product` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Iso16757ProductsRowsKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_iso16757_model::part_1::Product> for Iso16757ProductsRowsKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_iso16757_model::part_1::Product) -> String {
        row.id.clone()
    }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `catalogue.products` list (rows keyed by `id`).
    pub Iso16757ProductsRows { removal: Iso16757ProductsRemoved, insertion: Iso16757ProductsInserted, relocation: Iso16757ProductsMoved, modification: Iso16757ProductsModified, row: semio_s_artifact_norm_iso16757_model::part_1::Product, patch: Iso16757ProductsPatch, list: Vec<semio_s_artifact_norm_iso16757_model::part_1::Product>, key: String = by Iso16757ProductsRowsKey }
}

/// 🩹️ Sparse patch of the `catalogue.product_indexes` row addressed by its key.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Iso16757ProductIndexesPatch {
    pub product_id: Option<String>,
    pub variant_id: Option<Iso16757ProductIndexesPatchVariantIdValue>,
    pub search_tags: Option<Vec<String>>,
}

impl protocol::list_delta::RowPatch<semio_s_artifact_norm_iso16757_model::part_1::ProductIndex> for Iso16757ProductIndexesPatch {
    fn commit_into(&self, row: &mut semio_s_artifact_norm_iso16757_model::part_1::ProductIndex, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.product_id {
            row.product_id = value.clone();
        }
        if let Some(value) = &self.variant_id {
            row.variant_id = value.value.clone();
        }
        if let Some(value) = &self.search_tags {
            row.search_tags = value.clone();
        }
        Ok(())
    }

    fn absorb(&mut self, later: Self) {
        if later.product_id.is_some() {
            self.product_id = later.product_id;
        }
        if later.variant_id.is_some() {
            self.variant_id = later.variant_id;
        }
        if later.search_tags.is_some() {
            self.search_tags = later.search_tags;
        }
    }

    fn inverse(&self, row: &semio_s_artifact_norm_iso16757_model::part_1::ProductIndex) -> Self {
        Self {
            product_id: self.product_id.as_ref().map(|_| row.product_id.clone()),
            variant_id: self.variant_id.as_ref().map(|_| Iso16757ProductIndexesPatchVariantIdValue { value: row.variant_id.clone() }),
            search_tags: self.search_tags.as_ref().map(|_| row.search_tags.clone()),
        }
    }

    fn is_empty(&self) -> bool {
        self.product_id.is_none() && self.variant_id.is_none() && self.search_tags.is_none()
    }
}

/// 🔑️ Key extractor of the foreign `ProductIndex` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Iso16757ProductIndexesRowsKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_iso16757_model::part_1::ProductIndex> for Iso16757ProductIndexesRowsKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_iso16757_model::part_1::ProductIndex) -> String {
        row.id.clone()
    }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `catalogue.product_indexes` list (rows keyed by `id`).
    pub Iso16757ProductIndexesRows { removal: Iso16757ProductIndexesRemoved, insertion: Iso16757ProductIndexesInserted, relocation: Iso16757ProductIndexesMoved, modification: Iso16757ProductIndexesModified, row: semio_s_artifact_norm_iso16757_model::part_1::ProductIndex, patch: Iso16757ProductIndexesPatch, list: Vec<semio_s_artifact_norm_iso16757_model::part_1::ProductIndex>, key: String = by Iso16757ProductIndexesRowsKey }
}

/// 🩹️ Sparse patch of the `catalogue.property_definitions` row addressed by its key.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Iso16757PropertyDefinitionsPatch {
    pub names: Option<semio_s_artifact_norm_iso16757_model::Names>,
    pub data_type: Option<String>,
    pub unit: Option<Iso16757PropertyDefinitionsPatchUnitValue>,
    pub cardinality: Option<semio_s_artifact_norm_iso16757_model::Cardinality>,
    pub kind: Option<semio_s_artifact_norm_iso16757_model::part_1::PropertyKind>,
    pub dictionary_property_id: Option<Iso16757PropertyDefinitionsPatchDictionaryPropertyIdValue>,
}

impl protocol::list_delta::RowPatch<semio_s_artifact_norm_iso16757_model::part_1::PropertyDefinition> for Iso16757PropertyDefinitionsPatch {
    fn commit_into(&self, row: &mut semio_s_artifact_norm_iso16757_model::part_1::PropertyDefinition, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.names {
            row.names = value.clone();
        }
        if let Some(value) = &self.data_type {
            row.data_type = value.clone();
        }
        if let Some(value) = &self.unit {
            row.unit = value.value.clone();
        }
        if let Some(value) = &self.cardinality {
            row.cardinality = value.clone();
        }
        if let Some(value) = &self.kind {
            row.kind = value.clone();
        }
        if let Some(value) = &self.dictionary_property_id {
            row.dictionary_property_id = value.value.clone();
        }
        Ok(())
    }

    fn absorb(&mut self, later: Self) {
        if later.names.is_some() {
            self.names = later.names;
        }
        if later.data_type.is_some() {
            self.data_type = later.data_type;
        }
        if later.unit.is_some() {
            self.unit = later.unit;
        }
        if later.cardinality.is_some() {
            self.cardinality = later.cardinality;
        }
        if later.kind.is_some() {
            self.kind = later.kind;
        }
        if later.dictionary_property_id.is_some() {
            self.dictionary_property_id = later.dictionary_property_id;
        }
    }

    fn inverse(&self, row: &semio_s_artifact_norm_iso16757_model::part_1::PropertyDefinition) -> Self {
        Self {
            names: self.names.as_ref().map(|_| row.names.clone()),
            data_type: self.data_type.as_ref().map(|_| row.data_type.clone()),
            unit: self.unit.as_ref().map(|_| Iso16757PropertyDefinitionsPatchUnitValue { value: row.unit.clone() }),
            cardinality: self.cardinality.as_ref().map(|_| row.cardinality.clone()),
            kind: self.kind.as_ref().map(|_| row.kind.clone()),
            dictionary_property_id: self.dictionary_property_id.as_ref().map(|_| Iso16757PropertyDefinitionsPatchDictionaryPropertyIdValue { value: row.dictionary_property_id.clone() }),
        }
    }

    fn is_empty(&self) -> bool {
        self.names.is_none() && self.data_type.is_none() && self.unit.is_none() && self.cardinality.is_none() && self.kind.is_none() && self.dictionary_property_id.is_none()
    }
}

/// 🔑️ Key extractor of the foreign `PropertyDefinition` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Iso16757PropertyDefinitionsRowsKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_iso16757_model::part_1::PropertyDefinition> for Iso16757PropertyDefinitionsRowsKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_iso16757_model::part_1::PropertyDefinition) -> String {
        row.id.clone()
    }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `catalogue.property_definitions` list (rows keyed by `id`).
    pub Iso16757PropertyDefinitionsRows { removal: Iso16757PropertyDefinitionsRemoved, insertion: Iso16757PropertyDefinitionsInserted, relocation: Iso16757PropertyDefinitionsMoved, modification: Iso16757PropertyDefinitionsModified, row: semio_s_artifact_norm_iso16757_model::part_1::PropertyDefinition, patch: Iso16757PropertyDefinitionsPatch, list: Vec<semio_s_artifact_norm_iso16757_model::part_1::PropertyDefinition>, key: String = by Iso16757PropertyDefinitionsRowsKey }
}

/// 🩹️ Sparse patch of the `dictionary.subjects` row addressed by its key.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct Iso16757SubjectsPatch {
    pub kind: Option<semio_s_artifact_norm_iso16757_model::part_4::SubjectKind>,
    pub names: Option<semio_s_artifact_norm_iso16757_model::Names>,
    pub definition: Option<semio_s_plugin_norm_compliance::LocalizedText>,
    pub parent_id: Option<Iso16757SubjectsPatchParentIdValue>,
}

impl protocol::list_delta::RowPatch<semio_s_artifact_norm_iso16757_model::part_4::Subject> for Iso16757SubjectsPatch {
    fn commit_into(&self, row: &mut semio_s_artifact_norm_iso16757_model::part_4::Subject, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        if let Some(value) = &self.kind {
            row.kind = value.clone();
        }
        if let Some(value) = &self.names {
            row.names = value.clone();
        }
        if let Some(value) = &self.definition {
            row.definition = value.clone();
        }
        if let Some(value) = &self.parent_id {
            row.parent_id = value.value.clone();
        }
        Ok(())
    }

    fn absorb(&mut self, later: Self) {
        if later.kind.is_some() {
            self.kind = later.kind;
        }
        if later.names.is_some() {
            self.names = later.names;
        }
        if later.definition.is_some() {
            self.definition = later.definition;
        }
        if later.parent_id.is_some() {
            self.parent_id = later.parent_id;
        }
    }

    fn inverse(&self, row: &semio_s_artifact_norm_iso16757_model::part_4::Subject) -> Self {
        Self {
            kind: self.kind.as_ref().map(|_| row.kind.clone()),
            names: self.names.as_ref().map(|_| row.names.clone()),
            definition: self.definition.as_ref().map(|_| row.definition.clone()),
            parent_id: self.parent_id.as_ref().map(|_| Iso16757SubjectsPatchParentIdValue { value: row.parent_id.clone() }),
        }
    }

    fn is_empty(&self) -> bool {
        self.kind.is_none() && self.names.is_none() && self.definition.is_none() && self.parent_id.is_none()
    }
}

/// 🔑️ Key extractor of the foreign `Subject` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Iso16757SubjectsRowsKey;

impl protocol::list_delta::KeyOf<semio_s_artifact_norm_iso16757_model::part_4::Subject> for Iso16757SubjectsRowsKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_iso16757_model::part_4::Subject) -> String {
        row.id.clone()
    }
}

protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Positional row delta of the `dictionary.subjects` list (rows keyed by `id`).
    pub Iso16757SubjectsRows { removal: Iso16757SubjectsRemoved, insertion: Iso16757SubjectsInserted, relocation: Iso16757SubjectsMoved, modification: Iso16757SubjectsModified, row: semio_s_artifact_norm_iso16757_model::part_4::Subject, patch: Iso16757SubjectsPatch, list: Vec<semio_s_artifact_norm_iso16757_model::part_4::Subject>, key: String = by Iso16757SubjectsRowsKey }
}
