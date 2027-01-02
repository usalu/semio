//! 🚪️ IO stdio.ifc (4/✳️any) — registration now flows through 🎹️composer::register
//! (called once from 🔌️plugin/🔧️setup via ⚙️engine::register), not per-leaf register(). ifc's
//! own imperative registration is left alone (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-
//! STATE-MACHINES explicit instruction — `ArtifactDeclaration` has exactly one `.schema()`/
//! `.document_codec()` slot and cannot hold both `4`'s and `2x3`'s independent descriptors/codecs
//! at once); only physically dissolved out of `⚙️engine`.
//#region 🔖️Submodules
/// 🏛️ Spatial structure + placement matrices + property sets, built on the shared
/// `semio_s_artifact_stdio_contract::part21` generic graph — never persisted itself. Reused externally by
/// `🧿️semio`'s own IFC4 deserializer, so this stays reachable at the same `engine::spatial` path
/// through the `engine` barrel shim.
//#endregion 🔖️Submodules

#[path = "native-export-header.rs"]
mod native_export_header;
pub use native_export_header::Ifc4NativeExportHeader;
#[path = "native-export-syntax.rs"]
mod native_export_syntax;
pub use native_export_syntax::{Ifc4NativeSyntaxFragment, Ifc4NativeSyntaxStream};
#[path = "native-export-graph.rs"]
mod native_export_graph;
pub use native_export_graph::Ifc4NativeExportPreflight;

//#region 🔖️Codec
/// 📐️ The IFC4 (ADD2 TC1) `FILE_SCHEMA` name a conforming Part-21 file must declare.
pub const IFC4_SCHEMA_NAME: &str = "IFC4";

struct ExchangeTokens<'a,'c> {
    text: &'a str,
    at: usize,
    next_check: usize,
    active: &'c mut dyn FnMut() -> bool,
}

impl<'a,'c> ExchangeTokens<'a,'c> {
    fn check(&mut self) -> Result<(), String> {
        if self.at >= self.next_check {
            if !(self.active)() { return Err("ifc4: cancelled".into()); }
            self.next_check=self.at.saturating_add(256);
        }
        Ok(())
    }
    fn next(&mut self) -> Result<Option<&'a str>, String> {
        let bytes = self.text.as_bytes();
        loop {
            self.check()?;
            while self.at < bytes.len() && bytes[self.at].is_ascii_whitespace() { self.at += 1; self.check()?; }
            if !bytes[self.at..].starts_with(b"/*") { break; }
            self.at += 2;
            while !bytes[self.at..].starts_with(b"*/") {
                if self.at >= bytes.len() { return Err("ifc4: unterminated exchange comment".into()); }
                self.at += 1; self.check()?;
            }
            self.at += 2;
        }
        let Some(&first) = bytes.get(self.at) else { return Ok(None); };
        let start = self.at;
        self.at += 1;
        if first == b'\'' {
            loop {
                self.check()?;
                let value = *bytes.get(self.at).ok_or("ifc4: unterminated exchange string")?;
                self.at += 1;
                if value != b'\'' { continue; }
                if bytes.get(self.at) == Some(&b'\'') { self.at += 1; } else { return Ok(Some("'")); }
            }
        }
        if first.is_ascii_alphanumeric() || first == b'_' {
            while bytes.get(self.at).is_some_and(|value| value.is_ascii_alphanumeric() || *value == b'_' || *value == b'-') { self.at += 1; self.check()?; }
        } else if !first.is_ascii() {
            return Err("ifc4: non-ASCII token outside an exchange string".into());
        }
        Ok(Some(&self.text[start..self.at]))
    }
    fn require(&mut self, expected: &str) -> Result<(), String> {
        if self.next()? == Some(expected) { Ok(()) } else { Err(format!("ifc4: expected exchange token {expected}")) }
    }
}

/// 🛂 Validates section framing and mandatory header presence without interpreting markers inside strings or comments.
fn validate_ifc4_exchange_controlled(text: &str, active:&mut dyn FnMut()->bool) -> Result<(), String> {
    let mut tokens = ExchangeTokens { text, at: 0, next_check: 0, active };
    for token in ["ISO-10303-21", ";", "HEADER", ";"] { tokens.require(token)?; }
    let mut headers = [0; 3];
    loop {
        let name = tokens.next()?.ok_or("ifc4: missing header ENDSEC")?;
        if name == "ENDSEC" { tokens.require(";")?; break; }
        let index = ["FILE_DESCRIPTION", "FILE_NAME", "FILE_SCHEMA"].iter().position(|required| *required == name).ok_or_else(|| format!("ifc4: unsupported HEADER record {name}"))?;
        headers[index] += 1;
        if headers[index] > 1 { return Err(format!("ifc4: duplicate {name} header")); }
        if headers.iter().sum::<usize>() != index + 1 { return Err("ifc4: required HEADER records are out of order".into()); }
        tokens.require("(")?;
        let mut depth = 1usize;
        while depth > 0 {
            match tokens.next()?.ok_or("ifc4: unterminated header record")? {
                "(" => depth += 1,
                ")" => depth -= 1,
                _ => {}
            }
        }
        tokens.require(";")?;
    }
    if headers != [1; 3] { return Err("ifc4: FILE_DESCRIPTION, FILE_NAME and FILE_SCHEMA must each occur once".into()); }
    tokens.require("DATA")?;
    tokens.require(";")?;
    let mut depth = 0usize;
    loop {
        match tokens.next()?.ok_or("ifc4: missing data ENDSEC")? {
            "ENDSEC" if depth == 0 => { tokens.require(";")?; break; }
            "(" => depth += 1,
            ")" => depth = depth.checked_sub(1).ok_or("ifc4: unbalanced data record")?,
            _ => {}
        }
    }
    tokens.require("END-ISO-10303-21")?;
    tokens.require(";")?;
    if tokens.next()?.is_some() { return Err("ifc4: trailing tokens after exchange terminator".into()); }
    Ok(())
}

fn validate_ifc4_document(document: &semio_s_artifact_stdio_contract::part21::Part21Document) -> Result<(), String> {
    validate_ifc4_document_controlled(document,&mut ||true)
}

fn validate_ifc4_document_controlled(document: &semio_s_artifact_stdio_contract::part21::Part21Document, active:&mut dyn FnMut()->bool) -> Result<(), String> {
    use semio_s_artifact_stdio_contract::part21::Part21Value;
    let text_list = |values: &[Part21Value]| !values.is_empty() && values.iter().all(|value| matches!(value, Part21Value::Str(_)));
    if !matches!(document.header.file_description.as_slice(), [Part21Value::List(values), Part21Value::Str(_)] if text_list(values)) {
        return Err("ifc4: FILE_DESCRIPTION requires a nonempty string list and implementation level".into());
    }
    if !matches!(document.header.file_name.as_slice(), [Part21Value::Str(_), Part21Value::Str(_), Part21Value::List(authors), Part21Value::List(organizations), Part21Value::Str(_), Part21Value::Str(_), Part21Value::Str(_)] if text_list(authors) && text_list(organizations)) {
        return Err("ifc4: FILE_NAME requires seven correctly typed attributes".into());
    }
    if document.header.single_schema_identifier() != Some(IFC4_SCHEMA_NAME) {
        return Err(format!("ifc4: FILE_SCHEMA must contain exactly {IFC4_SCHEMA_NAME}"));
    }
    let mut ids = std::collections::BTreeSet::new();
    for instance in &document.instances {
        if !active(){return Err("ifc4: cancelled".into());}
        if instance.id == 0 || !ids.insert(instance.id) {
            return Err(format!("ifc4: instance #{} must have a positive unique id", instance.id));
        }
    }
    for instance in &document.instances {
        let mut pending: Vec<_> = instance.entities.iter().flat_map(|(_, args)| args).collect();
        while let Some(value) = pending.pop() {
            if !active(){return Err("ifc4: cancelled".into());}
            match value {
                Part21Value::Ref(id) if !ids.contains(id) => return Err(format!("ifc4: instance #{} references missing instance #{id}", instance.id)),
                Part21Value::Binary(value) if !semio_s_artifact_stdio_contract::part21::is_part21_binary(value) => return Err(format!("ifc4: instance #{} has an invalid binary literal", instance.id)),
                Part21Value::List(items) | Part21Value::Typed { items, .. } => pending.extend(items),
                _ => {}
            }
        }
    }
    Ok(())
}

/// 📥️ Decodes an IFC4 exchange graph with a single IFC4 schema declaration, positive unique instance ids and resolved nested references. This does not validate IFC4 EXPRESS rules.
pub fn decode_ifc4_document(bytes: &[u8]) -> Result<semio_s_artifact_stdio_contract::part21::Part21Document, String> {
    decode_ifc4_document_controlled(bytes,&mut ||true)
}

/// 🛑️ Decodes the same IFC4 exchange with cancellation during framing, parsing and graph checks.
pub fn decode_ifc4_document_controlled(bytes:&[u8], active:&mut dyn FnMut()->bool) -> Result<semio_s_artifact_stdio_contract::part21::Part21Document,String> {
    let text = std::str::from_utf8(bytes).map_err(|error| format!("ifc4: not valid utf-8: {error}"))?;
    validate_ifc4_exchange_controlled(text,active)?;
    let document = semio_s_artifact_stdio_contract::part21::parse_part21_controlled(text,&mut |_|active()).map_err(|error| match error {
        semio_s_artifact_stdio_contract::part21::ControlledPart21Error::Syntax(error)=>format!("ifc4 parse: {error}"),
        semio_s_artifact_stdio_contract::part21::ControlledPart21Error::Cancelled{..}=>"ifc4: cancelled".into(),
    })?;
    validate_ifc4_document_controlled(&document,active)?;
    Ok(document)
}

/// 📤️ Regenerates an IFC4 exchange graph after the same schema, identity and reference checks used on import.
pub fn encode_ifc4_document(document: &semio_s_artifact_stdio_contract::part21::Part21Document) -> Result<Vec<u8>, String> {
    validate_ifc4_document(document)?;
    Ok(semio_s_artifact_stdio_contract::part21::write_part21(document).into_bytes())
}
//#endregion 🔖️Codec

//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::standards::v4::subsets::any::io::IfcAnalyzer;
    use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcSnapshot;
    use {semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactComposition,semio_plugin::io::ComposeError,semio_plugin::io::ComposeSource,semio_plugin::io::Composition,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    const DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.ifc", standard: StandardId("4"), subset: SubsetId("*") };
    const DEP_TXT: Dialect = Dialect { artifact_kind: "s.stdio.txt", standard: StandardId("utf-8"), subset: SubsetId("*") };

    pub struct IfcComposerComposition;

    impl ArtifactComposition for IfcComposerComposition {
        type Snapshot = IfcSnapshot;
        const WRITES: Dialect = DIALECT;

        fn reads() -> &'static [Dialect] {
            &[DIALECT, DEP_TXT]
        }

        fn compose(sources: &[ComposeSource<'_>]) -> Result<Composition<Self::Snapshot>, ComposeError> {
            let native: Vec<AnalyzeSource<'_>> = sources
                .iter()
                .filter(|s| s.dialect == DIALECT || s.dialect == DEP_TXT)
                .map(|s| match &s.payload {
                    AnalyzeSource::Text(t) => AnalyzeSource::Text(t),
                    AnalyzeSource::Binary(b) => AnalyzeSource::Binary(b),
                })
                .collect();
            if native.is_empty() {
                return Err(ComposeError { message: "IfcComposerComposition: no source in a known read dialect".into(), diagnostics: Vec::new() });
            }
            let analysis = IfcAnalyzer::analyze(&native);
            let snapshot = analysis.parts.snapshot.ok_or_else(|| ComposeError { message: "IfcComposerComposition: analysis produced no snapshot".into(), diagnostics: analysis.diagnostics.clone() })?;
            Ok(Composition { snapshot, confidence: analysis.confidence, diagnostics: analysis.diagnostics })
        }
    }
}
pub use derived_composition::*;
//#endregion 🎹️DerivedComposition

//#region 🧪️Tests
//#endregion 🧪️Tests

//#region 🚪️DerivedIoRegistry
/// 🚪️ Dissolved out of `⚙️engine` (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES).
pub mod io_registry {
    use crate::standards::v4::subsets::any::io::IfcComposer as IfcRawAnyComposer;
    use semio_plugin::{composer_entry_of, io::ComposerEntry};
    use std::sync::OnceLock;

    static ENTRIES: OnceLock<Vec<ComposerEntry>> = OnceLock::new();

    // 🚫️async: E1 pure table accessor consumed by OnceLock::get_or_init's sync closure — see R9
    pub fn entries() -> &'static [ComposerEntry] {
        ENTRIES.get_or_init(|| vec![composer_entry_of::<IfcRawAnyComposer>()]).as_slice()
    }

    // 🚫️async: E1 pure registration call over the static entry table — see R9
    pub fn register() {
        semio_plugin::io::register_composer_entries(entries()).expect("static Stdio registration must be available and conflict-free");
    }
}
//#endregion 🚪️DerivedIoRegistry




pub mod derived_construction {
    use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::diff::IfcDiff;
    use semio_s_artifact_stdio_ifc_4_mutations::standards::v4::subsets::any::schema::mutations::IfcMutation;
    use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcSnapshot;
    use semio_plugin::ArtifactBuilder;

    //#region 🔖️Builder
    /// 🏗️ Builds a `stdio.ifc` snapshot.
    #[derive(Clone, Debug, Default)]
    pub struct IfcBuilderConstruction {
        snapshot: IfcSnapshot,
        diagnostics: Vec<semio_framework_diagnostic::Diagnostic>,
    }

    impl ArtifactBuilder for IfcBuilderConstruction {
        type Snapshot = IfcSnapshot;
        type Mutation = IfcMutation;
        type Diff = IfcDiff;
        fn empty() -> Self {
            Self { snapshot: IfcSnapshot::default(), diagnostics: Vec::new() }
        }
        fn from_snapshot(snapshot: Self::Snapshot) -> Self {
            Self { snapshot, diagnostics: Vec::new() }
        }
        fn from_text(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
            Ok(Self::from_snapshot(<IfcSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)?))
        }
        fn from_binary(bytes: &[u8]) -> Result<Self, store::PackError> {
            Ok(Self::from_snapshot(<IfcSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)?))
        }
        fn mutate(mut self, mutation: Self::Mutation) -> (Self, protocol::MutationOutcome<Self::Diff>) {
            let (next, diff) = store::os_store::replay::apply_outcome(&self.snapshot, protocol::ColdMutation::diff(&mutation, &self.snapshot));
            self.snapshot = next;
            (self, diff)
        }
        fn absorb(mut self, diff: Self::Diff) -> protocol::MutationApplyResult<Self> {
            self.snapshot = protocol::apply_diff_cold(&diff, &self.snapshot)?;
            Ok(self)
        }
        fn build(self) -> Result<Self::Snapshot, Vec<semio_framework_diagnostic::Diagnostic>> {
            if self.diagnostics.is_empty() {
                Ok(self.snapshot)
            } else {
                Err(self.diagnostics)
            }
        }
    }
    //#endregion 🔖️Builder
}
pub use derived_construction::*;

pub mod derived_analysis {
    use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcSnapshot;
    use {semio_plugin::io::Analysis,semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactAnalysis,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    //#region 🔖️Parts
    /// 🧩 Analyzed `stdio.ifc` parts.
    #[derive(Clone, Debug, Default)]
    pub struct IfcParts {
        pub snapshot: Option<IfcSnapshot>,
    }
    //#endregion 🔖️Parts

    //#region 🔖️Analyzer
    /// 🧐️ Analyzes `stdio.ifc` (4/✳️any) sources.
    pub struct IfcAnalyzerAnalysis;

    impl ArtifactAnalysis for IfcAnalyzerAnalysis {
        type Parts = IfcParts;
        const DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.ifc", standard: StandardId("4"), subset: SubsetId("*") };

        fn sniff(_source: &AnalyzeSource<'_>) -> semio_plugin::io::Confidence {
            semio_plugin::io::Confidence::Medium
        }

        fn analyze(sources: &[AnalyzeSource<'_>]) -> Analysis<Self::Parts> {
            let mut parts = IfcParts::default();
            let mut diagnostics = Vec::new();
            let mut confidence = semio_plugin::io::Confidence::High;
            for source in sources {
                match source {
                    AnalyzeSource::Text(text) => match <IfcSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("stdio.analyze.text", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                    AnalyzeSource::Binary(bytes) => match <IfcSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("stdio.analyze.binary", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                }
            }
            Analysis { parts, dialect: Self::DIALECT, confidence, diagnostics }
        }
    }
    //#endregion 🔖️Analyzer
}
pub use derived_analysis::*;

semio_plugin::derive_artifact_facets!(
    pub spec IfcBuilderFacets {
        construction: IfcBuilderConstruction,
        analysis: IfcAnalyzerAnalysis,
        composition: IfcComposerComposition,
    }
    builder: IfcBuilder,
    analyzer: IfcAnalyzer,
    composer: IfcComposer,
);

use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::*;
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::io::{binary,text};
use semio_s_artifact_stdio_ifc_4_mutations::standards::v4::subsets::any::io::{binary::mutations as mutation_binary, text::mutations as mutation_text};
use semio_s_artifact_stdio_ifc_4_inferences::standards::v4::subsets::any::schema::inferences;
use semio_s_artifact_stdio_ifc_4_descriptor::standards::v4::subsets::any::schema::descriptor::ifc_artifact_schema_descriptor;
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::IfcSnapshot;
use semio_s_artifact_stdio_ifc_4_mutations::standards::v4::subsets::any::schema::mutations::IfcMutation;
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::STDIO_IFC_DOCUMENT_SCHEMA;
//#region 🔖️Register
/// 🗂️ **Deliberately left imperative and callable** (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-
/// APP-STATE-MACHINES, per the ticket's own explicit instruction: "leave ifc's registration
/// alone" — see the artifact root `🦀️.rs`'s own doc comment for why `ArtifactDeclaration`
/// structurally cannot hold both `4`'s and `2x3`'s independent descriptors/codecs at once). Only
/// physically dissolved out of `⚙️engine`; reached as `crate::standards::v4::
/// engine::register()` through the `engine` barrel shim below, which is exactly the path
/// `🦀️.rs`'s root `ifc::engine::register()` override calls explicitly (alongside `v2x3::
/// engine::register()`) — and, since the root shim's `pub use super::standards::v4::engine::*;`
/// glob otherwise re-exports this standard, also the plugin root's own `crate::
/// engine::register()` entry point before that override's `fn register()` shadows it.
///
/// Registers codecs and the artifact schema descriptor.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn register() {
    io_registry::register();
    register_artifact_schema();
    register_artifact_inferences();
    register_pilot_languages();
    semio_plugin::io::register_native_document_codec(semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.ifc", standard: semio_framework_artifact_reference::StandardId("4"), subset: semio_framework_artifact_reference::SubsetId("*") }, store::bare_artifact_codec::<IfcSnapshot, IfcMutation>(STDIO_IFC_DOCUMENT_SCHEMA)).expect("static Stdio registration must be available and conflict-free");
}

/// 📌️ P2-FG1: 5-role `LanguageSpec` registration (Document/Ops/Diff/Pack/Spr), per the recipe's
/// json exemplar — `stdio.ifc`/`.op`/`.diff`/`.pack`/`.spr`, all `dsl::passthrough_hooks`. `diff`'s
/// `protocol` slot stays `None` matching the exemplar's own shape exactly (the 5-role scheme has no
/// dedicated "diff binary" role even though `🔺️diff/💾️binary/📡️.protocol.semio` is a
/// real, conformance-tested file — its binary form is exercised directly by `protocol_walk_law`
/// below, just not wired through a 6th `LanguageRole`).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn register_pilot_languages() {
    semio_framework_dsl::register_language(semio_framework_dsl::LanguageSpec {
        id: "stdio.ifc",
        extension: Some("ifc"),
        role: semio_framework_dsl::LanguageRole::Document,
        grammar: Some(text::snapshot::COMPONENT_GRAMMAR_SEMIO),
        grammar_path: Some(text::snapshot::COMPONENT_GRAMMAR_PATH),
        protocol: Some(binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
        protocol_path: Some(binary::snapshot::COMPONENT_PROTOCOL_PATH),
        hooks: semio_framework_dsl::passthrough_hooks("stdio.ifc"),
    });
    semio_framework_dsl::register_language(semio_framework_dsl::LanguageSpec {
        id: "stdio.ifc.op",
        extension: None,
        role: semio_framework_dsl::LanguageRole::Ops,
        grammar: Some(mutation_text::COMPONENT_GRAMMAR_SEMIO),
        grammar_path: Some(mutation_text::COMPONENT_GRAMMAR_PATH),
        protocol: Some(mutation_binary::COMPONENT_PROTOCOL_SEMIO),
        protocol_path: Some(mutation_binary::COMPONENT_PROTOCOL_PATH),
        hooks: semio_framework_dsl::passthrough_hooks("stdio.ifc.op"),
    });
    semio_framework_dsl::register_language(semio_framework_dsl::LanguageSpec {
        id: "stdio.ifc.diff",
        extension: None,
        role: semio_framework_dsl::LanguageRole::Diff,
        grammar: Some(text::diff::COMPONENT_GRAMMAR_SEMIO),
        grammar_path: Some(text::diff::COMPONENT_GRAMMAR_PATH),
        protocol: None,
        protocol_path: None,
        hooks: semio_framework_dsl::passthrough_hooks("stdio.ifc.diff"),
    });
    semio_framework_dsl::register_language(semio_framework_dsl::LanguageSpec {
        id: "stdio.ifc.pack",
        extension: None,
        role: semio_framework_dsl::LanguageRole::Pack,
        grammar: None,
        grammar_path: None,
        protocol: Some(binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
        protocol_path: Some(binary::snapshot::COMPONENT_PROTOCOL_PATH),
        hooks: semio_framework_dsl::passthrough_hooks("stdio.ifc.pack"),
    });
    semio_framework_dsl::register_language(semio_framework_dsl::LanguageSpec {
        id: "stdio.ifc.spr",
        extension: None,
        role: semio_framework_dsl::LanguageRole::Spr,
        grammar: None,
        grammar_path: None,
        protocol: Some(mutation_binary::COMPONENT_PROTOCOL_SEMIO),
        protocol_path: Some(mutation_binary::COMPONENT_PROTOCOL_PATH),
        hooks: semio_framework_dsl::passthrough_hooks("stdio.ifc.spr"),
    });
}

/// 📌️ P2-FG1: `dsl::registry::register_schema_spec` is intentionally NOT called here — `IfcValue`
/// (a genuine data-carrying enum) has no `DslField` impl, so no `fn() -> RecordSpec` exists for
/// `IfcSnapshot`/`IfcDiff` at all (real `cargo check` confirmed, see `🔺️diff/🦀️.rs`'s own
/// doc comment) — filed as the `register-schema-spec-needs-recordspec` mechanism gap rather than
/// fabricating an unrelated spec, per the recipe's own instruction.
/// 📌️ Registers schema leaves for `s.stdio.ifc`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn register_artifact_schema() {
    ::semio_framework_schema_registry::register_artifact_schema_descriptor(ifc_artifact_schema_descriptor()).expect("schema descriptor publication");
}

/// 💡️ Registers `s.stdio.ifc.inference`'s facet leaves into the OS-wide inference catalog —
/// sibling to `register_artifact_schema()` (separate registry, ticket
/// 26/08/12/INTRODUCE-INFERENCE-SCHEMA-FAMILY-WITH-DEPENDENCY-AWARE-CACHING).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn register_artifact_inferences() {
    ::semio_framework_schema_registry::register_artifact_inference_descriptor(inferences::ifc_artifact_inference_descriptor()).expect("schema descriptor publication");
}
//#endregion 🔖️Register

#[path = "native-export-output.rs"]
mod native_export_output;
pub use native_export_output::Ifc4NativeExportOutput;

#[path = "native-export-page.rs"]
mod native_export_page;
pub use native_export_page::{IfcNaturalFragment,IfcNaturalProof,IfcNaturalPage};

#[cfg(test)]
#[path = "native-open-cancellation-tests.rs"]
mod native_open_cancellation_tests;
