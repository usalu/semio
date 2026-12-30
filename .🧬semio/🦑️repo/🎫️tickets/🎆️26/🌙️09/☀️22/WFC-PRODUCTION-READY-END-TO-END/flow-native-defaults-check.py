from pathlib import Path
import json, re, sqlite3
root = Path(__file__).resolve().parents[7]
base = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧬️schema/📸️snapshot"
source = (base / "🧱️document-model/🦀️.rs").read_text()
constants = (base / "🎚️slider-parameters-and-preview-content/🦀️.rs").read_text()
fixture = json.loads(Path(__file__).with_name("flow-native-defaults.json").read_text())
db = sqlite3.connect(":memory:")
for row in fixture["text"]:
    pattern = r'\#\[value\(default_text = "([^"]*)", default_controlled = "[^"]+"\)\]\s*' + r'(?:pub )?' + row["field"] + r': String'
    values = re.findall(pattern, source)
    assert values == [row["value"]], (row, values)
    assert db.execute("select json_extract(?,'$.value')", (json.dumps(row),)).fetchone()[0] == values[0]
for row in fixture["scalar"]:
    match = re.search(r'(?:pub\(super\) )?const fn ' + row["function"] + r'\(\) -> (?:f64|bool) \{\s*([^\s}]+)', source)
    assert match, row
    value = match.group(1)
    if value.startswith("FLOW_"):
        value = re.search(r'pub const ' + value + r': f64 = ([0-9.]+);', constants).group(1)
    actual = json.loads(value)
    assert actual == row["value"] == db.execute("select json_extract(?,'$.value')", (json.dumps(row),)).fetchone()[0]
print("Flow native defaults match neutral fixture and SQLite")
