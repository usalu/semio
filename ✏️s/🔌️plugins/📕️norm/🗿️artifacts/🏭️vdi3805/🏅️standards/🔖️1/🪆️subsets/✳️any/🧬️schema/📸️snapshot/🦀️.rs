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
#[artifact_schema(id = "s.norm-product-data.vdi3805")]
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
    #[state(artifact)]
    #[cfg_attr(any(test, feature = "test-support"), serde(default, skip_serializing_if = "Option::is_none"))]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub stated_zeros: Option<Vec<StatedZero>>,
}

impl Vdi3805Snapshot {
    /// 🔍️ The searchable catalogue index, derived from `catalog.products` on every call and never stored or persisted.
    pub fn index(&self) -> CatalogIndex {
        CatalogIndex::from_catalog(&self.catalog)
    }

    /// 🚫️ Why this document cannot be imported: the first geometry or curve whose key no value path can write, or a list of stated zeros that is not in its one written form.
    pub fn import_refusal(&self) -> Option<semio_s_plugin_norm_compliance::LocalizedCopy> {
        self.geometry.keys().chain(self.curves.keys()).find_map(|id| map_id_refusal(id)).or_else(|| semio_s_plugin_norm_compliance::statements_refusal(self.stated_zeros.as_deref()))
    }
}

impl Default for Vdi3805Snapshot {
    fn default() -> Self {
        crate::reference_fixture()
    }
}

#[path = "0️⃣️stated-zeros/🦀️.rs"]
mod stated_zeros;
pub use semio_s_plugin_norm_compliance::StatedZero;
pub use stated_zeros::ZERO_PATHS;

#[path = "🔤️localized-text-and-units/🦀️.rs"]
mod localized_text_and_units;
pub use localized_text_and_units::{bilingual, text_in, VdiQuantityKind, VdiUnit};

#[path = "🏷️product-identity-and-links/🦀️.rs"]
mod product_identity_and_links;
pub use product_identity_and_links::{AccessoryLink, CompositionLink, ExtensionBag, ManufacturerFile, ProductIdentity};

#[path = "🛡️limits-and-code-tables/🦀️.rs"]
mod limits_and_code_tables;
pub use limits_and_code_tables::{
    SecurityLimits, CONNECTION_TYPE_CODES, CONNECTION_TYPE_ROWS, FILTER_CLASS_CODES, FILTER_CLASS_ROWS, PRESSURE_CLASS_CODES, PRESSURE_CLASS_ROWS, SHEET_NUMERIC_BOUNDS_16_PRESSURE_DROP_PA, SHEET_NUMERIC_BOUNDS_AIRFLOW,
    SHEET_NUMERIC_BOUNDS_DN,
    TYPE_CODE_CODES,
};

#[path = "🗂️sheet-registry/🦀️.rs"]
mod sheet_registry;
pub use sheet_registry::{Domain, EditionId, SchemaStatus, SheetEntry, SheetId, PART_18_PROJECT, PART_37_DRAFT, SHEET_ENTRIES};

#[path = "🧾️record-families/🦀️.rs"]
mod record_families;
pub use record_families::{BuildingSystemNumber, RecordFamilyId};

#[path = "🧮️sheet-attributes/🦀️.rs"]
mod sheet_attributes;
pub use sheet_attributes::{
    attributes_from_records, sheet_attribute_field, sheet_attribute_object, sheet_attribute_real, sheet_attribute_u16, GenericAttribute, GenericAttributes, HeatGeneratorAttributes, NativeRecord, PumpHeatingAttributes, RadiatorAttributes,
    SheetAttributes, ValveHeatingAttributes,
};

#[path = "📚️catalog-model/🦀️.rs"]
mod catalog_model;
pub use catalog_model::{addressable_id, map_id_refusal, record_700_projects_title, sync_identity_into_records, sync_titles_into_records, sync_typed_attributes_into_records, BoundingBox, CatalogIndex, CatalogIndexEntry, CatalogueProduct, CharacteristicCurve, Configuration, ConnectionPoint, CurvePoint, ManufacturerCatalog, ParametricGeometry};

#[path = "🩺️diagnostics-and-edition-profile/🦀️.rs"]
mod diagnostics_and_edition_profile;
pub use diagnostics_and_edition_profile::{Diagnostic, EditionProfileChoice, Severity};

#[path = "🧪️reference-fixture/🦀️.rs"]
mod reference_dataset;
pub use reference_dataset::{
    all_conforming_blatt_examples, conforming_radiator_dataset, conforming_pump_dataset, conforming_heat_generator_dataset, conforming_blatt_dataset, conforming_valve_dataset, nonconforming_radiator_dataset,
    nonconforming_pump_dataset, nonconforming_heat_generator_dataset, nonconforming_blatt_dataset, nonconforming_valve_dataset, reference_fixture, scaled_valve_dataset, ASSESSED_BLATT_SHEETS,
};

//#region 🍃️FacetLeaves
/// 🍃️ The five handcrafted leaves of the `snapshot` schema facet.
pub const SNAPSHOT_LEAVES: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves { rust: concat!(include_str!("🦀️.rs"), include_str!("0️⃣️stated-zeros/🦀️.rs"), include_str!("🔤️localized-text-and-units/🦀️.rs"), include_str!("🏷️product-identity-and-links/🦀️.rs"), include_str!("🛡️limits-and-code-tables/🦀️.rs"), include_str!("🗂️sheet-registry/🦀️.rs"), include_str!("🧾️record-families/🦀️.rs"), include_str!("🧮️sheet-attributes/🦀️.rs"), include_str!("📚️catalog-model/🦀️.rs"), include_str!("🩺️diagnostics-and-edition-profile/🦀️.rs"), include_str!("🧪️reference-fixture/🦀️.rs")), typescript: semio_s_artifact_norm_vdi3805_model_typescript::LEAF, graphql: semio_s_artifact_norm_vdi3805_model_graphql::LEAF, json_schema: semio_s_artifact_norm_vdi3805_model_json_schema::LEAF, proto: semio_s_artifact_norm_vdi3805_model_proto::LEAF };
//#endregion 🍃️FacetLeaves

use semio_s_plugin_norm_app_surface_live_core as app_surface;

/// 📥️ The file formats the vdi3805 inputs are imported from, each through a leaf of the norm exchange contract.
pub const VDI3805_IMPORT_STDIO_KINDS: &[&str] = &["stdio.csv", "stdio.json", "stdio.tsv", "stdio.xlsx"];

/// 📤️ The file formats the vdi3805 inputs and verification report are exported to.
pub const VDI3805_EXPORT_STDIO_KINDS: &[&str] = &["stdio.csv", "stdio.docx", "stdio.json", "stdio.pdf", "stdio.tsv", "stdio.xlsx"];

/// 🗿️ The computed-compliance artifact this standard publishes on its app's `report:out` port —
/// lifted out of the pre-migration manifest's inline `.artifact_kind(ArtifactKindSpec { .. })` so the
/// artifact node, not the app, owns its own kind declaration.
pub fn artifact_kind() -> semio_plugin::ArtifactKindSpec {
    semio_plugin::ArtifactKindSpec {
        export_stdio_kinds: VDI3805_EXPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect(),
        import_stdio_kinds: VDI3805_IMPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect(),
        ..app_surface::artifact_kind_spec("vdi3805", "VDI 3805", VDI3805_DOCUMENT_SCHEMA)
    }
}

/// 🪪️ This subset's canonical `(artifact_kind, standard, subset)` coordinate (ticket
/// 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §1) — lives at the ARTIFACT level, not
/// under the sibling `editor` module, so a viewer file can read it without ever importing through it.
pub const VDI3805_DIALECT: semio_plugin::app::Dialect = semio_plugin::app::Dialect { artifact_kind: "s.norm-product-data.vdi3805", standard: semio_plugin::app::StandardId("1"), subset: semio_plugin::app::SubsetId::ANY };

pub const VDI3805_DOCUMENT_SCHEMA: &str = "semio.norm.vdi3805/v1";

#[path = "../../🚪️io/🪶️sqlite/🦀️.rs"]
pub mod sqlite;

#[path = "../../🚪️io/🪞️records/🦀️.rs"]
mod records;
