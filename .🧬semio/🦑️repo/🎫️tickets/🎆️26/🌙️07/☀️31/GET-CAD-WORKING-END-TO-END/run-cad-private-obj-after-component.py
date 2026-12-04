"""⏩️ Run the corrected private CAD browser gate when its exact Wasm receipt arrives."""

import argparse
import json
from pathlib import Path
import re
import subprocess
import time

TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
RECEIPT = GENERATED / "cad-obj-frozen-component-receipt.json"


def wait_for_component(snapshot, build_log, timeout):
    deadline = time.monotonic() + timeout
    successful_exit = None
    while time.monotonic() < deadline:
        with build_log.open("rb") as log:
            log.seek(max(0, build_log.stat().st_size - 65536))
            tail = log.read().decode("utf-8", errors="replace")
        result = re.search(r"^repo cargo exit (-?\d+)\s*$", tail, re.MULTILINE)
        if result is not None:
            if int(result[1]) != 0:
                raise RuntimeError(f"Frozen Wasm build failed with exit {result[1]}")
            if RECEIPT.is_file():
                try:
                    receipt = json.loads(RECEIPT.read_text(encoding="utf-8"))
                except json.JSONDecodeError:
                    pass
                else:
                    if receipt["snapshot"] != snapshot or not re.fullmatch(r"[a-f0-9]{64}", receipt["sha256"]):
                        raise RuntimeError("The Wasm receipt does not identify this frozen build")
                    return receipt["sha256"]
            if successful_exit is None:
                successful_exit = time.monotonic()
            elif time.monotonic() - successful_exit > 120:
                raise RuntimeError("Cargo exited successfully without a valid component receipt")
        time.sleep(5)
    raise TimeoutError("The frozen component receipt did not arrive")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("snapshot")
    parser.add_argument("build_log", type=Path)
    args = parser.parse_args()
    digest = wait_for_component(args.snapshot, args.build_log, 21600)
    print("Frozen Wasm receipt ready", digest, flush=True)
    capacity = ["repo", "capacity", "run", "--lang=en"]
    stage = capacity + ["--memory=2048", "--cpu=1", "--", "repo", "tools", "exec", "--light", "bun", "--",
                        str(TICKET / "prepare-cad-private-instance.ts")]
    stage_log = GENERATED / "cad-obj-corrected-private-stage.log"
    with stage_log.open("x", encoding="utf-8") as output:
        subprocess.run(stage, stdout=output, stderr=subprocess.STDOUT, check=True)
    paths = re.findall(r"^Prepared private CAD instance (.+)$", stage_log.read_text(encoding="utf-8"), re.MULTILINE)
    if len(paths) != 1:
        raise RuntimeError("Exactly one prepared private instance is required")
    instance = Path(paths[0]).resolve(strict=True)
    if instance.name != "instance.json" or instance.parent.parent != GENERATED:
        raise RuntimeError("The private instance receipt is outside the ticket evidence root")
    print("Prepared CAD browser instance", instance, flush=True)
    run = capacity + ["--memory=3072", "--cpu=2", "--", "repo", "tools", "exec", "--light", "python", "--",
                      str(TICKET / "run-cad-obj-roundtrip.py"), digest, "--private-receipt", str(instance),
                      "--label", "private"]
    return subprocess.run(run).returncode


if __name__ == "__main__":
    raise SystemExit(main())
