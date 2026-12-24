//! 🚪️ IO s.sequence (1/✳️any) — `io() -> IoDeclaration` (design.md §2/§3): the native codec plus
//! every foreign hop, aggregated from the typed `Serializer<SequenceSnapshot>`/
//! `Deserializer<SequenceSnapshot>` leaves under `📥️import/🧩️deserializers`/`📤️export/🧵️serializers`.
//! Replaces the old hand-rolled `ArtifactComposition`/`ComposerEntry` dispatch chain outright — all
//! io now goes exclusively through the `io_mechanism` registry (design.md rule 3).
//!
//! This root owns four native-codec facets, each relocated here verbatim from `🧬️schema/` (design.md
//! §1 CORRECTION): `📸️snapshot/📝️text` + `📸️snapshot/💾️binary` (the real `ArtifactDsl`/`ArtifactPack`
//! impls for `SequenceSnapshot`), `🔺️diff/📝️text` + `🔺️diff/💾️binary`, `🧬️mutations/📝️text` +
//! `🧬️mutations/💾️binary` (the real `OpText`/`OpBinary` impls for `SequenceMutation`), and
//! `💡️inferences/📝️text` + `💡️inferences/💾️binary` (declaration-only — inference values are computed,
//! never authored). `NativeCodecs.{snapshot,diff,mutations,inferences}: LanguagePair { text: None,
//! binary: None }` below leaves their `dsl::LanguageSpec` registration deferred — a real, supported
//! shape per that type's own doc, matching the stdio pilot's identical documented deviation; the
//! underlying codec impls these would point at are unchanged and independently tested either way.

//#region 🔖️IoDeclaration
pub fn io() -> semio_plugin::app::declarations::IoDeclaration {
    use crate::standards::v1::subsets::any::io::export::serializers::artifacts as export;
    use crate::standards::v1::subsets::any::io::import::deserializers::artifacts as import;
    use crate::{SequenceMutation, SequenceSnapshot, SEQUENCE_DIALECT, SEQUENCE_DOCUMENT_SCHEMA};
    use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, IoEntry};
    use semio_plugin::app::declarations::{IoDeclaration, LanguagePair, NativeCodecs};
    use std::sync::OnceLock;

    fn entries() -> &'static [IoEntry] {
        static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
        ENTRIES
            .get_or_init(|| {
                vec![
                    serializer_entry::<SequenceSnapshot, export::csv::v_rfc4180::any::SequenceIntoCsv>(SEQUENCE_DIALECT),
                    deserializer_entry::<SequenceSnapshot, import::csv::v_rfc4180::any::CsvIntoSequence>(SEQUENCE_DIALECT),
                    serializer_entry::<SequenceSnapshot, export::md::v_commonmark::any::SequenceIntoMd>(SEQUENCE_DIALECT),
                    deserializer_entry::<SequenceSnapshot, import::md::v_commonmark::any::MdIntoSequence>(SEQUENCE_DIALECT),
                    serializer_entry::<SequenceSnapshot, export::json::v_rfc8259::any::SequenceIntoJson>(SEQUENCE_DIALECT),
                    deserializer_entry::<SequenceSnapshot, import::json::v_rfc8259::any::JsonIntoSequence>(SEQUENCE_DIALECT),
                    serializer_entry::<SequenceSnapshot, export::txt::v_utf_8::any::SequenceIntoTxt>(SEQUENCE_DIALECT),
                    deserializer_entry::<SequenceSnapshot, import::txt::v_utf_8::any::TxtIntoSequence>(SEQUENCE_DIALECT),
                    serializer_entry::<SequenceSnapshot, export::tsv::v_iana::any::SequenceIntoTsv>(SEQUENCE_DIALECT),
                    deserializer_entry::<SequenceSnapshot, import::tsv::v_iana::any::TsvIntoSequence>(SEQUENCE_DIALECT),
                    serializer_entry::<SequenceSnapshot, export::xlsx::v_ecma_376::any::SequenceIntoXlsx>(SEQUENCE_DIALECT),
                    deserializer_entry::<SequenceSnapshot, import::xlsx::v_ecma_376::any::XlsxIntoSequence>(SEQUENCE_DIALECT),
                    serializer_entry::<SequenceSnapshot, self::sequence_into_semio_flow::SequenceIntoSemioFlow>(SEQUENCE_DIALECT),
                    deserializer_entry::<SequenceSnapshot, self::semio_flow_into_sequence::SemioFlowIntoSequence>(SEQUENCE_DIALECT),
                    serializer_entry::<SequenceSnapshot, self::sequence_into_semio_table::SequenceIntoSemioTable>(SEQUENCE_DIALECT),
                    deserializer_entry::<SequenceSnapshot, self::semio_table_into_sequence::SemioTableIntoSequence>(SEQUENCE_DIALECT),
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
            codec: store::bare_artifact_codec::<SequenceSnapshot, SequenceMutation>(SEQUENCE_DOCUMENT_SCHEMA.to_string()),
        },
        entries: entries(),
    }
}
//#endregion 🔖️IoDeclaration

/// 📥️ The stdio kinds a file of which the editor opens.
pub fn import_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_sequence_sequence_schema::SEQUENCE_IMPORT_STDIO_KINDS
}

/// 📤️ The stdio kinds the editor saves.
pub fn export_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_sequence_sequence_schema::SEQUENCE_EXPORT_STDIO_KINDS
}

//#region 🔖️Hubs
#[path = "📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/🌊️flow/🦀️.rs"]
pub mod sequence_into_semio_flow;
#[path = "📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/📊️table/🦀️.rs"]
pub mod sequence_into_semio_table;
#[path = "📥️import/🧩️deserializers/🗿️artifacts/🧿️semio/🔖️v1/🌊️flow/🦀️.rs"]
pub mod semio_flow_into_sequence;
#[path = "📥️import/🧩️deserializers/🗿️artifacts/🧿️semio/🔖️v1/📊️table/🦀️.rs"]
pub mod semio_table_into_sequence;

#[cfg(test)]
#[path = "🧪️tests/🔬️hubs/🦀️.rs"]
mod hub_tests;
//#endregion 🔖️Hubs

/// 📦️ Encodes the subset's native snapshot for host document loading.
pub fn snapshot_pack(snapshot: &crate::SequenceSnapshot) -> Vec<u8> {
    <crate::SequenceSnapshot as pack::snapshot::ArtifactPack>::encode_pack(snapshot)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️carrier-contract/🦀️.rs"]
mod carrier_contract;



#[path = "📝️text/🦀️.rs"]
pub mod text;

#[path = "🔀️exchange/🦀️.rs"]
pub mod exchange;

//#region 🔌️Leaves
#[path = "."]
pub mod import {
    #[path = "."]
    pub mod deserializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod txt {
                #[path = "."]
                pub mod v_utf_8 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod csv {
                #[path = "."]
                pub mod v_rfc4180 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod tsv {
                #[path = "."]
                pub mod v_iana {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/📑️tsv/🔖️iana/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod xlsx {
                #[path = "."]
                pub mod v_ecma_376 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod md {
                #[path = "."]
                pub mod v_commonmark {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/📝️md/🔖️commonmark/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod json {
                #[path = "."]
                pub mod v_rfc8259 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }
}
#[path = "."]
pub mod export {
    #[path = "."]
    pub mod serializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod txt {
                #[path = "."]
                pub mod v_utf_8 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod csv {
                #[path = "."]
                pub mod v_rfc4180 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod tsv {
                #[path = "."]
                pub mod v_iana {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/📑️tsv/🔖️iana/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod xlsx {
                #[path = "."]
                pub mod v_ecma_376 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod md {
                #[path = "."]
                pub mod v_commonmark {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/📝️md/🔖️commonmark/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod json {
                #[path = "."]
                pub mod v_rfc8259 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }
}
//#endregion 🔌️Leaves
