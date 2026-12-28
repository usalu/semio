"""🧪️ Runs the Puzzle editor geometry projection after the current native registry test."""

import json
import os
from pathlib import Path
import subprocess
import sys
from time import monotonic, sleep

PREREQUISITE = Path(".cache/f/runs/20261228T012319030Z-24916-160maq/run.json")
MANIFEST = "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml"


def main():
    """📦️ Reuses the same managed prototype cache for the actual editor test."""
    prerequisite = Path(f".cache/f/runs/{sys.argv[1]}/run.json") if len(sys.argv) > 1 else PREREQUISITE
    test = sys.argv[2] if len(sys.argv) > 2 else "block5d_geometry_projection_moves_exact_rows_and_withholds_partial_catalogs"
    manifest = sys.argv[3] if len(sys.argv) > 3 else MANIFEST
    last_report = monotonic()
    while True:
        status = json.loads(prerequisite.read_bytes())
        if status["state"] in {"finished", "failed", "cancelled", "canceled"}:
            print(f"Native prerequisite ended with {status.get('exitCode')}", flush=True)
            break
        if status["state"] != "running":
            raise RuntimeError(f"Unknown registry run state in {prerequisite}")
        try:
            os.kill(status["pid"], 0)
        except ProcessLookupError:
            print("Native prerequisite process exited", flush=True)
            break
        if monotonic() - last_report >= 300:
            print(f"Native prerequisite still active: {prerequisite.parent.name}", flush=True)
            last_report = monotonic()
        sleep(15)

    environment = {**os.environ, "SEMIO_OFFLOAD": "never"}
    environment.pop("SEMIO_REPO_SEAL", None)
    subprocess.run([
        "repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1",
        "--", "test", "--manifest-path", manifest, "--lib",
        test,
    ], check=True, env=environment)


if __name__ == "__main__":
    main()
