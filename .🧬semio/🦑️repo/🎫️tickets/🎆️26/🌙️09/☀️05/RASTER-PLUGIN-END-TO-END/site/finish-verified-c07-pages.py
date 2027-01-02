"""📦️ Stage the exact pinned Raster distribution after its official build and input checks."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time

sys.dont_write_bytecode = True
from raster_registered_recovery import recover_candidate

workspace = Path.cwd()
ticket = Path(__file__).parent.parent
generated = ticket / "🗑️generated"
arguments = sys.argv[1:]
recovery = None
if len(arguments) >= 2 and arguments[-2].startswith("--retained-candidate=") and arguments[-1].startswith("--owner-log="):
    recovery = arguments[-2].split("=", 1)[1], Path(arguments[-1].split("=", 1)[1])
    arguments = arguments[:-2]
if len(arguments) not in (7, 9):
    raise SystemExit("Provide a complete optional frontend source selection")
log, stamp, source, cache, checkout = map(Path, arguments[:5])
cut, wasm = arguments[5:7]
frontend, frontend_digest = (Path(arguments[7]), arguments[8]) if len(arguments) == 9 else (source, cut)
if not re.fullmatch(r"[a-f0-9]{64}", frontend_digest) or (len(arguments) == 9 and json.loads((frontend / ".snapshot.json").read_text())["digest"] != frontend_digest):
    raise SystemExit("Exact managed Raster frontend source required")

if not all(re.fullmatch(r"[a-f0-9]{64}", digest) for digest in (cut, wasm)):
    raise SystemExit("Full component source and Wasm SHA-256 digests are required")

def run(*args, env=None):
    subprocess.run(["repo", *map(str, args)], check=True, env=env)

def json_file(path):
    return json.loads(path.read_text(encoding="utf-8"))

def completed_distribution(contents: str) -> str | None:
    """🚦 Wait for the registered site owner to finish after announcing its output."""
    distribution = None
    finished = None
    lines = contents.splitlines()
    owner = next((match[1] for line in lines[:8] if (match := re.match(r"^Run (\S+): output and log ", line))), None)
    for line in lines:
        if owner and re.match(rf"^Run {re.escape(owner)} ended with exit code [1-9]", line):
            raise SystemExit("The official Raster site build failed")
        if line.startswith("Local site raster: "):
            distribution = line.removeprefix("Local site raster: ").strip()
            finished = None
        if distribution and line.startswith("[script] {") and line.endswith("}"):
            try:
                event = json.loads(line.removeprefix("[script] "))
            except json.JSONDecodeError:
                continue
            if (event.get("owner"), event.get("command"), event.get("stage")) == ("workspace-root", "dev", "complete"):
                finished = distribution
        if finished and line == f"Verified private Raster browser distribution {Path(finished).resolve()}":
            return finished
    return None

if recovery:
    receipt_digest, owner_log = recovery
    distribution = recover_candidate(log, owner_log, generated, frontend_digest, receipt_digest)
    print(f"Recovered registered Raster distribution {receipt_digest} at {distribution}", flush=True)
else:
    idle_limit = 1800
    deadline = time.monotonic() + idle_limit
    observed = None
    while time.monotonic() < deadline:
        if log.exists():
            facts = log.stat()
            marker = facts.st_size, facts.st_mtime_ns
            if marker != observed:
                observed = marker
                deadline = time.monotonic() + idle_limit
                completed = completed_distribution(log.read_text(encoding="utf-8", errors="replace"))
                if completed is not None:
                    distribution = Path(completed).resolve(strict=True)
                    break
        time.sleep(5)
    else:
        raise SystemExit("The Raster site proof provided no new output within the inactivity window")
    print(f"Official Raster distribution {distribution}", flush=True)

run("tools", "exec", "--light", "bun", "--", ticket / "site/source-parity.ts", frontend, "--frozen", f"--check={stamp}")
run("tools", "exec", "--light", "python", "--", ticket / "site/verify-raster-component-cut.py", source, cache, cut)
module = distribution / "🔌️plugin-modules/🖨️raster"
authority = json_file(cache / "modules/🖨️raster/🧾️receipt.json")
if authority.get("wasmSha256") != wasm:
    raise SystemExit("Native Raster receipt has a different Wasm digest")
if json_file(module / "🧾️receipt.json") != authority:
    raise SystemExit("Raster distribution receipt differs from the native receipt")
if json_file(module / "🧾️transpile.json").get("optimization") != "applied":
    raise SystemExit("Raster distribution does not attest Wasm optimization")

capture_name = stamp.name.replace("raster-interface-", "raster-provenance-", 1)
capture = (generated / capture_name).read_bytes()
source_proof = json.loads(capture)
if (source_proof.get("componentSource") != cut
        or source_proof.get("frontendSource", cut) != frontend_digest
        or (frontend_digest != cut and f"Frozen browser frontend compiled from {frontend_digest}" not in log.read_text(encoding="utf-8", errors="replace").splitlines())
        or source_proof.get("treeDigest") != source_proof.get("snapshotInterfaceDigest")
        or source_proof.get("differing") != []):
    raise SystemExit("Raster frontend stamp does not identify the exact frozen sources")
pending = generated / "raster-provenance.pending.json"
pending.write_bytes(capture)
pending.replace(generated / "raster-provenance.json")
promotion = recovery[0] if recovery else distribution.parent.name
if not re.fullmatch(r"[a-f0-9]{64}", promotion):
    raise SystemExit("A registered site promotion digest is required")
env = dict(os.environ, CARGO_NET_OFFLINE="true", npm_config_offline="true", RASTER_EDIT_PHASES="1", RASTER_PROMOTION_RECEIPT=promotion, RASTER_PHASE_CAPACITY="1")
env.pop("RASTER_SCENARIOS", None)
run("tools", "exec", "--light", "bun", "--", ticket / "site/raster-release-inventory.ts",
    source, workspace, f"--component-module={module}", f"--distribution={distribution}",
    f"--engine-packages={cache / 'wasm-packages'}", f"--component-source={cut}", env=env)
run("tools", "exec", "--light", "bun", "--", ticket / "site/stage-raster-pages.ts",
    distribution, checkout, env=env)
