"""📡️ Exercises the graph worker through the frozen CLI dispatcher and authoritative wire schema."""
import json
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
root = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
schema_file = next(root.glob("🧰*/🛍*/🦑*/🔨*/📚*/🏗*build/🕸*graph/🕰*generations/📖*documents/*worker/*.json"))
policy = json.loads(schema_file.read_text())["definitions"]["Policy"]["const"]
binary = Path(sys.argv[1]).resolve(strict=True)
missing = ticket / "🗑️generated" / "absent-current-catalogue-store"
assert not missing.exists()
request = {"version": policy["version"], "subject": "projects", "presentation": "names", "backend": "directory",
           "image": str(missing), "namespace": str(missing), "workspace": str(root), "implementationRows": [["stamp", "inference", "source/1"]],
           "capacityBytes": 1, "filesystemBytes": 1, "artifactBytes": 1}
for value, expected in [(1, 75), (1.0, 75), (0.25, 2), (-1, 2)]:
    result = subprocess.run([binary, policy["argument"]], input=json.dumps({**request, "capacityBytes": value}),
                            text=True, capture_output=True, timeout=12)
    assert (result.returncode, result.stdout, result.stderr) == (expected, "", ""), (value, result)
for rows in [[["future", "file", "x"]], [["digest", "file", "no-digest"]], [["stamp", "", "x"]]]:
    refusal = subprocess.run([binary, policy["argument"]], input=json.dumps({**request, "implementationRows": rows}),
                             text=True, capture_output=True, timeout=12)
    assert (refusal.returncode, refusal.stdout, refusal.stderr) == (2, "", "")
print("Seven public dispatch, numeric and implementation fact admission cases passed.")
