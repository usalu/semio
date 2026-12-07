"""🪵️ Hold one officially managed Sourcing component build and its launch receipt."""
import json
import os
from pathlib import Path
import subprocess
import sys

def main(args):
    prefix, plugin = Path(args[0]), args[1]
    if plugin not in {"sourcing", "sourcing-module-beams", "sourcing-module-slabs", "sourcing-module-windows"}:
        raise ValueError("Sourcing component required")
    force_source = ["--source-snapshot", args[2]] if len(args) == 3 else ["--snapshot-sources"]
    command = ["repo", "./📜️script.ts", "components", "iterate", plugin, *force_source]
    env = dict(os.environ, SEMIO_BUILD_MODE="prototype", SEMIO_OFFLOAD="never")
    with prefix.with_suffix(".launch.json").open("x") as receipt:
        child = subprocess.Popen(command, env=env, stdin=subprocess.DEVNULL)
        json.dump({"supervisor": os.getpid(), "root": child.pid, "plugin": plugin}, receipt)
    exitcode = child.wait()
    with prefix.with_suffix(".exit").open("x") as receipt:
        receipt.write(f"{exitcode}\n")
    return exitcode

if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
