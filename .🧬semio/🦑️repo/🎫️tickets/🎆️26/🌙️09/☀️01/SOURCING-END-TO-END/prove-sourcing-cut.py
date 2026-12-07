"""🔏️ Prove Cargo locks in one exact retained Sourcing cut."""
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
from tempfile import NamedTemporaryFile

TICKET = Path(__file__).resolve().parent
SNAPSHOTS = Path.cwd() / "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"

def main(name):
    validation = runpy.run_path(str(TICKET / "launch-retained-sourcing.py"))
    prefix = validation["path_prefix"](name)
    cut, root = validation["verify_held_cut"](json.loads(prefix.with_suffix(".log").read_bytes().splitlines()[-1]))
    script = "const [module,id,pid]=process.argv.slice(1);const {holdCheckoutSnapshotV1}=await import(module);await holdCheckoutSnapshotV1(process.cwd(),id,process.env,Number(pid));"
    subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", "-e", script, str(SNAPSHOTS), root.name, str(os.getpid())], check=True, timeout=60)
    targets = validation["locked_targets"](root)
    with NamedTemporaryFile("w", dir=prefix.parent, delete=False) as receipt:
        json.dump({"sourceCutDigest": cut["digest"], "targets": targets}, receipt)
        receipt.flush()
        os.fsync(receipt.fileno())
    try:
        os.link(receipt.name, prefix.with_suffix(".preflight.json"))
    finally:
        os.unlink(receipt.name)
    print(json.dumps({"cut": cut["digest"], "packages": [row["packages"] for row in targets]}), flush=True)

if __name__ == "__main__":
    main(*sys.argv[1:])
