"""🚦 Run the complete Pages gate on the exact staged site after its consumers and carriers finish."""

import argparse
from hashlib import sha256
from pathlib import Path
import re
import runpy
import subprocess
import sys


def main():
    """🔏 Install the tested site only after all three managed build receipts succeed."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--block-run", required=True)
    parser.add_argument("--puzzle-run", required=True)
    parser.add_argument("--carrier-run", required=True)
    parser.add_argument("--staged", required=True, type=Path)
    parser.add_argument("--destination", required=True, type=Path)
    parser.add_argument("--previous-guest-sha", required=True)
    args = parser.parse_args()
    ticket = Path(__file__).resolve().parent
    verify = ticket / "🐍️verify-next-block-release.py"
    release = runpy.run_path(str(verify))
    handoff = runpy.run_path(str(ticket / "🐍️verify-release-puzzle-handoffs.py"))
    workspace = Path.cwd()
    protocol = release["verify_signed_protocol"](workspace)
    installed = args.destination / ".semio-site.json"
    baseline = sha256(installed.read_bytes()).hexdigest() if installed.is_file() else "absent"
    runs = [handoff["run_receipt"](identifier) for identifier in (args.block_run, args.puzzle_run, args.carrier_run)]
    print(f"Waiting for Block, Puzzle and BRep carrier runs: {[run.parent.name for run in runs]}", flush=True)
    release["wait_for_builds"](runs, 10800)
    release["verify_signed_protocol"](workspace, protocol)

    puzzle_receipt = release["PUZZLE_RELEASE_RECEIPT"].read_bytes()
    consumers = {
        variant: handoff["consumer"](variant, puzzle_receipt, {}, build=False)
        for variant in ("puzzle2d", "puzzle3d", "puzzle5d")
    }
    block_receipt = args.staged / release["BLOCK_MODULE"] / "🧾️receipt.json"
    root = ticket / "🗑️generated"
    log = runs[-1].with_name("output.log").read_text(errors="replace")
    carriers = {}
    for option, prefix in (
        ("--brep-through-hole-carrier", "Window"),
        ("--brep-periodic-carrier", "Cylinder"),
        ("--brep-sphere-carrier", "Sphere"),
    ):
        pattern = rf"^{re.escape(str(root))}/({prefix}-[0-9a-f]{{32}}\.sbrep)$"
        generated = set(re.findall(pattern, log, re.MULTILINE))
        if len(generated) != 1:
            raise RuntimeError(f"Expected one {prefix} carrier from {args.carrier_run}")
        carriers[option] = (root / generated.pop()).resolve(strict=True)
    option, name, digest = next(row for row in handoff["CARRIERS"] if row[0] == "--brep-open-face-carrier")
    open_face = root / (name + ".sbrep")
    if sha256(open_face.read_bytes()).hexdigest() != digest:
        raise ValueError(f"The pinned release carrier changed: {name}")
    carriers[option] = open_face
    print(f"Staged site receipt {sha256((args.staged / '.semio-site.json').read_bytes()).hexdigest()}", flush=True)
    command = [
        sys.executable, "-B", str(verify),
        "--component-receipt", str(block_receipt),
        "--previous-guest-sha", args.previous_guest_sha,
        "--staged", str(args.staged),
        "--promote-to", str(args.destination),
        "--expected-destination-receipt", baseline,
        "--puzzle2d-candidate", str(consumers["puzzle2d"]),
        "--puzzle3d-candidate", str(consumers["puzzle3d"]),
        "--puzzle-candidate", str(consumers["puzzle5d"]),
    ]
    for option, carrier in carriers.items():
        command.extend((option, str(carrier)))
    subprocess.run(command, check=True)


if __name__ == "__main__":
    main()
