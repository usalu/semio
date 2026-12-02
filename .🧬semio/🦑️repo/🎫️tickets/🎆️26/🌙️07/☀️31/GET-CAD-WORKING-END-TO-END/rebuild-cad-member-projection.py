"""🪆️ Rebuild and verify the actual CAD component after composed History publication."""

import argparse
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import time


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("label", help="Unique label for the build and browser evidence")
    args = parser.parse_args()
    ticket = Path(__file__).resolve().parent
    workspace = ticket.parents[6]
    generated = ticket / "🗑️generated"
    component = generated / "native-wasm" / "semio_hub_cad_component.wasm"
    build_log = generated / f"hub-cad-{args.label}-build.log"
    browser_log = generated / f"hub-cad-{args.label}-browser.log"
    with component.open("rb") as source:
        previous = hashlib.file_digest(source, "sha256").hexdigest()
    environment = {
        **os.environ,
        "CAD_PREBUILD_LIBRARY": "0",
        "CAD_OVER_PCT": "170",
        "CAD_CAP_MB": "6144",
        "CAD_VERIFY_BUILD_LOG": str(build_log),
        "CAD_VERIFY_BROWSER_LOG": str(browser_log),
        "CAD_VERIFY_PREVIOUS": previous,
        "CAD_VERIFY_LABEL": args.label,
        "CAD_STAGE_CHILD_HISTORY_FIRST": "1",
        "CAD_FOLLOWUP_VERIFY_SERVED": "1",
    }
    start = time.monotonic()
    with build_log.open("x") as log:
        print(f"Previous CAD component sha256 {previous}", file=log, flush=True)
        result = subprocess.run(
            ["sh", str(ticket / "prebuild-cad-component.sh")],
            cwd=workspace, env=environment, stdout=log, stderr=subprocess.STDOUT,
        ).returncode
        print(f"Current CAD History component build exit {result}", file=log, flush=True)
        print(f"Current CAD History component build seconds {time.monotonic() - start:.1f}", file=log)
        if result == 0:
            with component.open("rb") as source:
                digest = hashlib.file_digest(source, "sha256").hexdigest()
            print(f"Current CAD History component sha256 {digest}", file=log, flush=True)
    if result:
        return result
    with browser_log.open("x") as log:
        result = subprocess.run(
            [sys.executable, str(ticket / "verify-history-retirement.py"), "browser"],
            cwd=workspace, env=environment, stdout=log, stderr=subprocess.STDOUT,
        ).returncode
        print(f"Current CAD History browser verification exit {result}", file=log, flush=True)
    return result


if __name__ == "__main__":
    raise SystemExit(main())
