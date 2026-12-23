//! 🧩️ The full `stdio.ifc` catalog: the ifc artifact declared with every IFC standard, the contribution the stdio hub selects for its full catalog.
#[cfg(test)]
#[path = "../🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/🧪️tests/native_host.rs"]
mod native_exchange_tests;
#[cfg(test)] use semio_framework_artifact_reference::{Dialect,StandardId,SubsetId};

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_plugin::{ArtifactKindSpec, MediaClass, MediaForm, MediaType, OsMediaCapability};


/// 📇️ The full-catalog contribution of the ifc artifact.
pub fn contribution() -> semio_s_artifact_stdio_contract::ArtifactContribution {
    semio_s_artifact_stdio_contract::ArtifactContribution { definition_constraint: None, identity: "ifc", schema: semio_s_artifact_stdio_ifc::ARTIFACT_DEFINITION_SCHEMA, definition: semio_s_artifact_stdio_ifc::definition, assembly, formats: semio_s_artifact_stdio_ifc::formats, native_codecs: semio_s_artifact_stdio_ifc::native_codecs }
}

//#region 🔖️ArtifactKind
/// 🗂️ This artifact's `ArtifactKindSpec`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn assembly() -> Result<semio_s_artifact_stdio_contract::ArtifactAssembly, semio_plugin::PluginAssemblyError> {
    let assembly = semio_s_artifact_stdio_contract::runtime_assembly("ifc", semio_s_artifact_stdio_ifc::definition()?, declaration)?;
    semio_os_kernel::io::io_mechanism::io_register(semio_s_artifact_stdio_ifc_4x3::native_exchange::io_entries()).map_err(|error| semio_plugin::PluginAssemblyError::new("ifc.exchange-registration", error.to_string()))?;
    semio_s_artifact_stdio_contract::register_io_entries("ifc", carrier_entries())?;
    Ok(assembly)
}

//#region 🚚️Carrier
/// 🚚️ An `.ifc` file declaring the IFC4 schema.
pub struct Ifc4Carrier;

impl semio_s_artifact_stdio_contract::carrier::CarrierCodec for Ifc4Carrier {
    type Snapshot = semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcSnapshot;
    const DIALECT: semio_framework_artifact_reference::Dialect = semio_s_artifact_stdio_contract::carrier::identify::IFC_4;
    const CARRIER: semio_framework_artifact_reference::Dialect = semio_os_kernel::io::io_schema::CARRIER_TEXT;
    const IMPORT_FIDELITY: semio_os_kernel::io::io_schema::IoFidelity = semio_os_kernel::io::io_schema::IoFidelity::Semantic;
    const EXPORT_FIDELITY: semio_os_kernel::io::io_schema::IoFidelity = semio_os_kernel::io::io_schema::IoFidelity::Exact;
    fn decode(bytes: &[u8]) -> Result<semio_s_artifact_stdio_contract::carrier::Carried<semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcSnapshot>, String> {
        semio_s_artifact_stdio_contract::carrier::bounded_nesting(bytes, b'\'', None, 256)?;
        let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
        let document = semio_s_artifact_stdio_ifc_4::standards::v4::subsets::any::io::decode_ifc4_document(bytes)?;
        let diagnostics = if text.contains("/*") { vec![semio_s_artifact_stdio_contract::carrier::loss("stdio.part21.comments", "comments are dropped")] } else { Vec::new() };
        Ok(semio_s_artifact_stdio_contract::carrier::Carried { value: semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::from_part21_document(semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::STDIO_IFC_DOCUMENT_SCHEMA, &document), diagnostics })
    }
    fn encode(snapshot: &semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcSnapshot) -> Result<semio_s_artifact_stdio_contract::carrier::Carried<Vec<u8>>, String> {
        semio_s_artifact_stdio_ifc_4::standards::v4::subsets::any::io::encode_ifc4_document(&semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::to_part21_document(snapshot)).map(semio_s_artifact_stdio_contract::carrier::Carried::clean)
    }
}

/// 🚚️ An `.ifc` file declaring the IFC4X3 schema.
pub struct Ifc4x3Carrier;

impl semio_s_artifact_stdio_contract::carrier::CarrierCodec for Ifc4x3Carrier {
    type Snapshot = semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcSnapshot;
    const DIALECT: semio_framework_artifact_reference::Dialect = semio_s_artifact_stdio_contract::carrier::identify::IFC_4X3;
    const CARRIER: semio_framework_artifact_reference::Dialect = semio_os_kernel::io::io_schema::CARRIER_TEXT;
    const IMPORT_FIDELITY: semio_os_kernel::io::io_schema::IoFidelity = semio_os_kernel::io::io_schema::IoFidelity::Semantic;
    const EXPORT_FIDELITY: semio_os_kernel::io::io_schema::IoFidelity = semio_os_kernel::io::io_schema::IoFidelity::Exact;
    fn decode(bytes: &[u8]) -> Result<semio_s_artifact_stdio_contract::carrier::Carried<semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcSnapshot>, String> {
        semio_s_artifact_stdio_contract::carrier::bounded_nesting(bytes, b'\'', None, 256)?;
        let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
        let snapshot = semio_s_artifact_stdio_ifc_4x3::io::parse_ifc4x3_step(text).map_err(|error| error.to_string())?;
        let diagnostics = if text.contains("/*") { vec![semio_s_artifact_stdio_contract::carrier::loss("stdio.part21.comments", "comments are dropped")] } else { Vec::new() };
        Ok(semio_s_artifact_stdio_contract::carrier::Carried { value: snapshot, diagnostics })
    }
    fn encode(snapshot: &semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcSnapshot) -> Result<semio_s_artifact_stdio_contract::carrier::Carried<Vec<u8>>, String> {
        semio_s_artifact_stdio_ifc_4x3::io::write_ifc4x3_step(snapshot).map(|text| semio_s_artifact_stdio_contract::carrier::Carried::clean(text.into_bytes())).map_err(|error| error.to_string())
    }
}

/// 🚚️ An `.ifc` file declaring the IFC2X3 schema.
pub struct Ifc2x3Carrier;

impl semio_s_artifact_stdio_contract::carrier::CarrierCodec for Ifc2x3Carrier {
    type Snapshot = semio_s_artifact_stdio_ifc_2x3_base_model::standards::v2x3::subsets::base::schema::snapshot::Ifc2x3Snapshot;
    const DIALECT: semio_framework_artifact_reference::Dialect = semio_s_artifact_stdio_contract::carrier::identify::IFC_2X3;
    const CARRIER: semio_framework_artifact_reference::Dialect = semio_os_kernel::io::io_schema::CARRIER_TEXT;
    const IMPORT_FIDELITY: semio_os_kernel::io::io_schema::IoFidelity = semio_os_kernel::io::io_schema::IoFidelity::Semantic;
    const EXPORT_FIDELITY: semio_os_kernel::io::io_schema::IoFidelity = semio_os_kernel::io::io_schema::IoFidelity::Exact;
    fn decode(bytes: &[u8]) -> Result<semio_s_artifact_stdio_contract::carrier::Carried<semio_s_artifact_stdio_ifc_2x3_base_model::standards::v2x3::subsets::base::schema::snapshot::Ifc2x3Snapshot>, String> {
        semio_s_artifact_stdio_contract::carrier::bounded_nesting(bytes, b'\'', None, 256)?;
        let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
        let snapshot = semio_s_artifact_stdio_ifc_2x3_base::standards::v2x3::subsets::base::io::decode_ifc2x3(bytes)?;
        let diagnostics = if text.contains("/*") { vec![semio_s_artifact_stdio_contract::carrier::loss("stdio.part21.comments", "comments are dropped")] } else { Vec::new() };
        Ok(semio_s_artifact_stdio_contract::carrier::Carried { value: snapshot, diagnostics })
    }
    fn encode(snapshot: &semio_s_artifact_stdio_ifc_2x3_base_model::standards::v2x3::subsets::base::schema::snapshot::Ifc2x3Snapshot) -> Result<semio_s_artifact_stdio_contract::carrier::Carried<Vec<u8>>, String> {
        semio_s_artifact_stdio_ifc_2x3_base::standards::v2x3::subsets::base::io::encode_ifc2x3(snapshot).map(semio_s_artifact_stdio_contract::carrier::Carried::clean)
    }
}

/// 🛤️ The edges between `.ifc` files and the three schema generations.
pub fn carrier_entries() -> &'static [semio_os_kernel::io::io_mechanism::IoEntry] {
    semio_s_artifact_stdio_contract::carrier_io_entries!(Ifc4Carrier, Ifc4x3Carrier, Ifc2x3Carrier)
}
//#endregion 🚚️Carrier

/// 🧾️ The runtime `ifc` declares for both standards (`4`, `2x3`, independently versioned ids): schemas, format, inference
/// descriptors, composers, document codecs, and the `2x3` model-view-definition validators (`cv20`, `sav`, `cobie`).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn declaration(definition: semio_plugin::ArtifactDefinition) -> Result<semio_plugin::ArtifactDeclaration, semio_plugin::ArtifactDefinitionError> {
    let builder = semio_plugin::ArtifactDeclaration::builder(definition)
        .schema(semio_s_artifact_stdio_ifc_4_descriptor::standards::v4::subsets::any::schema::descriptor::ifc_artifact_schema_descriptor())
        .schemas([semio_s_artifact_stdio_ifc_2x3_base_descriptor::standards::v2x3::subsets::base::schema::descriptor::ifc2x3_artifact_schema_descriptor()])
        .formats(semio_s_artifact_stdio_ifc::formats()?)
        .snapshot_inference::<semio_s_artifact_stdio_ifc_4_inferences::standards::v4::subsets::any::schema::inferences::IfcInference, _>(semio_s_artifact_stdio_ifc_4_inferences::standards::v4::subsets::any::schema::inferences::ifc_artifact_inference_descriptor()).snapshot_inference::<semio_s_artifact_stdio_ifc_2x3_base_inferences::standards::v2x3::subsets::base::schema::inferences::Ifc2x3Inference, _>(semio_s_artifact_stdio_ifc_2x3_base_inferences::standards::v2x3::subsets::base::schema::inferences::ifc2x3_artifact_inference_descriptor())
        .composers(semio_s_artifact_stdio_ifc_4::standards::v4::subsets::any::io::io_registry::entries())
        .composers(semio_s_artifact_stdio_ifc_4x3::io::entries())
        .composers(semio_s_artifact_stdio_ifc_4x3::native_exchange::entries())
        .composers(semio_s_artifact_stdio_ifc_4x3::native_exchange::domains::entries())
        .composers(semio_s_artifact_stdio_ifc_2x3_base::standards::v2x3::subsets::base::io::io_registry::entries())
        .composers(io_registry::mvd_entries())
        .document_codec_bare::<semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcSnapshot, semio_s_artifact_stdio_ifc_4_mutations::standards::v4::subsets::any::schema::mutations::IfcMutation>(semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::STDIO_IFC_DOCUMENT_SCHEMA, semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.ifc", standard: semio_framework_artifact_reference::StandardId("4"), subset: semio_framework_artifact_reference::SubsetId("*") })
        .document_codec_bare::<semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcSnapshot, semio_s_artifact_stdio_ifc_4_mutations::standards::v4::subsets::any::schema::mutations::IfcMutation>(semio_s_artifact_stdio_ifc_4x3::editor::IFC4X3_DOCUMENT_SCHEMA, semio_s_artifact_stdio_ifc_4x3::editor::IFC4X3_ANY_DIALECT)
        .document_codec_bare::<semio_s_artifact_stdio_ifc_2x3_base_model::standards::v2x3::subsets::base::schema::snapshot::Ifc2x3Snapshot, semio_s_artifact_stdio_ifc_2x3_base_mutations::standards::v2x3::subsets::base::schema::mutations::Ifc2x3Mutation>(semio_s_artifact_stdio_ifc_2x3_base_model::standards::v2x3::subsets::base::schema::snapshot::STDIO_IFC2X3_DOCUMENT_SCHEMA, semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.ifc", standard: semio_framework_artifact_reference::StandardId("2x3"), subset: semio_framework_artifact_reference::SubsetId("*") })
        .document_codec_bare::<semio_s_artifact_stdio_ifc_2x3_base_model::standards::v2x3::subsets::base::schema::snapshot::Ifc2x3Snapshot, semio_s_artifact_stdio_ifc_2x3_base_mutations::standards::v2x3::subsets::base::schema::mutations::Ifc2x3Mutation>(semio_s_artifact_stdio_ifc_2x3_base_model::standards::v2x3::subsets::base::schema::snapshot::STDIO_IFC2X3_DOCUMENT_SCHEMA, semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.ifc", standard: semio_framework_artifact_reference::StandardId("2x3"), subset: semio_framework_artifact_reference::SubsetId("cv20") })
        .document_codec_bare::<semio_s_artifact_stdio_ifc_2x3_base_model::standards::v2x3::subsets::base::schema::snapshot::Ifc2x3Snapshot, semio_s_artifact_stdio_ifc_2x3_base_mutations::standards::v2x3::subsets::base::schema::mutations::Ifc2x3Mutation>(semio_s_artifact_stdio_ifc_2x3_base_model::standards::v2x3::subsets::base::schema::snapshot::STDIO_IFC2X3_DOCUMENT_SCHEMA, semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.ifc", standard: semio_framework_artifact_reference::StandardId("2x3"), subset: semio_framework_artifact_reference::SubsetId("sav") })
        .document_codec_bare::<semio_s_artifact_stdio_ifc_2x3_base_model::standards::v2x3::subsets::base::schema::snapshot::Ifc2x3Snapshot, semio_s_artifact_stdio_ifc_2x3_base_mutations::standards::v2x3::subsets::base::schema::mutations::Ifc2x3Mutation>(semio_s_artifact_stdio_ifc_2x3_base_model::standards::v2x3::subsets::base::schema::snapshot::STDIO_IFC2X3_DOCUMENT_SCHEMA, semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.ifc", standard: semio_framework_artifact_reference::StandardId("2x3"), subset: semio_framework_artifact_reference::SubsetId("cobie") });
    let builder = semio_s_artifact_stdio_ifc_2x3_cv20::standards::v2x3::subsets::cv20::io::declare(builder);
    let builder = semio_s_artifact_stdio_ifc_2x3_sav::standards::v2x3::subsets::sav::io::declare(builder);
    semio_s_artifact_stdio_ifc_2x3_cobie::standards::v2x3::subsets::cobie::io::declare(builder).try_build()
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn artifact_kind() -> ArtifactKindSpec {
    ArtifactKindSpec {
        id: "s.stdio.ifc".into(),
        label: semio_ui_locale::LocalizedLabel::native("Ifc", "Ifc"),
        source_format: semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::STDIO_IFC_DOCUMENT_SCHEMA.into(),
        component_kind: "stdio".into(),
        dimension: "data".into(),
        media_capability: OsMediaCapability::MeshOnly,
        media_type: MediaType { class: MediaClass::Text, form: MediaForm::Document },
        schema: semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::STDIO_IFC_DOCUMENT_SCHEMA.into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: vec![],
        import_stdio_kinds: vec![],
    }
}
//#endregion 🔖️ArtifactKind
//#region 🚪️DerivedIoRegistry
pub mod io_registry {
    use semio_s_artifact_stdio_ifc_2x3_base::standards::v2x3::subsets::base::io::io_registry as v2x3;
    use semio_s_artifact_stdio_ifc_4::standards::v4::subsets::any::io::io_registry as v4;
    use semio_s_artifact_stdio_ifc_4x3::io as v4x3;
    use semio_s_artifact_stdio_ifc_4x3::native_exchange as exchange;
    use semio_s_artifact_stdio_ifc_2x3_cobie::standards::v2x3::subsets::cobie::io::Ifc2x3CobieComposer;
    use semio_s_artifact_stdio_ifc_2x3_cv20::standards::v2x3::subsets::cv20::io::Ifc2x3Cv20Composer;
    use semio_s_artifact_stdio_ifc_2x3_sav::standards::v2x3::subsets::sav::io::Ifc2x3SavComposer;
    use semio_plugin::composer_entry_of;
    use {semio_plugin::io::ComposeError,semio_plugin::io::ComposedArtifact,semio_plugin::io::ComposerEntry,semio_framework_artifact_reference::Dialect,semio_plugin::io::ErasedComposeSource};
    use std::sync::OnceLock;

    static ENTRIES: OnceLock<Vec<&'static ComposerEntry>> = OnceLock::new();
    static MVD: OnceLock<Vec<ComposerEntry>> = OnceLock::new();

    /// 🧩️ The composers of the three IFC2x3 model view definitions (`cv20`, `sav`, `cobie`), which extend the base
    /// subset and therefore register here, above it.
    // 🚫️async: E1 pure table accessor consumed by OnceLock::get_or_init's sync closure — see R9
    pub fn mvd_entries() -> &'static [ComposerEntry] {
        MVD.get_or_init(|| vec![composer_entry_of::<Ifc2x3Cv20Composer>(), composer_entry_of::<Ifc2x3SavComposer>(), composer_entry_of::<Ifc2x3CobieComposer>()]).as_slice()
    }

    // 🚫️async: E1 pure table accessor consumed by OnceLock::get_or_init's sync closure — see R9
    pub fn entries() -> &'static [&'static ComposerEntry] {
        ENTRIES.get_or_init(|| v4::entries().iter().chain(v4x3::entries().iter()).chain(exchange::entries().iter()).chain(exchange::domains::entries().iter()).chain(v2x3::entries().iter()).chain(mvd_entries().iter()).collect()).as_slice()
    }

    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub fn compose(target: Dialect, sources: &[ErasedComposeSource]) -> Result<ComposedArtifact, ComposeError> {
        let entry = entries().iter().find(|entry| entry.writes == target && sources.iter().all(|source| entry.reads.contains(&source.dialect))).ok_or_else(|| ComposeError { message: format!("IfcComposer: no entry writes {:?} from the supplied dialects", target), diagnostics: Vec::new() })?;
        ::semio_framework_async::poll::resolve_ready((entry.compose)(sources))
    }
}
//#endregion 🚪️DerivedIoRegistry






#[cfg(test)]
#[path = "../🧪️tests/🚚️carrier/🦀️.rs"]
mod carrier_laws;
