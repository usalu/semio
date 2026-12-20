from pathlib import Path
import json
import subprocess
import sys
import tempfile

status, ticket, rustc = map(Path, sys.argv[1:])
fixture = json.loads((status / "🧪️tests/arguments.json").read_text())
route = status.resolve() / "arguments.rs"
lines = [f"#[path={json.dumps(str(route), ensure_ascii=False)}] mod arguments;",
         "use arguments::{status_arguments,Mode};",
         "fn main() {"]
for row in fixture:
    modes = {"charges": "Charges", "summary": "Summary", "pressureHistory": "PressureHistory"}
    mode = next((name for key, name in modes.items() if row.get(key)), None)
    if mode is None and isinstance(row.get("json"), bool):
        mode = "Json" if row["json"] else "Text"
    expected = f"Some(Mode::{mode})" if mode else "None"
    args = ",".join(json.dumps(word, ensure_ascii=False) for word in row["args"])
    label = json.dumps(row["name"], ensure_ascii=False)
    lines.append(f"assert_eq!(status_arguments(&[{args}].map(String::from)),{expected},{label});")
lines.append("}")
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="charge-mode-", dir=generated) as scratch:
    scratch = Path(scratch)
    driver = scratch / "driver.rs"
    driver.write_text("\n".join(lines) + "\n")
    output = scratch / ("probe.exe" if sys.platform == "win32" else "probe")
    subprocess.run([rustc, "--edition=2021", driver, "-o", output], check=True)
    subprocess.run([output], check=True, timeout=5)
print(f"Native status argument parser passed {len(fixture)} authored cases")
