"""🗜️ Compile the held PSD compression boundary against real descriptor-lane dependencies."""
import argparse
import json
from pathlib import Path
import subprocess


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("snapshot", type=Path)
parser.add_argument("descriptor_log", type=Path)
parser.add_argument("result", type=Path)
args = parser.parse_args()
snapshot = args.snapshot.resolve(strict=True)
result = args.result.resolve()
ticket = Path(__file__).resolve().parent
result.relative_to(ticket / "🗑️generated")
source = snapshot / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🗜️compression/🦀️.rs"
metadata = json.loads((snapshot / ".snapshot.json").read_text(encoding="utf-8"))
names = {"semio_framework_deflate", "semio_framework_value"}
libraries = {}
search = set()
with args.descriptor_log.open(encoding="utf-8") as entries:
    for line in entries:
        if not line.startswith('{"reason":"compiler-artifact"') or not line.rstrip().endswith("}"):
            continue
        entry = json.loads(line)
        name = entry["target"]["name"]
        for filename in entry["filenames"]:
            artifact = Path(filename)
            if artifact.suffix in (".rlib", ".rmeta", ".dylib") and artifact.is_file():
                search.add(artifact.parent)
                if name in names and artifact.suffix == ".rlib" and str(snapshot) in entry["package_id"]:
                    libraries[name] = artifact
if libraries.keys() != names:
    raise SystemExit("The held descriptor lane has not produced both real dependency rlibs")
command = [
    "repo", "tools", "exec", "--light", "rustc", "--",
    "--edition=2021", "--crate-name=semio_s_artifact_stdio_psd_compression",
    "--crate-type=rlib", "--emit=metadata", str(source), "-o", str(result),
]
for directory in sorted(search):
    command.extend(("-L", f"dependency={directory}"))
for name, artifact in sorted(libraries.items()):
    command.extend(("--extern", f"{name}={artifact}"))
print("Held component source", metadata["digest"], flush=True)
for name, artifact in sorted(libraries.items()):
    print(name, artifact, flush=True)
subprocess.run(command, check=True)
print("Compiled held PSD compression source to", result, flush=True)
