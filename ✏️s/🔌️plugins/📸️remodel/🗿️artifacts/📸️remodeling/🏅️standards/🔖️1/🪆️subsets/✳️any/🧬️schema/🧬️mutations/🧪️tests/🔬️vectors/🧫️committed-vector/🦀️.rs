//! 🧫️ One committed quintet of a mutation vector: its raw texts read from the fixture mirror, and the typed views the laws start from.

use semio_os_kernel as protocol;
use semio_framework_pack_json::{from_dsl_value, parse, to_dsl_value, JsonMemberPolicy, Value};
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::remodeling_json;
use semio_framework_test_fixtures::fixture_path;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingDiff;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use std::path::{Path, PathBuf};

//#region 🧫️Vector
/// 🧫️ One committed quintet, read from disk.
pub struct Vector {
    pub(super) label: String,
    pub(super) before: String,
    pub(super) after: String,
    pub(super) mutation: String,
    outcome: String,
    pub(super) diff: Option<String>,
    pub(super) absent_marker: Option<String>,
}

/// 📂️ The fixture mirror of this subset's `🧬️mutations` facet, seen from a mutation group package.
fn fixture_root() -> PathBuf {
    fixture_path!("../../../../../🧪️tests/🧫️fixtures/🧬️mutations")
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("committed vector file {} is readable: {error}", path.display()))
}

impl Vector {
    /// 📖️ Reads the vector `<leaf>/<case>` of the fixture mirror.
    pub fn load(leaf: &str, case: &str) -> Self {
        let root = fixture_root().join(leaf).join(case);
        assert!(root.is_dir(), "the committed vector {} must exist", root.display());
        let diff = root.join("🔺️diff");
        Self {
            label: format!("{leaf}/{case}"),
            before: read(&root.join("📸️snapshot/⬅️before/🔣️.json")),
            after: read(&root.join("📸️snapshot/➡️after/🔣️.json")),
            mutation: read(&root.join("🦠️mutation/🔣️.json")),
            outcome: read(&root.join("🎯️outcome/🔣️.json")),
            diff: diff.join("🔣️.json").is_file().then(|| read(&diff.join("🔣️.json"))),
            absent_marker: diff.join("🚫️.absent").is_file().then(|| read(&diff.join("🚫️.absent"))),
        }
    }

    /// 📸️ The committed before-document.
    pub fn before(&self) -> RemodelingSnapshot {
        self.snapshot("before", &self.before)
    }

    pub(super) fn expected_after(&self) -> RemodelingSnapshot {
        self.snapshot("after", &self.after)
    }

    /// 🦠️ The committed mutation.
    pub fn mutation(&self) -> RemodelingMutation {
        self.typed("mutation", &self.mutation)
    }

    pub(super) fn declared(&self) -> Value {
        parse(&self.outcome, JsonMemberPolicy::Reject).unwrap_or_else(|error| panic!("{}: outcome decodes: {error:?}", self.label))
    }

    pub(super) fn status(&self) -> String {
        self.declared().get("status").and_then(|status| status.as_str()).map(str::to_string).unwrap_or_else(|| panic!("{}: the outcome declares a status", self.label))
    }

    pub(super) fn produced(&self) -> protocol::MutationOutcome<RemodelingDiff> {
        <RemodelingMutation as protocol::ColdMutation<RemodelingSnapshot>>::diff(&self.mutation(), &self.before())
    }

    pub(super) fn committed_diff(&self) -> Value {
        self.numbers("diff", self.diff_text())
    }

    pub(super) fn decoded_diff(&self) -> RemodelingDiff {
        self.typed("diff", self.diff_text())
    }

    fn diff_text(&self) -> &str {
        self.diff.as_deref().unwrap_or_else(|| panic!("{}: a committed 🔺️diff/🔣️.json", self.label))
    }

    fn parsed(&self, side: &str, text: &str) -> DslValue {
        to_dsl_value(&parse(text, JsonMemberPolicy::Reject).unwrap_or_else(|error| panic!("{}: {side} parses: {error:?}", self.label)))
    }

    fn typed<T: FromValue>(&self, side: &str, text: &str) -> T {
        T::from_value(numbers(self.parsed(side, text))).unwrap_or_else(|error| panic!("{}: {side} decodes: {error:?}", self.label))
    }

    /// 🔢️ The committed document with every literal IEEE word read as its number.
    pub(super) fn numbers(&self, side: &str, text: &str) -> Value {
        from_dsl_value(&numbers(self.parsed(side, text)))
    }

    /// 📸️ A committed snapshot through the declared Remodeling JSON codec, whose re-encoding must be the committed bytes' value.
    pub(super) fn snapshot(&self, side: &str, text: &str) -> RemodelingSnapshot {
        let exact = remodeling_json::convert(self.parsed(side, text), true).unwrap_or_else(|error| panic!("{}: {side} snapshot words decode: {error}", self.label));
        let snapshot = RemodelingSnapshot::from_value(exact).unwrap_or_else(|error| panic!("{}: {side} snapshot decodes: {error:?}", self.label));
        let encoded = remodeling_json::convert(snapshot.to_value(), false).unwrap_or_else(|error| panic!("{}: {side} snapshot words encode: {error}", self.label));
        assert_eq!(from_dsl_value(&encoded), from_dsl_value(&self.parsed(side, text)), "{}: committed {side} JSON is not canonical", self.label);
        snapshot
    }
}

pub(super) fn json_of<T: ToValue>(value: &T) -> Value {
    from_dsl_value(&value.to_value())
}

/// 🔢️ Reads `{"bits": "…"}` IEEE words, eight digits binary32 and sixteen binary64, and the decimal text of the declared 64-bit integers as numbers.
fn numbers(value: DslValue) -> DslValue {
    match value {
        DslValue::Object(fields) => match fields.as_slice() {
            [(key, DslValue::String(raw))] if key == "bits" && raw.len() == 8 => u32::from_str_radix(raw, 16).map(|bits| f32::from_bits(bits).to_value()).unwrap_or_else(|error| panic!("binary32 word {raw}: {error}")),
            [(key, DslValue::String(raw))] if key == "bits" && raw.len() == 16 => u64::from_str_radix(raw, 16).map(|bits| DslValue::float(f64::from_bits(bits))).unwrap_or_else(|error| panic!("binary64 word {raw}: {error}")),
            _ => DslValue::object(fields.into_iter().map(|(key, value)| {
                let value = match value {
                    DslValue::String(raw) if ["chunkCount", "eulerCharacteristic", "first", "from", "genus"].contains(&key.as_str()) => raw.parse::<u64>().map(DslValue::uint).or_else(|_| raw.parse::<i64>().map(DslValue::int)).unwrap_or_else(|error| panic!("{key} integer {raw}: {error}")),
                    other => numbers(other),
                };
                (key, value)
            })),
        },
        DslValue::Array(rows) => DslValue::Array(rows.into_iter().map(numbers).collect()),
        other => other,
    }
}

/// 🚦️ The level every refusal code of this vocabulary is raised at: a broken document invariant or a duplicate id is
/// Fatal, a missing, mismatched or still-referenced target is an Error.
pub(super) fn refusal_level(code: &str) -> semio_framework_diagnostic::Severity {
    match code {
        "mutation.duplicate-id" | "mutation.invariant" => semio_framework_diagnostic::Severity::Fatal,
        "mutation.target-missing" | "mutation.target-mismatch" | "mutation.target-referenced" => semio_framework_diagnostic::Severity::Error,
        other => panic!("refusal code {other:?} has no declared level"),
    }
}
//#endregion 🧫️Vector
