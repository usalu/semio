//! 🚪️ IO of `s.bim.model@1/*`: the native pack (binary) and DSL (text) carriers of snapshot, diff, mutations and inferences.
//! Foreign formats (IFC, glTF, SVG) arrive as `📤️export` / `📥️import` leaves of this tree; the semio hubs (`model`, `mesh`, `brep`, `table`) as `🔀️hubs`.





#[path = "📤️export/🦀️.rs"]
pub mod export;
#[path = "📥️import/🦀️.rs"]
pub mod import;
#[path = "📐️drawing/🦀️.rs"]
pub mod drawing;
#[path = "📄️natural-file/🦀️.rs"]
pub mod natural;

pub use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf;
pub use semio_s_artifact_bim_model_hubs as hubs;




//#region 🔖️Inference
/// 🔮️ Reads the inference of `model` from the shared session (the one path every consumer takes), so an export after an edit recomputes only what the edit touched; a fault of the run is a refusal of `leaf`.
pub fn with_inferred<R>(leaf: &str, model: &semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot, read: impl FnOnce(&semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference) -> R) -> Result<R, semio_framework::io_schema::IoError> {
    use semio_framework_value::{ValueError, ValueRefusalKind};
    semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::try_with_inference(None, model, read).map_err(|error| semio_framework::io_schema::IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, format!("{leaf}: {error}"))))
}
//#endregion 🔖️Inference

//#region 🔖️IoDeclaration
/// 🚪️ The subset's io surface: every foreign-dialect hop, one `serializer_entry` / `deserializer_entry` per leaf.
pub fn io() -> semio_plugin::app::declarations::IoDeclaration {
    use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::{BIM_MODEL_DIALECT, BIM_MODEL_DOCUMENT_SCHEMA};
    use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, IoEntry};
    use semio_plugin::app::declarations::{IoDeclaration, LanguagePair, NativeCodecs};
    use std::sync::OnceLock;

    fn entries() -> &'static [IoEntry] {
        static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
        ENTRIES
            .get_or_init(|| {
                let mut rows = vec![
                    serializer_entry::<ModelSnapshot, semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::serializer::ModelIntoIfc2x3>(BIM_MODEL_DIALECT),
                    serializer_entry::<ModelSnapshot, semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::ifc4::serializer::ModelIntoIfc4>(BIM_MODEL_DIALECT),
                    serializer_entry::<ModelSnapshot, semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::io::export::gltf::serializer::ModelIntoGlb>(BIM_MODEL_DIALECT),
                    serializer_entry::<ModelSnapshot, semio_s_artifact_bim_model_svg::standards::v1::subsets::any::io::export::svg::serializer::ModelIntoSvg>(BIM_MODEL_DIALECT),
                    serializer_entry::<ModelSnapshot, export::csv::serializer::ModelIntoCsv>(BIM_MODEL_DIALECT),
                    serializer_entry::<ModelSnapshot, export::json_model::ModelIntoJson>(BIM_MODEL_DIALECT),
                    serializer_entry::<ModelSnapshot, export::xlsx::ModelIntoXlsx>(BIM_MODEL_DIALECT),
                    serializer_entry::<ModelSnapshot, export::dxf::ModelIntoDxf>(BIM_MODEL_DIALECT),
                    serializer_entry::<ModelSnapshot, export::dwg::ModelIntoDwg>(BIM_MODEL_DIALECT),
                    serializer_entry::<ModelSnapshot, semio_s_artifact_bim_model_sheets::standards::v1::subsets::any::io::export::sheets::serializer::ModelIntoSheetsPdf>(BIM_MODEL_DIALECT),
                    serializer_entry::<ModelSnapshot, semio_s_artifact_bim_model_gbxml::standards::v1::subsets::any::io::export::gbxml::serializer::ModelIntoGbxml>(BIM_MODEL_DIALECT),
                    serializer_entry::<ModelSnapshot, semio_s_artifact_bim_model_tests_5::standards::v1::subsets::any::io::export::energy::serializer::ModelIntoEnergy>(BIM_MODEL_DIALECT),
                    serializer_entry::<ModelSnapshot, bcf::serializer::ModelIntoBcf>(BIM_MODEL_DIALECT),
                    deserializer_entry::<ModelSnapshot, semio_s_artifact_bim_model_ifc_2::standards::v1::subsets::any::io::import::ifc::deserializer_ifc2x3::Ifc2x3IntoModel>(BIM_MODEL_DIALECT),
                    deserializer_entry::<ModelSnapshot, semio_s_artifact_bim_model_ifc_2::standards::v1::subsets::any::io::import::ifc::deserializer_ifc4::Ifc4IntoModel>(BIM_MODEL_DIALECT),
                    deserializer_entry::<ModelSnapshot, bcf::deserializer::BcfIntoModel>(BIM_MODEL_DIALECT),
                    deserializer_entry::<ModelSnapshot, import::json_model::JsonIntoModel>(BIM_MODEL_DIALECT),
                ];
                rows.extend(hubs::entries(BIM_MODEL_DIALECT));
                rows
            })
            .as_slice()
    }

    IoDeclaration {
        native: NativeCodecs {
            snapshot: LanguagePair { text: None, binary: None },
            diff: LanguagePair { text: None, binary: None },
            mutations: LanguagePair { text: None, binary: None },
            inferences: None,
            codec: store::bare_artifact_codec::<ModelSnapshot, ModelMutation>(BIM_MODEL_DOCUMENT_SCHEMA.to_string()),
        },
        entries: entries(),
    }
}
//#endregion 🔖️IoDeclaration

#[cfg(test)]
#[path = "🧪️tests/🧩️formats/🦀️.rs"]
mod format_tests;
