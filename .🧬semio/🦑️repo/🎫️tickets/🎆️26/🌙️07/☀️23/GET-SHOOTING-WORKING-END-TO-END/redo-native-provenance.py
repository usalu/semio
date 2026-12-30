"""🧾️ Refresh the exact native provenance tools and retry the owned Shooting release."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import time

NATIVE = Path("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build")
TOOLS = {
    NATIVE / "🟦️.ts": "f8f3b93d011f299f8943838c2bb8e272838d919193130a2caec294bccd9bacae",
    NATIVE / "🧾️receipt/🟦️.ts": "d2b00179d36ea9c013f0b72befb62270642fb1173918c6c9c257789deaf462f5",
    NATIVE / "🧩️component-pass/🟦️.ts": "052944fa6ecfd3ccddde48feb7aeb396ffa5c22546f45f71205fe0f7e7ad4019",
    NATIVE / "♻️component-product/🧬️schema/🔣️.json": "98bbe8a02ea2b63a22d3441b386d37d22592a0476230c2b86d93b444ce75469c",
}
CAPTURED_WASM = "26ec6ad161e1ad18b9f464355db42d904072b94cbfd46239591533f35ec75915"


def sha(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def wait_until_finished(status):
    while True:
        document = json.loads(status.read_bytes())
        if document["state"] == "finished":
            if document["exitCode"] not in (0, 1):
                raise RuntimeError(f"Original job terminated with code {document['exitCode']}")
            return
        if document["state"] != "running":
            raise RuntimeError(f"Unexpected run state {document['state']}")
        time.sleep(20)


def verify_tools(root):
    for path, expected in TOOLS.items():
        if sha(root / path) != expected:
            raise ValueError(f"Release tooling differs from the verified version: {root / path}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--prior-status", required=True, type=Path)
    parser.add_argument("--sibling", required=True, type=Path)
    parser.add_argument("--captured-wasm", required=True, type=Path)
    args = parser.parse_args()
    freeze = Path.home() / ".rb/shooting"
    generated = args.sibling / "🗑️generated"
    archived = generated / "site-component-stale-tool.log"
    if archived.is_symlink():
        raise FileExistsError(archived)
    if sha(args.captured_wasm) != CAPTURED_WASM:
        raise ValueError("The original compiled component is missing or different")
    verify_tools(Path.cwd())
    print("Waiting for the previous optimizer to finish before refreshing the build copy.", flush=True)
    wait_until_finished(args.prior_status)
    verify_tools(Path.cwd())
    original_log = generated / "site-component-release.log"
    if archived.exists():
        if sha(original_log) != sha(archived):
            raise ValueError("A different release already owns the native build log")
    else:
        shutil.copyfile(original_log, archived)
    subprocess.run(["repo", "tools", "exec", "--light", "python", "--", "-B",
                    str(args.sibling / "site-copy.py"), *(f"--only={path}" for path in TOOLS)], check=True)
    verify_tools(freeze)
    subprocess.run(["repo", "--language=en", "capacity", "run", "--memory=1200", "--cpu=6", "--",
                    "sh", str(args.sibling / "site-component.sh"), "release"], check=True,
                   env=dict(os.environ, SEMIO_REMOTE_CACHE_ACCESS="read-only",
                            SEMIO_REMOTE_CACHE_UPLOAD="false", SEMIO_OFFLOAD="never",
                            SHOOTING_GRANTED="1", SHOOTING_BUILD_MEMORY="1200"))


if __name__ == "__main__":
    main()
