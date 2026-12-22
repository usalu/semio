from pathlib import Path
import json
import os
import subprocess

root = Path(__file__).resolve().parents[7]
ticket = Path(__file__).resolve().parent
source = root / "✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/📤️glb-preview/🦀️.rs"
fixture = root / "✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/🧪️tests/🧫️fixtures/🧊️glb-preview/🔣️.json"
text = source.read_text()
start = text.index("pub(super) fn select")
end = text.index("\n}\n", start) + 2
function = text[start:end].replace("pub(super) fn", "fn", 1)
def literal(value):
    return json.dumps(value, ensure_ascii=False)
assertions = []
for case in json.loads(fixture.read_text())["cases"]:
    handles = ",".join(f"({literal(a)}.into(),{literal(b)}.into())" for a, b in case["handles"])
    expected = "None" if case["selected"] is None else f"Some({literal(case['selected'])})"
    assertions.append(f"assert_eq!(select({case['phase']},{literal(case['active'])},{literal(case['key'])},&[{handles}]),{expected});")
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
program = generated / "glb-selection.rs"
binary = generated / "glb-selection"
program.write_text(function + "\nfn main(){\n" + "\n".join(assertions) + "\n}\n")
subprocess.run([os.environ.get("RUSTC", "rustc"), "--edition=2021", str(program), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
print(f"GLB selection: {len(assertions)} fixture cases passed")
