//! 🚪️ IO `s.wfc.wfc2d` (1/✳️any) — `io() -> IoDeclaration`: the native codec and the foreign leaves.
//!
//! This root owns three native-codec facets, each in its own child directory: `📸️snapshot/📝️text` +
//! `📸️snapshot/💾️binary` (the real `ArtifactDsl`/`ArtifactPack` impls for `Wfc2dSnapshot`),
//! `🧬️mutations/📝️text` + `🧬️mutations/💾️binary` (the real `OpText`/`OpBinary` impls for
//! `Wfc2dMutation`), and `🔺️diff/📝️text` + `🔺️diff/💾️binary` (grammar/protocol spec assets only —
//! the diff never rides its own envelope; its algebra lives in `🧬️schema/🔺️diff/🦀️.rs`).
//!
//! Foreign formats cross through the leaves under `📥️import/🧩️deserializers` / `📤️export/🧵️serializers`: json and txt carry the
//! whole problem both ways; svg, png, pdf, dxf and dwg write the board's picture and are never read back.

pub fn import_stdio_kinds() -> &'static [&'static str] {
    crate::schema::snapshot::WFC_2D_IMPORT_STDIO_KINDS
}
pub fn export_stdio_kinds() -> &'static [&'static str] {
    crate::schema::snapshot::WFC_2D_EXPORT_STDIO_KINDS
}

//#region 🔖️IoDeclaration
pub fn io() -> semio_plugin::app::declarations::IoDeclaration {
    use crate::{Wfc2dMutation, Wfc2dSnapshot, WFC_2D_DIALECT, WFC_2D_DOCUMENT_SCHEMA};
    use export::serializers::artifacts as out;
    use import::deserializers::artifacts as into;
    use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, IoEntry};
    use semio_plugin::app::declarations::{IoDeclaration, LanguagePair, NativeCodecs};
    use std::sync::OnceLock;

    /// 🗣️ The five hand-authored `dsl::LanguageSpec`s this subset carries — `OnceLock` because
    /// `dsl::passthrough_hooks` is not `const fn`. Indices: 0=document 1=op 2=diff 3=pack 4=spr.
    fn languages() -> &'static [semio_framework_dsl::LanguageSpec; 5] {
        static LANGUAGES: OnceLock<[semio_framework_dsl::LanguageSpec; 5]> = OnceLock::new();
        LANGUAGES.get_or_init(|| {
            [
                semio_framework_dsl::LanguageSpec {
                    id: "wfc.wfc2d",
                    extension: Some("wfc2d"),
                    role: semio_framework_dsl::LanguageRole::Document,
                    grammar: Some(text::snapshot::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(text::snapshot::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("wfc.wfc2d"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "wfc.wfc2d.op",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Ops,
                    grammar: Some(text::mutations::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(text::mutations::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(binary::mutations::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(binary::mutations::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("wfc.wfc2d.op"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "wfc.wfc2d.diff",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Diff,
                    grammar: Some(text::diff::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(text::diff::COMPONENT_GRAMMAR_PATH),
                    protocol: None,
                    protocol_path: None,
                    hooks: semio_framework_dsl::passthrough_hooks("wfc.wfc2d.diff"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "wfc.wfc2d.pack",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Pack,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("wfc.wfc2d.pack"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "wfc.wfc2d.spr",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Spr,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(binary::mutations::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(binary::mutations::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("wfc.wfc2d.spr"),
                },
            ]
        })
    }

    fn entries() -> &'static [IoEntry] {
        static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
        ENTRIES
            .get_or_init(|| {
                vec![
                    serializer_entry::<Wfc2dSnapshot, out::json::v_rfc8259::any::Wfc2dIntoJson>(WFC_2D_DIALECT),
                    deserializer_entry::<Wfc2dSnapshot, into::json::v_rfc8259::any::JsonIntoWfc2d>(WFC_2D_DIALECT),
                    serializer_entry::<Wfc2dSnapshot, out::txt::v_utf_8::any::Wfc2dIntoTxt>(WFC_2D_DIALECT),
                    deserializer_entry::<Wfc2dSnapshot, into::txt::v_utf_8::any::TxtIntoWfc2d>(WFC_2D_DIALECT),
                    serializer_entry::<Wfc2dSnapshot, out::svg::v_1_1::any::Wfc2dIntoSvg>(WFC_2D_DIALECT),
                    serializer_entry::<Wfc2dSnapshot, out::png::v_1_2::any::Wfc2dIntoPng>(WFC_2D_DIALECT),
                    serializer_entry::<Wfc2dSnapshot, out::pdf::v_1_4::any::Wfc2dIntoPdf>(WFC_2D_DIALECT),
                    serializer_entry::<Wfc2dSnapshot, out::dxf::v_r12::any::Wfc2dIntoDxf>(WFC_2D_DIALECT),
                    serializer_entry::<Wfc2dSnapshot, out::dwg::v_ac1024::any::Wfc2dIntoDwg>(WFC_2D_DIALECT),
                ]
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
            codec: store::bare_artifact_codec::<Wfc2dSnapshot, Wfc2dMutation>(WFC_2D_DOCUMENT_SCHEMA.to_string()),
        },
        entries: entries(),
    }
}
//#endregion 🔖️IoDeclaration

#[path = "🖼️picture/🦀️.rs"]
pub mod picture;

#[path = "🔀️exchange/🦀️.rs"]
pub mod exchange;

#[path = "."]
pub mod export {
    #[path = "."]
    pub mod serializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod json {
                #[path = "."]
                pub mod v_rfc8259 {
                    #[path = "📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
            #[path = "."]
            pub mod txt {
                #[path = "."]
                pub mod v_utf_8 {
                    #[path = "📤️export/🧵️serializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
            #[path = "."]
            pub mod svg {
                #[path = "."]
                pub mod v_1_1 {
                    #[path = "📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
            #[path = "."]
            pub mod png {
                #[path = "."]
                pub mod v_1_2 {
                    #[path = "📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
            #[path = "."]
            pub mod pdf {
                #[path = "."]
                pub mod v_1_4 {
                    #[path = "📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
            #[path = "."]
            pub mod dxf {
                #[path = "."]
                pub mod v_r12 {
                    #[path = "📤️export/🧵️serializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
            #[path = "."]
            pub mod dwg {
                #[path = "."]
                pub mod v_ac1024 {
                    #[path = "📤️export/🧵️serializers/🗿️artifacts/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
        }
    }
}

#[path = "."]
pub mod import {
    #[path = "."]
    pub mod deserializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod json {
                #[path = "."]
                pub mod v_rfc8259 {
                    #[path = "📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
            #[path = "."]
            pub mod txt {
                #[path = "."]
                pub mod v_utf_8 {
                    #[path = "📥️import/🧩️deserializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

pub mod binary {
    pub use semio_s_artifact_wfc_2d_inferences::standards::v1::subsets::any::io::binary::*;
    pub use semio_s_artifact_wfc_2d_diff::standards::v1::subsets::any::io::binary::diff;
}

#[path = "📝️text/🦀️.rs"]
pub mod text;


