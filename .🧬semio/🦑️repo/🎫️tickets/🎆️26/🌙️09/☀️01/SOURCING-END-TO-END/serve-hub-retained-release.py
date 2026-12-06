"""🌎️ Hold one registered five-package Hub release while recording its owned launch."""
import json
import os
from pathlib import Path
import subprocess
import sys

def main(prefix, memory):
    command = ["repo", "capacity", "run", f"--memory={memory}", "--cpu=1", "--",
               "repo", "./📜️script.ts", "dev", "hub", "http://127.0.0.1:8789",
               "--packages", "stdio,stdio-text,gis,sourcing,space", "--source-cut"]
    env = dict(os.environ, SEMIO_BUILD_MODE="release", CARGO_BUILD_JOBS="1", SEMIO_COMPILER_PARALLELISM="1")
    with prefix.with_suffix(".launch.json").open("x") as receipt:
        child = subprocess.Popen(command, env=env, stdin=subprocess.DEVNULL)
        json.dump({"supervisor": os.getpid(), "root": child.pid}, receipt)
    exitcode = child.wait()
    with prefix.with_suffix(".exit").open("x") as receipt:
        receipt.write(f"{exitcode}\n")
    return exitcode

if __name__ == "__main__":
    raise SystemExit(main(Path(sys.argv[1]), int(sys.argv[2]) if len(sys.argv) > 2 else 4096))
