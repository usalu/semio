import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys
import time

TICKET = Path(__file__).resolve().parent
WORKSPACE = Path.cwd().resolve()
RUN_ID = "20261210T064102334Z-82987-lylekh"
PID = 82987
BIRTH = "Wed Dec  9 22:41:02 2026"
RUN = WORKSPACE / ".cache/f/runs" / RUN_ID
CAPTURE = re.compile(r"^\[snapshot\] run source (/Users/ueli/\.lv/o/3f08/c/[0-9a-f]{12}) digest ([0-9a-f]{64})$")


def owner_record():
    record = json.loads((RUN / "run.json").read_bytes())
    if (record["id"], record["pid"]) != (RUN_ID, PID):
        raise RuntimeError("Managed native owner identity changed")
    return record


def require_birth():
    result = subprocess.run(
        ["/bin/ps", "-p", str(PID), "-o", "lstart="],
        capture_output=True, check=True, text=True, timeout=5,
        env={**os.environ, "LC_ALL": "C"},
    )
    if result.stdout.strip() != BIRTH:
        raise RuntimeError("Native owner process birth changed")


def observe(watch):
    verifier = runpy.run_path(str(TICKET / "verify-bim-source-cut.py"))["verify_snapshot"]
    pins = json.loads((TICKET / "bim-native-source-pins-0640.json").read_bytes())
    offset = 0
    if owner_record()["state"] == "running":
        require_birth()
    print(json.dumps({"state": "native-source-observation", "owner": RUN_ID, "pins": len(pins)}), flush=True)
    while True:
        record = owner_record()
        with (RUN / "output.log").open("rb") as log:
            log.seek(offset)
            for raw in log:
                if not raw.endswith(b"\n"):
                    break
                offset += len(raw)
                match = CAPTURE.fullmatch(raw.decode().strip())
                if match is None:
                    continue
                if record["state"] == "running":
                    require_birth()
                root, digest = match.groups()
                evidence = verifier(WORKSPACE, Path(root).resolve(), digest, pins)
                print(json.dumps({"state": "verified", "owner": RUN_ID, **evidence}), flush=True)
                return 0
        if record["state"] != "running":
            print(json.dumps({"state": "terminal-without-capture", "owner": RUN_ID, "exitCode": record["exitCode"]}), flush=True)
            return 3
        os.kill(PID, 0)
        if not watch:
            print(json.dumps({"state": "no-capture-yet", "owner": RUN_ID}), flush=True)
            return 0
        time.sleep(20)


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--watch"]):
        raise SystemExit(2)
    raise SystemExit(observe(sys.argv[1:] == ["--watch"]))
