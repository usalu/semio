"""Run the actual Rust payload laws using compatible retained release libraries."""
import json
from pathlib import Path
import subprocess
import sys

log, generated, source = map(lambda value: Path(value).resolve(), sys.argv[1:])
dependencies = set()
selected = {}
required = {"semio_framework_replication_codec", "serde_json"}
with log.open(encoding="utf-8") as lines:
    for line in lines:
        if not line.startswith('{"reason":"compiler-artifact"'):
            continue
        row = json.loads(line)
        name = row["target"]["name"]
        for filename in row["filenames"]:
            artifact = Path(filename)
            if not artifact.is_file() or artifact.suffix not in (".rlib", ".rmeta", ".dylib", ".so", ".dll"):
                continue
            dependencies.add(artifact.parent)
            if name in required and artifact.suffix == ".rlib":
                selected.setdefault(name, artifact)

if selected.keys() != required:
    raise SystemExit("Required retained compiler libraries were not found")

generated.mkdir(parents=True, exist_ok=True)
binary = generated / ("replay-wire-test.exe" if sys.platform == "win32" else "replay-wire-test")
args = generated / "replay-wire-rustc.args"
arguments = ["--test", "--crate-name", "raster_replay_wire_test", "--edition=2021", str(source), "-o", str(binary)]
for path in sorted(dependencies):
    arguments.extend(["-L", f"dependency={path}"])
for name, artifact in selected.items():
    arguments.extend(["--extern", f"{name}={artifact}"])
args.write_text("\n".join(arguments) + "\n", encoding="utf-8")
subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", f"@{args}"], check=True)
subprocess.run(["repo", "capacity", "run", "--memory=512", "--cpu=1", "--", str(binary)], check=True)
