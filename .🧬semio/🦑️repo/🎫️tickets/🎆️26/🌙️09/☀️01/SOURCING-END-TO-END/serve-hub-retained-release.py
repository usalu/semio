"""🌎️ Hold one registered five-package Hub release while recording its owned launch."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys

def hub_args(digest):
    source = "--source-cut"
    if digest is not None:
        if not re.fullmatch(r"[a-f0-9]{64}", digest):
            raise ValueError("Exact retained Hub digest required")
        source += "=" + digest
    return ["./📜️script.ts", "dev", "hub", "http://127.0.0.1:8789",
            "--packages", "stdio,stdio-text,gis,sourcing,space", source]

def main(prefix, memory, digest=None):
    original = hub_args(digest)
    command = ["repo", "capacity", "run", f"--memory={memory}", "--cpu=1", "--", "repo", *original]
    env = dict(os.environ, SEMIO_BUILD_MODE="release")
    if digest is None:
        env.update(CARGO_BUILD_JOBS="1", SEMIO_COMPILER_PARALLELISM="1")
    else:
        author = Path(__file__).with_name("hub-owner-grant.ts")
        grant = subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(author), *original],
                               env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=60, check=True)
        env["SEMIO_SCRIPT_CAPABILITIES"] = json.dumps(json.loads(grant.stdout.splitlines()[-1]))
    with prefix.with_suffix(".launch.json").open("x") as receipt:
        child = subprocess.Popen(command, env=env, stdin=subprocess.DEVNULL)
        json.dump({"supervisor": os.getpid(), "root": child.pid, **({"sourceCutDigest": digest} if digest else {})}, receipt)
    exitcode = child.wait()
    with prefix.with_suffix(".exit").open("x") as receipt:
        receipt.write(f"{exitcode}\n")
    return exitcode

if __name__ == "__main__":
    raise SystemExit(main(Path(sys.argv[1]), int(sys.argv[2]) if len(sys.argv) > 2 else 4096, sys.argv[3] if len(sys.argv) > 3 else None))
