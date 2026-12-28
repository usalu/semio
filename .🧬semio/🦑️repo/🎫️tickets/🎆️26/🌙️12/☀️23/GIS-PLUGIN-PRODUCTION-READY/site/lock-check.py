"""🔒️ Validates the live Hub lock through the registered local Cargo resolver."""
import json
import os
from pathlib import Path
import subprocess

out = Path(__file__).resolve().parent.parent / "🗑️generated" / "site"
out.mkdir(exist_ok=True)
stdout = out / "hub-locked-metadata.jsonl"
stderr = out / "hub-locked-metadata.log"
env = {**os.environ, "SEMIO_OFFLOAD": "never"}
args = ["repo", "cargo", "--store=shared", "--configuration=release", "--parallelism=1", "--language=en",
        "--", "metadata", "--offline", "--locked", "--format-version", "1", "--manifest-path", "🌎️hub/Cargo.toml"]
with stdout.open("wb") as result, stderr.open("wb") as logs:
    run = subprocess.run(args, env=env, stdout=result, stderr=logs)
if run.returncode:
    print("\n".join(stderr.read_text(encoding="utf-8", errors="replace").splitlines()[-25:]))
    print("\n".join(stdout.read_text(encoding="utf-8", errors="replace").splitlines()[-10:])[:4000])
    raise SystemExit(run.returncode)
with stdout.open(encoding="utf-8") as results:
    for line in results:
        if not line.startswith('{"packages"'):
            continue
        data = json.loads(line)
        print(f"Validated locked Hub graph with {len(data['packages'])} packages and {len(data['workspace_members'])} workspace members")
        break
    else:
        raise SystemExit("Missing Cargo metadata result")
