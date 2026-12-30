"""🧾 Capture a completed Block child from its owning managed run."""

import argparse
from hashlib import sha256
import json
from pathlib import Path
import re
import runpy
import time

TICKET = Path(__file__).parent
COMPLETED_CHILD = "RuntimeError: No managed run ID for 🐍️build-current-block-candidate.py; exit code 0"


def block_stage_frame(parent, lines):
    """🔐 Require the owned supervisor, an unambiguous successful child and a valid stage frame."""
    if ("🐍️retry-after-compiler-replacement.py --retry-storage" not in parent.get("command", "")
        or parent.get("state") != "failed" or parent.get("exitCode") != 1
        or lines.count(COMPLETED_CHILD) != 1):
        raise ValueError("The managed parent cannot attest a successful nested Block stage")
    frames = [json.loads(line) for line in lines if line.startswith('{"site": ')]
    if len(frames) != 1:
        raise ValueError("Expected one completed Block stage")
    stage = frames[0]
    if not isinstance(stage, dict) or set(stage) != {"site", "guestWasm"}:
        raise ValueError("Invalid completed Block stage")
    if not isinstance(stage["site"], str) or not stage["site"] or not isinstance(stage["guestWasm"], str) or not re.fullmatch(r"[a-f0-9]{64}", stage["guestWasm"]):
        raise ValueError("Invalid completed Block stage")
    return stage


def main():
    """📣 Verify the staged directory and publish its evidence as this managed run's result."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--supervisor-run", required=True)
    args = parser.parse_args()
    helper = runpy.run_path(str(TICKET / "🐍️verify-release-puzzle-handoffs.py"))
    verify = helper["release_verifier"]
    receipt = helper["run_receipt"](args.supervisor_run)
    print(f"Waiting for the nested Block result in {args.supervisor_run}", flush=True)
    deadline = time.monotonic() + 14400
    while True:
        parent = json.loads(receipt.read_text())
        if parent.get("state") != "running":
            break
        if time.monotonic() >= deadline:
            raise TimeoutError(f"Managed Block supervisor still running: {args.supervisor_run}")
        time.sleep(8)
    stage = block_stage_frame(parent, receipt.with_name("output.log").read_text().splitlines())
    candidate = Path(stage["site"]).resolve(strict=True)
    if not candidate.is_relative_to((TICKET / "🗑️generated").resolve(strict=True)):
        raise ValueError(f"Unexpected staged site {candidate}")
    component = (candidate / verify["BLOCK_MODULE"] / "🧾️receipt.json").read_bytes()
    if verify["read_guest_receipt"](component)["wasmSha256"] != stage["guestWasm"]:
        raise ValueError("The nested Block guest differs from the completed stage")
    verify["verify_guest"](candidate, component)
    verify["verify_exchange_descriptor"](candidate, require_raw_picker=True)
    site_receipt = sha256((candidate / ".semio-site.json").read_bytes()).hexdigest()
    print(json.dumps({**stage, "siteReceipt": site_receipt}), flush=True)


if __name__ == "__main__":
    main()
