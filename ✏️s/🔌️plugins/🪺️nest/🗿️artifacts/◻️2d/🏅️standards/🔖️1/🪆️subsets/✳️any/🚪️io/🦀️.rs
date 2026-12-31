//! 🚪️ IO of `s.nest.nest2d`: the native document, mutation and diff codecs. Interchange formats register their own
//! entries beside this declaration.

pub mod binary {
    pub use semio_s_artifact_nest_2d_schema::standards::v1::subsets::any::io::binary::snapshot;
    pub use semio_s_artifact_nest_2d_mut_any::standards::v1::subsets::any::io::binary::mutations;
    pub use semio_s_artifact_nest_2d_diff::standards::v1::subsets::any::io::binary::diff;
}
pub mod text {
    pub use semio_s_artifact_nest_2d_schema::standards::v1::subsets::any::io::text::snapshot;
    pub use semio_s_artifact_nest_2d_mut_any::standards::v1::subsets::any::io::text::mutations;
    pub use semio_s_artifact_nest_2d_diff::standards::v1::subsets::any::io::text::diff;
}
pub mod sqlite {
    pub use semio_s_artifact_nest_2d_schema::standards::v1::subsets::any::io::sqlite::snapshot;
}

pub use semio_s_artifact_nest_2d_interchange::interchange;
#[path = "📇️routes/🦀️.rs"]
pub mod routes;

/// 📥️ The stdio kinds this artifact imports.
pub fn import_stdio_kinds() -> &'static [&'static str] {
    &["stdio.svg", "stdio.dxf", "stdio.csv"]
}

/// 📤️ The stdio kinds this artifact exports.
pub fn export_stdio_kinds() -> &'static [&'static str] {
    &["stdio.svg", "stdio.dxf", "stdio.csv"]
}

//#region 🔖️IoDeclaration
/// 🚪️ The native codec declaration of `s.nest.nest2d`.
pub fn io() -> semio_plugin::app::declarations::IoDeclaration {
    use crate::{Nest2dMutation, Nest2dSnapshot, NEST_2D_DOCUMENT_SCHEMA};
    use semio_plugin::app::declarations::{IoDeclaration, LanguagePair, NativeCodecs};
    use std::sync::OnceLock;

    /// 🗣️ The five hand-authored `dsl::LanguageSpec`s this subset carries — `OnceLock` because
    /// `dsl::passthrough_hooks` is not `const fn`. Indices: 0=document 1=op 2=diff 3=pack 4=spr.
    fn languages() -> &'static [semio_framework_dsl::LanguageSpec; 5] {
        static LANGUAGES: OnceLock<[semio_framework_dsl::LanguageSpec; 5]> = OnceLock::new();
        LANGUAGES.get_or_init(|| {
            [
                semio_framework_dsl::LanguageSpec {
                    id: "nest.nest2d",
                    extension: Some("nest2d"),
                    role: semio_framework_dsl::LanguageRole::Document,
                    grammar: Some(text::snapshot::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(text::snapshot::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("nest.nest2d"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "nest.nest2d.op",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Ops,
                    grammar: Some(text::mutations::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(text::mutations::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(binary::mutations::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(binary::mutations::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("nest.nest2d.op"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "nest.nest2d.diff",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Diff,
                    grammar: Some(text::diff::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(text::diff::COMPONENT_GRAMMAR_PATH),
                    protocol: None,
                    protocol_path: None,
                    hooks: semio_framework_dsl::passthrough_hooks("nest.nest2d.diff"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "nest.nest2d.pack",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Pack,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("nest.nest2d.pack"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "nest.nest2d.spr",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Spr,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(binary::mutations::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(binary::mutations::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("nest.nest2d.spr"),
                },
            ]
        })
    }

    let langs = languages();
    IoDeclaration {
        native: NativeCodecs {
            snapshot: LanguagePair { text: Some(&langs[0]), binary: Some(&langs[3]) },
            diff: LanguagePair { text: Some(&langs[2]), binary: None },
            mutations: LanguagePair { text: Some(&langs[1]), binary: Some(&langs[4]) },
            inferences: None,
            codec: store::bare_artifact_codec::<Nest2dSnapshot, Nest2dMutation>(NEST_2D_DOCUMENT_SCHEMA.to_string()),
        },
        entries: routes::entries(),
    }
}
//#endregion 🔖️IoDeclaration
