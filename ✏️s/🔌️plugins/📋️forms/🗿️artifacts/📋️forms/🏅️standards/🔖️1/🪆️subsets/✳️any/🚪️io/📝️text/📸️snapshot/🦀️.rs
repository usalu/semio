//! 📜️ Forms artifact — textual document grammar surface + laws (constitutional: dsl). Ticket
//! 26/08/17/CLEAN-ARTIFACT-STANDARD-SUBSET-MECHANISM (design.md §1 CORRECTION): `pack::snapshot::ArtifactDsl
//! for FormsSnapshot` now lives HERE (moved from `🧬️schema/📸️snapshot`, which keeps only the struct)
//! — the native codec is one bidirectional thing and sits directly under `🚪️io/<facet>/<representation>`,
//! unsplit. This component owns the real `parse_dsl`/`print_dsl` impl plus the thin artifact-facing
//! wrappers and the canonical example fixtures and their round-trip laws.

//#region 📖️SemioGrammar
/// 📖️ Normative handcrafted text grammar for this facet (`dialect grammar`).
pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");
pub const COMPONENT_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️.grammar.semio");
//#endregion 📖️SemioGrammar

use crate::FormsSnapshot;

//#region 🔖️HandcraftedArtifactDsl
/// ✉️ `ArtifactDsl` over the derived spec-driven text of `FormsSnapshot::__dsl_spec()`, the same record
/// the pack encodes; a parsed document must also pass `FormsSnapshot::validate`.
impl pack::snapshot::ArtifactDsl for FormsSnapshot {
    const EXTENSION: &'static str = "forms";
    fn envelope_id() -> &'static str {
        crate::FORMS_DOCUMENT_SCHEMA
    }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let (body, preamble) = match store::semio_format::split_text_preamble(text) {
            Ok((envelope, rest)) => {
                if !envelope.matches_identity(Self::envelope_id(), store::semio_format::Component::Dsl, 1) {
                    return Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "Forms text envelope mismatch", semio_framework_diagnostic::TextSpan::at(1, 1)));
                }
                (rest, 1)
            },
            Err(_) => (text, 0),
        };
        read_body(body).map_err(|mut error| {
            error.span.line += preamble;
            error
        })
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&crate::standards::v1::subsets::any::io::binary::snapshot::pack::record(self).expect("valid Forms native state"), &crate::standards::v1::subsets::any::io::binary::snapshot::pack::record_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid envelope_id");
        store::semio_format::wrap_text(&envelope, &body)
    }
}
//#endregion 🔖️HandcraftedArtifactDsl

//#region 🔖️Reading
/// 📖️ Reads the body below the preamble; lines and columns count from the body's first line.
fn read_body(body: &str) -> Result<FormsSnapshot, semio_framework_diagnostic::TextError> {
    let record = semio_framework_dsl_record::parse(body, &crate::standards::v1::subsets::any::io::binary::snapshot::pack::record_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
    let snapshot = crate::standards::v1::subsets::any::io::binary::snapshot::pack::reconstruct_record(&record).map_err(|error| {
        let span = locate_refusal(body, error.message.as_ref());
        semio_framework_diagnostic::TextError::from_value_error(error, span)
    })?;
    snapshot.validate().map_err(|error| {
        let span = locate_refusal(body, &error);
        semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error, span)
    })?;
    Ok(snapshot)
}

/// 📍️ Where a document that reads but does not hold its invariants goes wrong: the first repeated identity, else the field the
/// refusal speaks about.
fn locate_refusal(body: &str, message: &str) -> semio_framework_diagnostic::TextSpan {
    let span = |at: usize| {
        let before = &body[..at];
        let line = before.matches('\n').count() + 1;
        let column = before.rsplit('\n').next().map_or(0, |last| last.chars().count()) + 1;
        semio_framework_diagnostic::TextSpan::at(u32::try_from(line).unwrap_or(u32::MAX), u32::try_from(column).unwrap_or(u32::MAX))
    };
    if let Some(at) = repeated_identity(body) { return span(at); }
    let field = [("response", "responses="), ("child", "structure="), ("marker", "schema=")].into_iter().find(|(word, _)| message.contains(word)).map_or("steps=", |(_, field)| field);
    span(body.find(&format!("\n{field}")).map_or(0, |at| at + 1))
}

/// 🪪️ The byte offset of the first `id=` or `question-id=` whose value already named an entry of the same list level.
fn repeated_identity(body: &str) -> Option<usize> {
    let mut seen = std::collections::HashSet::new();
    let (mut depth, mut quoted, mut escaped, mut section, mut previous) = (0usize, false, false, "", ' ');
    for (at, character) in body.char_indices() {
        if quoted {
            quoted = escaped || character != '"';
            escaped = !escaped && character == '\\';
        } else {
            let rest = &body[at..];
            if depth == 0 && previous == '\n' { section = rest.split('=').next().unwrap_or(""); }
            match character {
                '"' => quoted = true,
                '{' => depth += 1,
                '}' => depth = depth.saturating_sub(1),
                _ => {}
            }
            if depth > 0 && matches!(previous, ' ' | '{') {
                if let Some((key, value)) = ["id=", "question-id="].iter().find_map(|key| rest.strip_prefix(key).map(|value| (*key, value))) {
                    let end = match value.strip_prefix('"') {
                        Some(inner) => inner.match_indices('"').find(|(index, _)| inner[..*index].chars().rev().take_while(|character| *character == '\\').count() % 2 == 0).map_or(value.len(), |(index, _)| index + 2),
                        None => value.find([' ', '\n', '}']).unwrap_or(value.len()),
                    };
                    let scope = if key == "question-id=" { body[..at].rfind("answers=").unwrap_or(0) } else { 0 };
                    if !seen.insert((section, depth, scope, &value[..end])) { return Some(at); }
                }
            }
        }
        previous = character;
    }
    None
}
//#endregion 🔖️Reading

/// 📄️ The building-component fixture, handcrafted in the `.forms` DSL.
pub const BUILDING_COMPONENT_EXAMPLE_TEXT: &str = include_str!("../../../🖼️assets/🎬️demo/🗣️.dsl.semio");

/// 📇️ The Contact codec fixture in the native saved-document format.
pub const DEFAULT_EXAMPLE_TEXT: &str = include_str!("../../../🖼️assets/📇️contact/🗣️.dsl.semio");

/// 🌱️ The Onboarding codec fixture in the native saved-document format.
pub const ONBOARDING_EXAMPLE_TEXT: &str = include_str!("../../../🖼️assets/🌱️onboarding/🗣️.dsl.semio");

/// 📖️ Parses `.forms` DSL text into a `FormsSnapshot` — `FormsSnapshot`'s OWN persisted wire
/// format, the derived text of its own `dsl::DslRecord` spec.
pub fn parse_dsl(text: &str) -> Result<FormsSnapshot, semio_framework_diagnostic::TextError> {
    <FormsSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)
}

/// 🖨️ Prints a `FormsSnapshot` back to `.forms` DSL text.
pub fn print_dsl(document: &FormsSnapshot) -> String {
    pack::snapshot::ArtifactDsl::print_dsl(document)
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🔖️ExternalBridges
/// 📖️ Parses `.forms` DSL text with a plain-`String` error, reachable from OUTSIDE this crate —
/// `store` is a private `extern crate` alias (`🦀️.rs`), so `store::TextError` cannot be named
/// by the exhaustive mutation case's test adapter that has to read the committed
/// `🗣️.dsl.semio` artifact.
// 🚫️async: E1 pure codec helper (file verified I/O-free) — see R9
pub fn parse_forms_dsl(text: &str) -> Result<FormsSnapshot, String> {
    <FormsSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).map_err(|error| error.to_string())
}

/// 🖨️ Prints a [`FormsSnapshot`] back to `.forms` DSL text under a name an external caller can reach, paired
/// with [`parse_forms_dsl`].
// 🚫️async: E1 pure codec helper (file verified I/O-free) — see R9
pub fn print_forms_dsl(snapshot: &FormsSnapshot) -> String {
    pack::snapshot::ArtifactDsl::print_dsl(snapshot)
}
//#endregion 🔖️ExternalBridges

#[allow(unused_imports)]
mod mutations_codec {
use crate::FormsSnapshot;

/// 📥️ Decodes a committed `📸️snapshot/{⬅️before,➡️after}/🔣️.json` vector.
// 🚫️async: E1 pure codec helper (file verified I/O-free) — see R9
pub fn decode_form_snapshot_json(text: &str) -> Result<FormsSnapshot, String> {
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.into_message())
}

/// 📤️ The snapshot as the same canonical JSON the committed vectors are written in — the
/// projection an external test host compares through.
// 🚫️async: E1 pure codec helper (file verified I/O-free) — see R9
pub fn encode_form_snapshot_json(snapshot: &FormsSnapshot) -> String {
    semio_framework_pack_json::to_json_string(snapshot)
}
}
pub use mutations_codec::*;

#[allow(unused_imports)]
mod snapshot_codec {
use crate::standards::v1::subsets::any::io::text::snapshot as forms_dsl;
use crate::FormsSnapshot;

/// 📇️ Loads the Contact codec fixture.
pub fn default_example_spec() -> FormsSnapshot {
    forms_dsl::parse_dsl(forms_dsl::DEFAULT_EXAMPLE_TEXT).expect("bundled Forms fixture must be valid")
}

/// 📄️ JSON re-serialization of [`default_example_spec`].
pub fn default_example_json() -> String {
    semio_framework_pack_json::to_json_string(&default_example_spec())
}

/// 📄️ Loads the Onboarding codec fixture.
pub fn onboarding_example_spec() -> FormsSnapshot {
    forms_dsl::parse_dsl(forms_dsl::ONBOARDING_EXAMPLE_TEXT).expect("bundled Forms fixture must be valid")
}

/// 📄️ JSON re-serialization of [`onboarding_example_spec`].
pub fn onboarding_example_json() -> String {
    semio_framework_pack_json::to_json_string(&onboarding_example_spec())
}
}
pub use snapshot_codec::*;

#[allow(unused_imports)]
mod snapshot_wire_codec {
use crate::standards::v1::subsets::any::io::text::snapshot as forms_dsl;
use crate::FormsSnapshot;

/// 🌱️ The forms app's default document — the building-component fixture, seeded from its derive-
/// generated `.forms` DSL text.
pub fn building_component_spec() -> FormsSnapshot {
    forms_dsl::parse_dsl(forms_dsl::BUILDING_COMPONENT_EXAMPLE_TEXT).expect("bundled Forms template must be valid")
}

}
pub use snapshot_wire_codec::*;



pub use semio_s_artifact_forms_forms_terminology_tests::standards::v1::subsets::any::io::text::snapshot::response;

mod field_native_codec {
use crate::FormsSnapshot;
use semio_framework_pack_json::{Object,Value};
pub fn initial_try_values(spec: &FormsSnapshot, overrides: &Object) -> Object {
    let overrides_map: crate::playbook::PlaybookValues = overrides.iter().map(|(key, value)| (key.to_string(), semio_framework_pack_json::to_dsl_value(value))).collect();
    let result = crate::playbook::initial_values(&crate::as_playbook_spec(spec), &overrides_map);
    let values = result.iter().map(|(key, value)| (key.clone(), semio_framework_pack_json::from_dsl_value(value))).collect();
    result.retire_cold();
    overrides_map.retire_cold();
    values
}

pub fn value_to_dsl(value: &Value) -> semio_framework_value::DslValue {
    semio_framework_pack_json::to_dsl_value(value)
}

pub fn dsl_to_value(value: &semio_framework_value::DslValue) -> Value {
    semio_framework_pack_json::from_dsl_value(value)
}

pub fn dsl_string_value(value: &semio_framework_value::DslValue) -> String {
    json_string_value(&dsl_to_value(value))
}

pub fn dsl_f64_value(value: &semio_framework_value::DslValue) -> f64 {
    json_f64_value(&dsl_to_value(value))
}

pub fn json_string_value(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Bool(flag) => flag.to_string(),
        Value::Number(semio_framework_pack_json::Number::UInt(v)) => v.to_string(),
        Value::Number(semio_framework_pack_json::Number::Int(v)) => v.to_string(),
        Value::Number(semio_framework_pack_json::Number::Float(v)) => v.to_string(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

pub fn json_f64_value(value: &Value) -> f64 {
    value.as_f64().unwrap_or(0.0)
}
}
pub use field_native_codec::{initial_try_values,value_to_dsl,dsl_to_value,dsl_string_value,dsl_f64_value,json_string_value,json_f64_value};
