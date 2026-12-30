//! 🧬️ Vdi3805 snapshot schema — artifact-lane fields only.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use framework_schema::ArtifactSchema;
use semio_framework_value::retained_clone::ordered_map::RetainedOrderedMap;

#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, ArtifactSchema, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
#[dsl(id = "norm.vdi3805", layout = "lines")]
#[artifact_schema(id = "s.norm.vdi3805")]
pub struct Vdi3805Snapshot {
    #[state(artifact)]
    pub catalog: ManufacturerCatalog,
    #[state(artifact)]
    pub edition_profile: RetainedOrderedMap<String, EditionProfileChoice>,
    #[state(artifact)]
    pub correction_as_of: EditionId,
    #[state(artifact)]
    pub strict_mode: bool,
    #[state(artifact)]
    pub geometry: RetainedOrderedMap<String, ParametricGeometry>,
    #[state(artifact)]
    pub curves: RetainedOrderedMap<String, CharacteristicCurve>,
    #[state(artifact)]
    pub limits: SecurityLimits,
}

impl Vdi3805Snapshot {
    /// 🔍️ The searchable catalogue index, derived from `catalog.products` on every call and never stored or persisted.
    pub fn index(&self) -> CatalogIndex {
        CatalogIndex::from_catalog(&self.catalog)
    }

    /// 🚫️ Why this document cannot be imported: the first geometry or curve whose key no value path can write.
    pub fn import_refusal(&self) -> Option<semio_s_plugin_norm_compliance::LocalizedCopy> {
        self.geometry.keys().chain(self.curves.keys()).find_map(|id| map_id_refusal(id))
    }
}

impl Default for Vdi3805Snapshot {
    fn default() -> Self {
        crate::reference_fixture()
    }
}

#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔤️localized-text-and-units/🦀️.rs"]
mod localized_text_and_units;
pub use localized_text_and_units::{bilingual, text_in, VdiQuantityKind, VdiUnit};

#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🏷️product-identity-and-links/🦀️.rs"]
mod product_identity_and_links;
pub use product_identity_and_links::{AccessoryLink, CompositionLink, ExtensionBag, ManufacturerFile, ProductIdentity};

#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🛡️limits-and-code-tables/🦀️.rs"]
mod limits_and_code_tables;
pub use limits_and_code_tables::{
    SecurityLimits, CONNECTION_TYPE_CODES, CONNECTION_TYPE_ROWS, FILTER_CLASS_CODES, FILTER_CLASS_ROWS, PRESSURE_CLASS_CODES, PRESSURE_CLASS_ROWS, SHEET_NUMERIC_BOUNDS_16_PRESSURE_DROP_PA, SHEET_NUMERIC_BOUNDS_AIRFLOW,
    SHEET_NUMERIC_BOUNDS_DN,
    TYPE_CODE_CODES,
};

#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🗂️sheet-registry/🦀️.rs"]
mod sheet_registry;
pub use sheet_registry::{Domain, EditionId, SchemaStatus, SheetEntry, SheetId, PART_18_PROJECT, PART_37_DRAFT, SHEET_ENTRIES};

#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧾️record-families/🦀️.rs"]
mod record_families;
pub use record_families::{BuildingSystemNumber, RecordFamilyId};

#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧮️sheet-attributes/🦀️.rs"]
mod sheet_attributes;
pub use sheet_attributes::{
    attributes_from_records, sheet_attribute_field, sheet_attribute_object, sheet_attribute_real, sheet_attribute_u16, GenericAttribute, GenericAttributes, HeatGeneratorAttributes, NativeRecord, PumpHeatingAttributes, RadiatorAttributes,
    SheetAttributes, ValveHeatingAttributes,
};

#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📚️catalog-model/🦀️.rs"]
mod catalog_model;
pub use catalog_model::{addressable_id, map_id_refusal, record_700_projects_title, sync_identity_into_records, sync_titles_into_records, sync_typed_attributes_into_records, BoundingBox, CatalogIndex, CatalogIndexEntry, CatalogueProduct, CharacteristicCurve, Configuration, ConnectionPoint, CurvePoint, ManufacturerCatalog, ParametricGeometry};

#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🩺️diagnostics-and-edition-profile/🦀️.rs"]
mod diagnostics_and_edition_profile;
pub use diagnostics_and_edition_profile::{Diagnostic, EditionProfileChoice, Severity};

#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧪️reference-fixture/🦀️.rs"]
mod reference_dataset;
pub use reference_dataset::{
    all_conforming_blatt_examples, conforming_radiator_dataset, conforming_pump_dataset, conforming_heat_generator_dataset, conforming_blatt_dataset, conforming_valve_dataset, nonconforming_radiator_dataset,
    nonconforming_pump_dataset, nonconforming_heat_generator_dataset, nonconforming_blatt_dataset, nonconforming_valve_dataset, reference_fixture, scaled_valve_dataset, ASSESSED_BLATT_SHEETS,
};

