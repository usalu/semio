"""🧪 Run the full mounted release checks before replacing the Block Pages candidate."""
import argparse
from hashlib import sha256
import json
import os
import re
from pathlib import Path
import runpy
import subprocess
import sys
from tempfile import TemporaryDirectory


def carrier_payloads(output: Path, generated: Path) -> dict[str, bytes]:
    """🧊 Verify and capture all three native fixture receipts."""
    roles = {"Window", "Cylinder", "Sphere"}
    claims, carriers = {}, {}
    carrier_log = output.read_text().splitlines()
    for line in carrier_log:
        if claim := re.fullmatch(r"(Window|Cylinder|Sphere) ([0-9]+) ([0-9a-f]{64})", line):
            if claim[1] in claims:
                raise ValueError(f"Duplicate native carrier receipt for {claim[1]}")
            claims[claim[1]] = (int(claim[2]), claim[3])
    for line in carrier_log:
        if not line.startswith(str(generated) + os.sep):
            continue
        if entry := re.fullmatch(r"(.+\.sbrep)(?: [0-9]+)?", line):
            emitted = Path(entry[1])
            path = emitted.resolve(strict=True)
            role = emitted.stem.removeprefix("pinned-").split("-", 1)[0]
            if not path.is_relative_to(generated) or role not in roles or role in carriers:
                raise ValueError(f"Unexpected native carrier path {path}")
            content = path.read_bytes()
            if claims.get(role) != (len(content), sha256(content).hexdigest()):
                raise ValueError(f"Native carrier does not match its tested bytes: {path}")
            carriers[role] = content
    if set(carriers) != roles:
        raise ValueError("The native carrier run did not produce all three required samples")
    return carriers


def open_face_payload(output: Path, generated: Path) -> bytes:
    """🔺 Verify and capture a receipt for the exact generated planar-face input."""
    receipt, = (match for line in output.read_text().splitlines() if (match := re.fullmatch(r"OPEN_FACE_CARRIER (.+\.sbrep) ([0-9]+) ([0-9a-f]{64})", line)))
    path = Path(receipt[1]).resolve(strict=True)
    if not path.is_relative_to(generated):
        raise ValueError(f"Unexpected open-face carrier {path}")
    content = path.read_bytes()
    if (len(content), sha256(content).hexdigest()) != (int(receipt[2]), receipt[3]):
        raise ValueError(f"Open-face carrier does not match the native receipt {path}")
    return content


def check_block2d_handoff(output, site: Path, receipt: str, puzzle_run: str, puzzle_receipt: str) -> None:
    """🧩 Admit the mounted Chrome receipt for this exact Block candidate and Puzzle producer."""
    expected_run = f"Waiting for Puzzle release {puzzle_run}"
    pinned_runs, reports = [], []
    for line in output:
        if line.startswith("Waiting for Puzzle release "):
            pinned_runs.append(line.rstrip("\r\n"))
        if line.startswith('{"candidate": '):
            reports.append(json.loads(line))
    if pinned_runs != [expected_run] or len(reports) != 1:
        raise ValueError("The Block2D handoff lacks a single receipt tied to the selected Puzzle release")
    report, = reports
    if (report.get("candidate") != str(site)
        or report.get("receiptSha256") != receipt
        or report.get("channel") != "chrome"
        or report.get("scenarios") != ["block2d-puzzle2d"]
        or report.get("failedScenarios") != []
        or report.get("instrumented") is not False
        or report.get("puzzle2dReceiptSha256") != puzzle_receipt):
        raise ValueError("The Block2D handoff receipt does not match the candidate and uninstrumented mounted scenario")


def main():
    """📣 Verify the staged Block guest against exact carrier and Puzzle build receipts."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--stage-run", required=True)
    parser.add_argument("--carriers-run", required=True)
    parser.add_argument("--puzzle-run", required=True)
    parser.add_argument("--puzzle2d-smoke-run", required=True)
    parser.add_argument("--open-face-run", required=True)
    parser.add_argument("--promote-to", type=Path, required=True)
    args = parser.parse_args()
    ticket = Path(__file__).parent
    verify_path = ticket / "🐍️verify-next-block-release.py"
    verify = runpy.run_path(str(verify_path))
    workspace = Path.cwd()
    protocol = verify["verify_signed_protocol"](workspace)
    baseline = sha256((args.promote_to / ".semio-site.json").read_bytes()).hexdigest()
    puzzle = runpy.run_path(str(ticket / "🐍️verify-release-puzzle-handoffs.py"))
    stage_run = puzzle["run_receipt"](args.stage_run)
    carriers_run = puzzle["run_receipt"](args.carriers_run)
    puzzle_run = puzzle["run_receipt"](args.puzzle_run)
    puzzle2d_smoke = puzzle["run_receipt"](args.puzzle2d_smoke_run)
    open_face_run = puzzle["run_receipt"](args.open_face_run)
    generated = (ticket / "🗑️generated").resolve(strict=True)
    puzzle_log = puzzle_run.with_name("output.log")
    print(f"Waiting on Puzzle release {args.puzzle_run}", flush=True)
    verify["wait_for_builds"]([puzzle_run], 14400)
    generation = verify["read_browser_builds"](puzzle_log, requested=("puzzle3d", "puzzle5d"))
    with TemporaryDirectory(prefix="v-", dir=generated) as folder:
        copies = verify["snapshot_browser_builds"](generation, Path(folder) / "p", verify["PUZZLE_MODULE"] / "🧾️receipt.json")
        puzzle3d, puzzle5d = (copies[variant] for variant in ("puzzle3d", "puzzle5d"))
        print(f"Captured both Puzzle browser products. Waiting on Block stage {args.stage_run} and native carriers.", flush=True)
        verify["wait_for_builds"]([stage_run, carriers_run, open_face_run], 14400)
        stage, = (json.loads(row) for row in stage_run.with_name("output.log").read_text().splitlines() if row.startswith('{"site": '))
        staged = Path(stage["site"]).resolve(strict=True)
        if not staged.is_relative_to(generated):
            raise ValueError(f"Unexpected staged site {staged}")
        if sha256((staged / ".semio-site.json").read_bytes()).hexdigest() != stage["siteReceipt"]:
            raise ValueError("The staged Pages receipt differs from the managed Block stage")
        component = staged / verify["BLOCK_MODULE"] / "🧾️receipt.json"
        if verify["read_guest_receipt"](component.read_bytes())["wasmSha256"] != stage["guestWasm"]:
            raise ValueError("The staged Block component receipt changed")
        print(f"Waiting on mounted Block2D to Puzzle2D proof {args.puzzle2d_smoke_run}", flush=True)
        verify["wait_for_builds"]([puzzle2d_smoke], 14400)
        smoke_log = puzzle2d_smoke.with_name("output.log")
        guest_receipt = verify["PUZZLE_MODULE"] / "🧾️receipt.json"
        generation2d = verify["read_browser_builds"](smoke_log, requested=("puzzle2d",))
        puzzle2d = verify["snapshot_browser_builds"](generation2d, Path(folder) / "p2", guest_receipt)["puzzle2d"]
        qualified = sha256((puzzle2d / ".semio-artifact.json").read_bytes()).hexdigest()
        with verify["open_managed_log"](smoke_log) as output:
            check_block2d_handoff(output, staged, stage["siteReceipt"], args.puzzle_run, qualified)
        print(f"Mounted Block2D to Puzzle2D proof accepted for Puzzle2D receipt {qualified}", flush=True)
        combined_log = Path(folder) / "puzzle-receipts.log"
        combined_log.write_text("".join(
            json.dumps({"browserArtifact": claim}, ensure_ascii=False) + "\n"
            for claim in (generation | generation2d).values()
        ), encoding="utf-8")
        if sha256((staged / ".semio-site.json").read_bytes()).hexdigest() != stage["siteReceipt"]:
            raise ValueError("The staged Pages receipt changed while awaiting the Block2D proof")
        carriers = carrier_payloads(carriers_run.with_name("output.log"), generated)
        carriers["OpenFace"] = open_face_payload(open_face_run.with_name("output.log"), generated)
        previous = args.promote_to / verify["BLOCK_MODULE"] / "🧾️receipt.json"
        previous_digest = verify["read_guest_receipt"](previous.read_bytes())["wasmSha256"]
        paths = {role: Path(folder) / f"{role}.sbrep" for role in carriers}
        for role, payload in carriers.items():
            paths[role].write_bytes(payload)
        verify["verify_signed_protocol"](workspace, protocol)
        subprocess.run(
            [sys.executable, "-B", str(verify_path), "--component-receipt", str(component), "--staged", str(staged),
             "--previous-guest-sha", previous_digest, "--promote-to", str(args.promote_to),
             "--expected-destination-receipt", baseline,
             "--brep-through-hole-carrier", str(paths["Window"]), "--brep-periodic-carrier", str(paths["Cylinder"]),
             "--brep-sphere-carrier", str(paths["Sphere"]), "--brep-open-face-carrier", str(paths["OpenFace"]),
             "--puzzle-candidate", str(puzzle5d), "--puzzle3d-candidate", str(puzzle3d),
             "--puzzle2d-candidate", str(puzzle2d),
             "--puzzle-run-log", str(combined_log)],
            check=True,
        )


if __name__ == "__main__":
    main()
