//! 🚪️ IO s.mathematical.equation (1/✳️any) — `io() -> IoDeclaration` (design.md §2/§3): native
//! codec plus every foreign hop, aggregated from the typed `Serializer<EquationSnapshot>`/
//! `Deserializer<EquationSnapshot>` leaves under `📥️import/🧩️deserializers`/
//! `📤️export/🧵️serializers`. Replaces the old hand-rolled `ArtifactComposition`/`ComposerEntry`
//! dispatch chain (`derived_composition`/`io_registry`) outright — all io now goes exclusively
//! through the `io_mechanism` registry (design.md rule 3). Those old modules used a non-canonical,
//! under-qualified `Dialect { artifact_kind: "s.mathematical", ... }` (missing the `.equation`
//! artifact segment design.md §1's `s.<plugin>.<artifact>` grammar requires) — deleted along with
//! them; `EQUATION_DIALECT` (`s.mathematical.equation`, defined on the artifact root) is
//! the only coordinate this file uses now.
//!
//! This root owns four native-codec facets, relocated here verbatim from `🧬️schema/` (design.md §1
//! CORRECTION): `📸️snapshot/📝️text` + `📸️snapshot/💾️binary` (the real `ArtifactDsl`/`ArtifactPack`
//! impls for `EquationSnapshot`), `🔺️diff/📝️text` + `🔺️diff/💾️binary`, `🧬️mutations/📝️text` +
//! `🧬️mutations/💾️binary` (the real `OpText`/`OpBinary` impls for `EquationMutation`), and
//! `💡️inferences/📝️text` + `💡️inferences/💾️binary` (declaration-only — inference values are
//! computed, never authored). `NativeCodecs.{snapshot,diff,mutations,inferences}: LanguagePair {
//! text: None, binary: None }` below leaves their `dsl::LanguageSpec` registration deferred — a
//! real, supported shape per that type's own doc, matching `🎬️sequence`'s and the stdio pilot's
//! identical documented deviation; the underlying codec impls these would point at are unchanged
//! and independently tested either way.

#[path = "🧿️hubs/🦀️.rs"]
pub mod hubs;
pub(crate) use hubs::{invalid_payload, io_warning, pack_decode_refusal};

//#region 🔖️IoDeclaration
pub fn io() -> semio_plugin::app::declarations::IoDeclaration {
    use crate::standards::v1::subsets::any::io::export::serializers::artifacts as export;
    use crate::standards::v1::subsets::any::io::import::deserializers::artifacts as import;
    use crate::{EquationMutation, EquationSnapshot, EQUATION_DIALECT, MATH_DOCUMENT_SCHEMA};
    use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, IoEntry};
    use semio_plugin::app::declarations::{IoDeclaration, LanguagePair, NativeCodecs};
    use std::sync::OnceLock;

    fn entries() -> &'static [IoEntry] {
        static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
        ENTRIES
            .get_or_init(|| {
                vec![
                    serializer_entry::<EquationSnapshot, export::csv::v_rfc4180::any::EquationIntoCsv>(EQUATION_DIALECT),
                    deserializer_entry::<EquationSnapshot, import::csv::v_rfc4180::any::CsvIntoEquation>(EQUATION_DIALECT),
                    serializer_entry::<EquationSnapshot, export::md::v_commonmark::any::EquationIntoMd>(EQUATION_DIALECT),
                    deserializer_entry::<EquationSnapshot, import::md::v_commonmark::any::MdIntoEquation>(EQUATION_DIALECT),
                    serializer_entry::<EquationSnapshot, export::json::v_rfc8259::any::EquationIntoJson>(EQUATION_DIALECT),
                    deserializer_entry::<EquationSnapshot, import::json::v_rfc8259::any::JsonIntoEquation>(EQUATION_DIALECT),
                    serializer_entry::<EquationSnapshot, export::txt::v_utf_8::any::EquationIntoTxt>(EQUATION_DIALECT),
                    deserializer_entry::<EquationSnapshot, import::txt::v_utf_8::any::TxtIntoEquation>(EQUATION_DIALECT),
                    serializer_entry::<EquationSnapshot, export::docx::v_ecma_376::any::EquationIntoDocx>(EQUATION_DIALECT),
                    deserializer_entry::<EquationSnapshot, import::docx::v_ecma_376::any::DocxIntoEquation>(EQUATION_DIALECT),
                    serializer_entry::<EquationSnapshot, export::html::v5::any::EquationIntoHtml>(EQUATION_DIALECT),
                    deserializer_entry::<EquationSnapshot, import::html::v5::any::HtmlIntoEquation>(EQUATION_DIALECT),
                    serializer_entry::<EquationSnapshot, export::xml::v1_0::any::EquationIntoXml>(EQUATION_DIALECT),
                    deserializer_entry::<EquationSnapshot, import::xml::v1_0::any::XmlIntoEquation>(EQUATION_DIALECT),
                    serializer_entry::<EquationSnapshot, export::pdf::v1_7::any::EquationIntoPdf>(EQUATION_DIALECT),
                    serializer_entry::<EquationSnapshot, export::svg::v1_1::any::EquationIntoSvg>(EQUATION_DIALECT),
                    serializer_entry::<EquationSnapshot, export::png::v1_2::any::EquationIntoPng>(EQUATION_DIALECT),
                    serializer_entry::<EquationSnapshot, export::semio::v1::document::EquationIntoDocument>(EQUATION_DIALECT),
                    serializer_entry::<EquationSnapshot, export::semio::v1::text::EquationIntoText>(EQUATION_DIALECT),
                    deserializer_entry::<EquationSnapshot, import::semio::v1::text::TextIntoEquation>(EQUATION_DIALECT),
                    serializer_entry::<EquationSnapshot, export::semio::v1::value::EquationIntoValue>(EQUATION_DIALECT),
                    deserializer_entry::<EquationSnapshot, import::semio::v1::value::ValueIntoEquation>(EQUATION_DIALECT),
                ]
            })
            .as_slice()
    }

    IoDeclaration {
        native: NativeCodecs {
            snapshot: LanguagePair { text: None, binary: None },
            diff: LanguagePair { text: None, binary: None },
            mutations: LanguagePair { text: None, binary: None },
            inferences: None,
            codec: store::bare_artifact_codec::<EquationSnapshot, EquationMutation>(MATH_DOCUMENT_SCHEMA.to_string()),
        },
        entries: entries(),
    }
}
//#endregion 🔖️IoDeclaration

#[path = "💾️binary/🦀️.rs"]
pub mod binary;

#[path = "📝️text/🦀️.rs"]
pub mod text;


