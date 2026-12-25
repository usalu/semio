//! 🚪️ IO of `s.nest.nest3d`: the native codecs and interchange of the schema crate, the stdio kinds and the declaration the editor's import and export actions stand beside.

pub use semio_s_artifact_nest_3d_run::io::{binary, export, import, mesh_formats, sqlite, text};

/// 📥️ The stdio kinds this artifact imports.
pub fn import_stdio_kinds() -> &'static [&'static str] {
    &["stdio.stl", "stdio.obj"]
}

/// 📤️ The stdio kinds this artifact exports.
pub fn export_stdio_kinds() -> &'static [&'static str] {
    &["stdio.stl", "stdio.obj", "stdio.csv", "stdio.json", "stdio.txt"]
}

/// 🚪️ The native codec declaration of `s.nest.nest3d`.
pub fn io() -> semio_plugin::app::declarations::IoDeclaration {
    use crate::schema::snapshot::NEST3D_DOCUMENT_SCHEMA;
    use crate::{Nest3dMutation, Nest3dSnapshot};
    use semio_plugin::app::declarations::{IoDeclaration, LanguagePair, NativeCodecs};
    use std::sync::OnceLock;

    fn language(id: &'static str, extension: Option<&'static str>, role: semio_framework_dsl::LanguageRole, grammar: Option<&'static str>, protocol: Option<&'static str>) -> semio_framework_dsl::LanguageSpec {
        semio_framework_dsl::LanguageSpec { id, extension, role, grammar, grammar_path: None, protocol, protocol_path: None, hooks: semio_framework_dsl::passthrough_hooks(id) }
    }

    /// 🗣️ Indices: 0 document, 1 operations, 2 pack, 3 operation protocol.
    fn languages() -> &'static [semio_framework_dsl::LanguageSpec; 4] {
        static LANGUAGES: OnceLock<[semio_framework_dsl::LanguageSpec; 4]> = OnceLock::new();
        LANGUAGES.get_or_init(|| {
            use semio_framework_dsl::LanguageRole::{Document, Ops, Pack, Spr};
            let document = Some(text::snapshot::COMPONENT_GRAMMAR_SEMIO);
            let operations = Some(text::mutations::COMPONENT_GRAMMAR_SEMIO);
            let pack = Some(binary::snapshot::COMPONENT_PROTOCOL_SEMIO);
            let wire = Some(binary::mutations::COMPONENT_PROTOCOL_SEMIO);
            [
                language("nest.nest3d", Some("nest3d"), Document, document, pack),
                language("nest.nest3d.op", None, Ops, operations, wire),
                language("nest.nest3d.pack", None, Pack, None, pack),
                language("nest.nest3d.spr", None, Spr, None, wire),
            ]
        })
    }

    let langs = languages();
    IoDeclaration {
        native: NativeCodecs {
            snapshot: LanguagePair { text: Some(&langs[0]), binary: Some(&langs[2]) },
            diff: LanguagePair { text: None, binary: None },
            mutations: LanguagePair { text: Some(&langs[1]), binary: Some(&langs[3]) },
            inferences: None,
            codec: store::bare_artifact_codec::<Nest3dSnapshot, Nest3dMutation>(NEST3D_DOCUMENT_SCHEMA.to_string()),
        },
        entries: &[],
    }
}
