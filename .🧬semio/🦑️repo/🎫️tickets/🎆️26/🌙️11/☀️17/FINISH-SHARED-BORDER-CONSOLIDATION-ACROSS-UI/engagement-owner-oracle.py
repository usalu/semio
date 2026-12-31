"""🪟 Check the native engagement routing helper against independent SQLite decisions."""
import json
import sqlite3
import subprocess
import sys
import tempfile
from pathlib import Path

ticket = Path(__file__).parent
root = Path.cwd() / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging"
cases = json.loads((ticket / "engagement-owner-cases.json").read_text())

def extract(path, name):
    source = (root / path).read_text()
    start = source.index("fn " + name + "(")
    end = source.index("{", start)
    depth = 1
    while depth:
        end += 1
        depth += (source[end] == "{") - (source[end] == "}")
    return source[start:end + 1]

route = extract("🖐️pointer/🖱️pointer-input/♿️access-and-routing/🦀️.rs", "scope_engagement_action")
scope = extract("🪝️window-actions/🔖️identity-and-types/🦀️.rs", "scope_action_to_window")
def value(item):
    return "None" if item is None else "Some(" + json.dumps(item) + ")"
rows = ",".join("(" + ",".join((json.dumps(row["controller"]), str(row["local"]).lower(), value(row["window"]))) + ")" for row in cases)
program = """
mod semio_framework_value {
    #[derive(Clone)] pub enum DslValue { Object(Vec<(String, DslValue)>), String(String) }
    impl DslValue {
        pub fn get(&self, key: &str) -> Option<&Self> { match self { Self::Object(rows) => rows.iter().find(|(name, _)| name == key).map(|(_, value)| value), _ => None } }
        pub fn as_str(&self) -> Option<&str> { match self { Self::String(value) => Some(value), _ => None } }
    }
}
use semio_framework_value::DslValue;
struct ActionDescriptor { controller_id: String, args: Option<DslValue> }
""" + scope + "\n" + route + """
fn main() {
    for (controller, local, existing) in [""" + rows + """] {
        let mut fields = vec![("value".into(), DslValue::String("kept".into()))];
        if let Some(window) = existing { fields.push(("windowId".into(), DslValue::String(window.into()))); }
        let mut action = ActionDescriptor { controller_id: controller.into(), args: Some(DslValue::Object(fields)) };
        let owner = match scope_engagement_action(&mut action, "guest::pane", "app", "guest", 7, local) {
            Ok(Some((plugin, id))) => format!("{plugin}:{id}"), Ok(None) => "system".into(), Err(_) => "error".into(),
        };
        let window = action.args.as_ref().and_then(|v| v.get("windowId")).and_then(DslValue::as_str).unwrap_or("-");
        let value = action.args.as_ref().and_then(|v| v.get("value")).and_then(DslValue::as_str).unwrap_or("-");
        println!("{owner}|{window}|{value}");
    }
}
"""
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as directory:
    binary = Path(directory) / ("engagement.exe" if sys.platform == "win32" else "engagement")
    rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
    subprocess.run([rustc, "--edition=2021", "-o", str(binary), "-"], input=program, text=True, check=True)
    actual = subprocess.check_output([str(binary)], text=True).splitlines()

db = sqlite3.connect(":memory:")
expected = []
for row in cases:
    owner, window = db.execute("""
        SELECT CASE WHEN ?1 = 'app' AND ?2 AND ?3 IS NOT NULL AND ?3 != 'guest::pane' THEN 'error'
                    WHEN ?1 = 'app' THEN 'guest:7' WHEN ?1 = 'framework' THEN 'system' ELSE 'error' END,
               CASE WHEN ?1 = 'app' AND ?2 AND ?3 IS NULL THEN 'guest::pane' ELSE COALESCE(?3, '-') END
    """, (row["controller"], row["local"], row["window"])).fetchone()
    assert (owner, None if window == "-" else window) == (row["owner"], row["resultWindow"])
    expected.append(f"{owner}|{window}|kept")
assert actual == expected, (actual, expected)
print(f"{len(cases)} engagement owner cases matched SQLite and retained arguments")
