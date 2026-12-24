//! 🚪️ IO s.wfc.grid2d (1/✳️any) — `io() -> IoDeclaration`: the native codec plus every foreign hop,
//! aggregated from the typed `Serializer<Grid2dSnapshot>`/`Deserializer<Grid2dSnapshot>` leaves
//! under `📥️import/🧩️deserializers` / `📤️export/🧵️serializers`. All io goes exclusively through the
//! `io_mechanism` registry — the retired `ArtifactComposition`/`ComposerEntry` chain is never used. json and txt carry the whole
//! problem both ways; svg, png, pdf, dxf and dwg write the grid's picture and are never read back.

pub fn import_stdio_kinds() -> &'static [&'static str] {
    crate::schema::snapshot::WFC_GRID2D_IMPORT_STDIO_KINDS
}
pub fn export_stdio_kinds() -> &'static [&'static str] {
    crate::schema::snapshot::WFC_GRID2D_EXPORT_STDIO_KINDS
}

//#region 🔖️IoDeclaration
pub fn io() -> semio_plugin::app::declarations::IoDeclaration {
    use crate::standards::v1::subsets::any::io::export::serializers::artifacts as export;
    use crate::standards::v1::subsets::any::io::import::deserializers::artifacts as import;
    use crate::{Grid2dMutation, Grid2dSnapshot, WFC_GRID2D_DIALECT, WFC_GRID2D_DOCUMENT_SCHEMA};
    use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, IoEntry};
    use semio_plugin::app::declarations::{IoDeclaration, LanguagePair, NativeCodecs};
    use std::sync::OnceLock;

    /// 🗣️ The five `dsl::LanguageSpec`s this subset declares, built once and leaked because
    /// `dsl::passthrough_hooks` is not `const fn`. Indices: 0=document 1=op 2=diff 3=pack 4=spr.
    fn languages() -> &'static [semio_framework_dsl::LanguageSpec; 5] {
        #[cfg(test)] use crate::standards::v1::subsets::any::schema::{mutations, snapshot};
        static LANGUAGES: OnceLock<[semio_framework_dsl::LanguageSpec; 5]> = OnceLock::new();
        LANGUAGES.get_or_init(|| {
            [
                semio_framework_dsl::LanguageSpec {
                    id: "wfc.grid2d",
                    extension: Some("wfcgrid2d"),
                    role: semio_framework_dsl::LanguageRole::Document,
                    grammar: Some(text::snapshot::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(text::snapshot::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("wfc.grid2d"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "wfc.grid2d.op",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Ops,
                    grammar: Some(text::mutations::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(text::mutations::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(binary::mutations::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(binary::mutations::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("wfc.grid2d.op"),
                },
                semio_framework_dsl::LanguageSpec { id: "wfc.grid2d.diff", extension: None, role: semio_framework_dsl::LanguageRole::Diff, grammar: None, grammar_path: None, protocol: None, protocol_path: None, hooks: semio_framework_dsl::passthrough_hooks("wfc.grid2d.diff") },
                semio_framework_dsl::LanguageSpec {
                    id: "wfc.grid2d.pack",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Pack,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("wfc.grid2d.pack"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "wfc.grid2d.spr",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Spr,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(binary::mutations::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(binary::mutations::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("wfc.grid2d.spr"),
                },
            ]
        })
    }

    fn entries() -> &'static [IoEntry] {
        static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
        ENTRIES
            .get_or_init(|| {
                let mut rows = vec![
                    serializer_entry::<Grid2dSnapshot, export::json::v_rfc8259::any::Grid2dIntoJson>(WFC_GRID2D_DIALECT),
                    deserializer_entry::<Grid2dSnapshot, import::json::v_rfc8259::any::JsonIntoGrid2d>(WFC_GRID2D_DIALECT),
                    serializer_entry::<Grid2dSnapshot, export::txt::v_utf_8::any::Grid2dIntoTxt>(WFC_GRID2D_DIALECT),
                    deserializer_entry::<Grid2dSnapshot, import::txt::v_utf_8::any::TxtIntoGrid2d>(WFC_GRID2D_DIALECT),
                    serializer_entry::<Grid2dSnapshot, export::svg::v_1_1::any::Grid2dIntoSvg>(WFC_GRID2D_DIALECT),
                    serializer_entry::<Grid2dSnapshot, export::png::v_1_2::any::Grid2dIntoPng>(WFC_GRID2D_DIALECT),
                    serializer_entry::<Grid2dSnapshot, export::pdf::v_1_4::any::Grid2dIntoPdf>(WFC_GRID2D_DIALECT),
                    serializer_entry::<Grid2dSnapshot, export::dxf::v_r12::any::Grid2dIntoDxf>(WFC_GRID2D_DIALECT),
                    serializer_entry::<Grid2dSnapshot, export::dwg::v_ac1024::any::Grid2dIntoDwg>(WFC_GRID2D_DIALECT),
                ];
                rows.extend(hubs::entries());
                rows
            })
            .as_slice()
    }

    let langs = languages();
    IoDeclaration {
        native: NativeCodecs {
            snapshot: LanguagePair { text: Some(&langs[0]), binary: Some(&langs[3]) },
            diff: LanguagePair { text: Some(&langs[2]), binary: None },
            mutations: LanguagePair { text: Some(&langs[1]), binary: Some(&langs[4]) },
            inferences: None,
            codec: store::bare_artifact_codec::<Grid2dSnapshot, Grid2dMutation>(WFC_GRID2D_DOCUMENT_SCHEMA.to_string()),
        },
        entries: entries(),
    }
}
//#endregion 🔖️IoDeclaration

#[path = "🌉️hubs/🦀️.rs"]
pub mod hubs;

#[path = "💾️binary/🦀️.rs"]
pub mod binary;

#[path = "📝️text/🦀️.rs"]
pub mod text;

#[path = "🖼️picture/🦀️.rs"]
pub mod picture;

#[path = "🔀️exchange/🦀️.rs"]
pub mod exchange;
