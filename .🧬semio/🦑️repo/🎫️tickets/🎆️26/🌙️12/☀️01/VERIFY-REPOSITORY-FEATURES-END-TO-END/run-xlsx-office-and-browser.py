"""🧪 Build the Office browser guest and replay a digest-pinned XLSX matrix."""

import json
from pathlib import Path
import subprocess
import sys

ticket = Path(sys.argv[1])
generated = ticket / "🗑️generated"
name = Path(sys.argv[2]).name if len(sys.argv) > 2 else "xlsx-office-partitioned-dec02.log"
with (generated / name).open("w", encoding="utf-8") as log:
    status = subprocess.run(["repo", "./📜️script.ts", "components", "iterate", "stdio-office", "--snapshot-sources"], stdout=log, stderr=subprocess.STDOUT).returncode
if status != 0:
    raise SystemExit(f"Office iteration failed with status {status}")

replay = ["repo", "tools", "exec", "--light", "python", "--", "-B", str(ticket / "xlsx-replay.py")]
witness = subprocess.run([*replay, "--publication-check"], capture_output=True, text=True)
(generated / "xlsx-publication-witness-final.json").write_text(witness.stdout, encoding="utf-8")
if witness.stderr:
    print(witness.stderr, file=sys.stderr, end="", flush=True)
if witness.returncode != 0:
    raise SystemExit(f"Office publication check failed with status {witness.returncode}")
publication = json.loads(witness.stdout)
digest = publication["core_sha256"]
print(f"Published Office core {digest}; source coverage verified", flush=True)
raise SystemExit(subprocess.run(["repo", "capacity", "run", "--memory=2048", "--lang=en", "--", *replay, "--shared-capacity", "--core-sha256", digest, "--sealed-source-tree", publication["source_tree_sha256"], "--strict-marketplace", "--escaped-text", "--phonetic", "--clear-shared-formula-master", "--array-formula", "--array-clipboard"]).returncode)
