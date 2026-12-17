import json
from pathlib import Path
import subprocess
import sys
import tempfile

command = Path(sys.argv[1]).resolve()
source = (command / "🦀️.rs").read_text()
cases = json.loads((command / "📋️status/🧪️tests/arguments.json").read_text())
start = source.index("fn status_arguments(")
end = source.index("\n}", start) + len("\n}")
assert "fn " not in source[start+len("fn "):end]
artifact_root = Path(__file__).parent / "🗑️generated"
with tempfile.TemporaryDirectory(prefix="capacity-arguments-", dir=artifact_root) as tmp:
    path = Path(tmp) / "probe.rs"
    output = Path(tmp) / "probe"
    checks = []
    for case in cases:
        args = ", ".join(json.dumps(arg, ensure_ascii=False) + ".to_owned()" for arg in case["args"])
        expected = {None:"None", True:"Some(true)", False:"Some(false)"}[case["json"]]
        checks.append(f"assert_eq!(status_arguments(&[{args}]), {expected}, {{:?}},"
                      + json.dumps(case["name"]) + ");")
    checks = [line.replace(", {:?},", ', "{:?}",') for line in checks]
    path.write_text(source[start:end] + "\nfn main(){\n" + "\n".join(checks) + "\n}\n")
    result = subprocess.run([sys.argv[2], "--edition=2024", str(path), "-o", str(output)])
    if result.returncode:
        sys.exit(result.returncode)
    result = subprocess.run([str(output)])
    if result.returncode:
        sys.exit(result.returncode)
print(f"{len(cases)} exact native status argument cases passed.")
