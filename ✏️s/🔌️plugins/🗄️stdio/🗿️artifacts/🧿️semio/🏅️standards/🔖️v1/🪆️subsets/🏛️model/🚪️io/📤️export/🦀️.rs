//! 📤️ The `model` subset's export conversions: the serializer leaves that carry `s.stdio.semio` `model` documents out of bcf, ifc, and the
//! `CONVERSION` that registers and declares their composer rows.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as store;

    #[path = "."]
    pub mod serializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod ifc {
                #[path = "."]
                pub mod v4 {
                    #[path = "."]
                    pub mod any {
                        #[path = "🧵️serializers/🗿️artifacts/🏗️ifc/🔖️4/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod bcf {
                #[path = "."]
                pub mod v2_1 {
                    #[path = "."]
                    pub mod any {
                        #[path = "🧵️serializers/🗿️artifacts/💬️bcf/🔖️2.1/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }

use semio_s_artifact_stdio_semio_base::SemioConversion;
use semio_plugin::{serializer_entry_of, io::{register_composer_entries, ComposerEntry}, app::{ArtifactDeclarationBuilder, DeclarationReady}};

/// 🧾️ This direction's composer rows, built once.
pub fn entries() -> &'static [ComposerEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<ComposerEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| vec![serializer_entry_of::<serializers::artifacts::ifc::v4::any::SemioModelToIfc>(), serializer_entry_of::<serializers::artifacts::bcf::v2_1::any::SemioModelToBcf>()]).as_slice()
}

/// 🔌️ Registers and declares this direction's composer rows; consumers name it in `register` / `declaration`.
pub const CONVERSION: SemioConversion = SemioConversion { declare, register };

fn declare(builder: ArtifactDeclarationBuilder<DeclarationReady>) -> ArtifactDeclarationBuilder<DeclarationReady> {
    static COMPOSERS: std::sync::OnceLock<Vec<ComposerEntry>> = std::sync::OnceLock::new();
    builder.composers(semio_s_artifact_stdio_semio_base::semio_written(entries(), &COMPOSERS))
}

fn register() {
    register_composer_entries(entries()).expect("static Stdio registration must be available and conflict-free");
}

//#region 🔀️Bytes
/// 📄️ The file bytes of `model` in `format`, with what the format could not hold.
pub fn encode_model(model: &semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot, format: semio_s_artifact_stdio_semio_model::io::SemioModelFormat) -> Result<semio_framework_diagnostic::notice::Noticed<Vec<u8>>, String> {
    use crate::serializers::artifacts::{bcf::v2_1::any::SemioModelToBcf, ifc::v4::any::SemioModelToIfc};
    use semio_framework_async::poll::resolve_ready;
    use semio_framework_diagnostic::notice::{Notice, Noticed};
    use semio_plugin::ArtifactSerializer;
    use semio_s_artifact_stdio_semio_model::{io::SemioModelFormat, schema::snapshot::{ElementClass, GeometryRef, RelationKind}};
    let dropped = |count: usize, code: &str, en: &str, de: &str| (count > 0).then(|| Notice::new(code, &[("count", count.to_string())], format!("{count} {en}"), format!("{count} {de}")));
    let (bytes, notices) = match format {
        SemioModelFormat::Ifc => {
            let snapshot = resolve_ready(SemioModelToIfc::serialize(model)).map_err(|error| error.to_string())?;
            let geometry = model.elements.iter().filter(|element| !matches!(element.geometry, GeometryRef::None)).count();
            let relations = model.relations.iter().filter(|relation| !matches!(relation.kind, RelationKind::Aggregates | RelationKind::ContainedIn)).count();
            let scaled = model.elements.iter().filter(|element| [element.placement.scale.x, element.placement.scale.y, element.placement.scale.z] != [1.0; 3]).count();
            (
                semio_s_artifact_stdio_contract::part21::write_part21(&semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::to_part21_document(&snapshot)).into_bytes(),
                [
                    dropped(geometry, "stdio.semio_model.ifc.geometry-dropped", "element geometry references are not written to IFC", "Geometrieverweise von Bauteilen werden nicht nach IFC geschrieben"),
                    dropped(relations, "stdio.semio_model.ifc.relations-dropped", "relations have no IFC counterpart here and are not written", "Beziehungen haben hier keine IFC-Entsprechung und werden nicht geschrieben"),
                    dropped(scaled, "stdio.semio_model.ifc.scale-dropped", "element scales are not written to IFC", "Bauteilskalierungen werden nicht nach IFC geschrieben"),
                ],
            )
        }
        SemioModelFormat::Bcf => {
            let elements = model.elements.iter().filter(|element| !matches!(&element.class, ElementClass::Other { name } if name == "BcfTopic")).count();
            (
                semio_s_artifact_stdio_bcf::standards::v2_1::subsets::any::io::encode_bcf(&resolve_ready(SemioModelToBcf::serialize(model)).map_err(|error| error.to_string())?)?,
                [
                    dropped(model.spatial.len(), "stdio.semio_model.bcf.spatial-dropped", "spatial nodes are not written to BCF, which only holds topics", "Raumknoten werden nicht nach BCF geschrieben, das nur Themen enthält"),
                    dropped(elements, "stdio.semio_model.bcf.elements-dropped", "elements that are not BCF topics are not written", "Bauteile, die keine BCF-Themen sind, werden nicht geschrieben"),
                    None,
                ],
            )
        }
    };
    Ok(Noticed { value: bytes, notices: notices.into_iter().flatten().collect() })
}
//#endregion 🔀️Bytes

#[cfg(test)]
#[path = "🧪️tests/🔀️bytes/🦀️.rs"]
mod byte_tests;
