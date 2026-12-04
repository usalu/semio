"""📋 Verify physical native Products planning against neutral decisions and Python ordering."""
import json
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
repo = next(parent for parent in ticket.parents if (parent / "Cargo.toml").is_file())
build = repo / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
fixture = json.loads((build / "🔧️tools/🐙️semio/🗄️store/🗑️reset/🧪️tests/🔣️.json").read_bytes())
wire = json.loads((build / "🕸️graph/🔍️projection/📡️worker/🔣️.json").read_bytes())
gate = Path(sys.argv[1]).resolve(strict=True)
command = [gate, wire["definitions"]["Worker"]["const"]["argument"]]
cases = fixture["cases"]
for name, changes in (
    ("JSON integral numeric version", {"version":1.0}),
    ("extra scope authority", {"partition":"/somewhere"}),
):
    base = cases[1]
    cases.append({"name":name, "request":{**base["request"], **changes},
                  **({"plan":base["plan"]} if "version" in changes else {})})
for case in cases:
    request = case["request"]
    run = subprocess.run(command, input=json.dumps(request, ensure_ascii=False),
                         text=True, capture_output=True, timeout=8, cwd=ticket)
    if "plan" in case:
        rows = list(enumerate(request["rows"]))
        depth = lambda row: row[1]["path"].count("/")
        plan = dict(
            permissions=[index for index, row in sorted(rows, key=depth) if row["kind"] == "read-only-directory"],
            remove=[index for index, _ in sorted(rows, key=depth, reverse=True)],
        )
        expected = json.dumps({"version":1, "plan":plan}, separators=(",", ":"), sort_keys=True) + "\n"
        assert case["plan"] == plan and (run.returncode, run.stdout, run.stderr) == (0, expected, ""), (case["name"], run)
    else:
        assert (run.returncode, run.stdout, run.stderr) == (2, "", ""), (case["name"], run)
print(f"{len(cases)} native and Python oracle cases passed")
