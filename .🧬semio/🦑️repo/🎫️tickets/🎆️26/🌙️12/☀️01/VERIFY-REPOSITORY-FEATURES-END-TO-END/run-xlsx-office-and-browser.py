"""🧪 Build the Office browser guest and replay a digest-pinned XLSX matrix."""

import json
from pathlib import Path
import subprocess
import sys

ticket = Path(sys.argv[1])
generated = ticket / "🗑️generated"
name = Path(sys.argv[2]).name if len(sys.argv) > 2 else "xlsx-office-partitioned-dec02.log"
generated.mkdir(parents=True, exist_ok=True)
python = ["repo", "tools", "exec", "--light", "python", "--", "-B"]
replay = [*python, str(ticket / "xlsx-replay.py")]
matrix = ["--strict-marketplace", "--escaped-text", "--phonetic", "--clear-shared-formula-master", "--array-formula", "--array-clipboard", "--sheet-removal"]
setup = subprocess.run([*python, str(ticket / "restore-xlsx-schema-inputs.py")]).returncode
if setup != 0:
    raise SystemExit(f"XLSX schema setup failed with status {setup}")
inputs = subprocess.run([*replay, "--inputs-only", *matrix]).returncode
if inputs != 0:
    raise SystemExit(f"XLSX input schema validation failed with status {inputs}")

with (generated / name).open("w", encoding="utf-8") as log:
    status = subprocess.run(["repo", "./📜️script.ts", "components", "iterate", "stdio-office", "--snapshot-sources"], stdout=log, stderr=subprocess.STDOUT).returncode
if status != 0:
    raise SystemExit(f"Office iteration failed with status {status}")

def live_publication(stage, output):
    """🔏 Record the exact Office publication and require current source coverage."""
    witness = subprocess.run([*replay, "--publication-check"], capture_output=True, text=True)
    (generated / output).write_text(witness.stdout, encoding="utf-8")
    if witness.stderr:
        print(witness.stderr, file=sys.stderr, end="", flush=True)
    if witness.returncode != 0:
        raise SystemExit(f"Office {stage}publication check failed with status {witness.returncode}")
    return json.loads(witness.stdout)


publication = live_publication("", "xlsx-publication-witness-final.json")
digest = publication["core_sha256"]
print(f"Published Office core {digest}; source coverage verified", flush=True)
command = ["repo", "capacity", "run", "--memory=2048", "--lang=en", "--", *replay, "--shared-capacity", "--core-sha256", digest, "--sealed-source-tree", publication["source_tree_sha256"], *matrix]
result = subprocess.run(command).returncode
if result != 0:
    raise SystemExit(result)
final = live_publication("final ", "xlsx-publication-witness-after-replay.json")
if final != publication:
    raise SystemExit("Office publication changed during browser replay")
raise SystemExit(0)
