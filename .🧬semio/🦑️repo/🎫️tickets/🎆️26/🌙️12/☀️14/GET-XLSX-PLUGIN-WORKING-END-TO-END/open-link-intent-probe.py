"""🪪 Validate the actual intent parser against neutral cases."""
import json
import subprocess
from pathlib import Path
here = Path(__file__).parent
scope = {"__file__": str(here / "hyperlink-source-probe.py")}
exec((here / "hyperlink-source-probe.py").read_text().split("rust = ")[0], scope)
base, q = scope["base"], scope["q"]
model = scope["model"] + r"""
#[derive(Clone)] enum DslValue { Number(u64), String(String), Object(Vec<(String, DslValue)>) }
impl DslValue {
 fn as_object(&self)->Option<&[(String,DslValue)]>{if let Self::Object(v)=self{Some(v)}else{None}}
 fn as_str(&self)->Option<&str>{if let Self::String(v)=self{Some(v)}else{None}}
 fn as_u64(&self)->Option<u64>{if let Self::Number(v)=self{Some(*v)}else{None}}
}
#[derive(Debug)] struct Fault;
impl From<&str> for Fault { fn from(_: &str)->Self{Self} }
"""
source = (base / "📌️worksheet-pin/open-link.rs").read_text()
source = source[source.index("/// 🪪️ A click"): ]
source = source[:source.index("/// 🔗️ Declares")]+source[source.index("/// 📥 Parses"): ]
source = source.replace("#[derive(Clone, Debug, PartialEq, Eq, ToValue, FromValue, semio_framework_value::RetireOwned)]", "#[derive(Clone, Debug, PartialEq, Eq)]").replace('# [value(rename_all = "camelCase")]'.replace("# ", "#"), "")
fixture = json.loads((base / "📌️worksheet-pin/🧪️tests/open-link-intent.json").read_text())
checks = []
for case in fixture["cases"]:
    fields=[]
    for key,value in case["intent"].items():
        val = f"DslValue::Number({value})" if isinstance(value, int) else f"DslValue::String({q(value)}.into())"
        fields.append(f"({q(key)}.into(), {val})")
    checks.append(f"assert_eq!(intent::parse(Some(&DslValue::Object(vec![{','.join(fields)}]))).is_ok(), {str(case['valid']).lower()}, {q(case['name'])});")
checks.append('assert!(intent::parse(Some(&DslValue::Object(vec![("instance".into(), DslValue::Number(1)), ("revision".into(), DslValue::String("a".repeat(64))), ("window".into(), DslValue::String("x".into())), ("sheet".into(), DslValue::String("r".into())), ("sheet".into(), DslValue::String("r".into()))]))).is_err());')
checks.append('let parsed = intent::parse(Some(&DslValue::Object(vec![("instance".into(), DslValue::Number(1)), ("revision".into(), DslValue::String("ab".repeat(32))), ("window".into(), DslValue::String("x".into())), ("sheet".into(), DslValue::String("r".into())), ("sheetName".into(), DslValue::String("Sheet 1".into())), ("source".into(), DslValue::String("XFD1048576".into()))]))).unwrap(); assert_eq!(parsed.revision_bytes(), Some([0xab; 32]));')
window_fixture = json.loads((base / "📌️worksheet-pin/🧪️tests/open-link-window.json").read_text())
for case in window_fixture["cases"]:
    opt = lambda value: "None" if value is None else f"Some({q(value)})"
    windows = ",".join(f"({q(item[0])},{q(item[1])})" for item in case["windows"])
    revision = ",".join(str(byte) for byte in bytes.fromhex(case["revision"]))
    expected = {"pinned":"Some(intent::WindowSelection::Pinned)","navigator":"Some(intent::WindowSelection::Navigator)","default":"Some(intent::WindowSelection::WorkbookDefault)","reject":"None"}[case["expected"]]
    checks.append(f'{{ let intent = intent::OpenLinkIntent {{ instance: 7, revision: "a".repeat(64), window: "grid".into(), sheet: "rId1".into(), sheet_name: "Sheet 1".into(), source: "A1".into() }}; assert_eq!(intent.authenticate_window({case["instance"]}, [{revision}], {opt(case["window"])}, [{windows}].into_iter(), {opt(case["config"])}, {opt(case["pin"])}, {opt(case["navigator"])}), {expected}, {q(case["name"])}); }}')
projection = scope["source"]
rust = "\n".join([scope["preamble"], model, scope["helpers"].replace(scope["scope"]["model"],"XmlNode"), scope["letters"], "mod projection { use super::*;", projection[projection.index("const TRANSITIONAL_HYPERLINK"):], "}", "mod intent { use super::*; use projection::{self as hyperlink, Area};", source, "}", "fn main() {", "\n".join(checks), "}"])
out = here / "🗑️generated"
out.mkdir(exist_ok=True)
generated = out / "open-link-intent.rs"
generated.write_text(rust)
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
subprocess.run([rustc, "--edition=2024", "-Awarnings", "-o", out / "open-link-intent", generated], check=True)
subprocess.run([out / "open-link-intent"], check=True)
print(f"{len(checks)} actual-source intent cases passed")
