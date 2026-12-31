from pathlib import Path
import sys
import hashlib

typed, any_import, editor_law, fixture = map(Path, sys.argv[1:])
paths = [typed, any_import, editor_law]
old = {path: path.read_text() for path in paths}
next_source = old.copy()

def change(path, before, after):
    assert next_source[path].count(before) == 1, (path, before[:95])
    next_source[path] = next_source[path].replace(before, after)

assert old[typed].startswith("//! 🧾️ model <- json")
next_source[typed] = """//! 🧾️ Canonical native Energy JSON is received directly from the shared Pack JSON parser.

use crate::snapshot::EnergyModelSnapshot;
use semio_framework_diagnostic::{TextError, TextSpan};
use semio_framework_pack_json::{JsonMemberPolicy, Value, parse, parse_bytes, to_dsl_value};
use semio_framework_value::ValueError;
use semio_s_artifact_stdio_json::JsonSnapshot;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::write_json_pretty;

pub async fn register() {}

fn refused(error: ValueError) -> TextError {
    TextError::new(error.kind, format!("energy_model<-json: {error}"), TextSpan::at(1, 1))
}

pub(crate) fn deserialize_value(value: &Value) -> Result<EnergyModelSnapshot, TextError> {
    EnergyModelSnapshot::from_document(to_dsl_value(value)).map_err(refused)
}

/// 🌉️ Receives the native Energy document from a Stdio JSON snapshot's preserved lexemes.
pub fn deserialize(from: &JsonSnapshot) -> Result<EnergyModelSnapshot, TextError> {
    let value = parse(&write_json_pretty(&from.value), JsonMemberPolicy::Reject)
        .map_err(|error| refused(error.into_value_error()))?;
    deserialize_value(&value)
}

/// 📥️ Receives a native Energy document from physical JSON bytes.
pub fn deserialize_bytes(bytes: &[u8]) -> Result<EnergyModelSnapshot, TextError> {
    let value = parse_bytes(bytes, JsonMemberPolicy::Reject)
        .map_err(|error| refused(error.into_value_error()))?;
    deserialize_value(&value)
}
"""
change(any_import, """use semio_framework_diagnostic::{TextError, TextSpan};""", """use semio_framework_diagnostic::{TextError, TextSpan};
use semio_framework_pack_json::{JsonMemberPolicy, Value, parse, parse_bytes};""")
change(any_import, """    let document = semio_framework_pack_json::parse_bytes(bytes, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| refused(error.to_string()))?;
    if crate::epjson::is_epjson(&document) {
        return crate::epjson::deserialize(&document);
    }
    crate::json::deserialize_bytes(bytes).map(Noticed::plain)
}""", """    let document = parse_bytes(bytes, JsonMemberPolicy::Reject).map_err(|error| refused(error.to_string()))?;
    deserialize_json_value(&document)
}

fn deserialize_json_value(document: &Value) -> Result<Noticed<EnergyModelSnapshot>, TextError> {
    if crate::epjson::is_epjson(document) {
        return crate::epjson::deserialize(document);
    }
    crate::json::deserialize_value(document).map(Noticed::plain)
}""")
change(any_import, """        Some('{') => deserialize_json(bytes).map_err(ImportError::Text),""", """        Some('{') => {
            let document = parse(text, JsonMemberPolicy::Reject).map_err(|error| ImportError::Text(refused(error.to_string())))?;
            deserialize_json_value(&document).map_err(ImportError::Text)
        }""")
next_source[editor_law] += r"""
#[test]
fn native_json_routes_preserve_values_and_reject_duplicate_members() {
    use semio_framework_pack_json::{JsonMemberPolicy, Value, parse, to_json_string};
    let baseline = include_str!("../../../🧪️tests/🧫️fixtures/🏛️bestest-600/🔋️model.json");
    let cases = parse(include_str!("native-json-route.json"), JsonMemberPolicy::Reject).unwrap();
    for row in cases.as_array().unwrap() {
        let field = |key| row.get(key).and_then(Value::as_str).unwrap();
        let label = field("label");
        let model = baseline.replacen(r#""name":"BESTEST 600""#, field("nameMember"), 1)
            .replacen(r#""north_axis_deg":0.0"#, &format!(r#""north_axis_deg":{}"#, field("axis")), 1);
        let document = format!(r#"{{"schema":"energy.model","model":{model},"referencedModel":null,"weatherLink":null,"portableWeather":null}}{}"#, field("suffix"));
        let direct = semio_s_artifact_energy_model_import::json::deserialize_bytes(document.as_bytes());
        let selected = semio_s_artifact_energy_model_import::any::deserialize_json(document.as_bytes());
        let opened = <EnergyModelEditor as ArtifactEditor>::decode_natural_file(document.as_bytes());
        if let Some(name) = row.get("expectedName").and_then(Value::as_str) {
            let exact = to_json_string(&opened.expect(label));
            assert_eq!(to_json_string(&direct.expect(label)), exact, "{label}");
            assert_eq!(to_json_string(&selected.expect(label).value), exact, "{label}");
            let decoded = parse(&exact, JsonMemberPolicy::Reject).unwrap();
            let model = decoded.get("model").unwrap();
            assert_eq!(model.get("name").and_then(Value::as_str), Some(name), "{label}");
            let north = model.get("site").and_then(|site| site.get("north_axis_deg")).and_then(Value::as_f64);
            assert_eq!(north, row.get("expectedNorth").and_then(Value::as_f64), "{label}");
        } else {
            assert!(direct.is_err() && selected.is_err() && opened.is_err(), "{label}");
        }
    }
}
"""

assert fixture.is_file()
for path in paths:
    assert path.read_text() == old[path], path
for path in paths:
    path.write_text(next_source[path])
    print(hashlib.sha256(path.read_bytes()).hexdigest(), path)
