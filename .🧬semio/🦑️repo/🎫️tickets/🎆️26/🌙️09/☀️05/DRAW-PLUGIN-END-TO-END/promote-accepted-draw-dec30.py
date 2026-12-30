"""🚀 Promote the exact accepted Draw release to the local Pages checkout."""
from __future__ import annotations

import argparse
from importlib.util import module_from_spec, spec_from_file_location
import json
from pathlib import Path
import subprocess
import time

TICKET = Path(__file__).resolve().parent
ACCEPTANCE_ID = "20261230T080706567Z-57638-slfrxp"
ACCEPTANCE_SCRIPT = TICKET / "run-pinned-pages-acceptance-dec30.py"
PUBLISHER = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts"


def script(path: Path):
    spec = spec_from_file_location(path.stem, path)
    module = module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def acceptance_ready(record: dict, report: str, pin: tuple[str, str] | None) -> bool:
    if record.get("id") != ACCEPTANCE_ID or str(ACCEPTANCE_SCRIPT) not in record.get("command", ""):
        raise ValueError("Draw browser acceptance receipt identity changed")
    if record.get("state") == "running":
        return False
    if record.get("state") != "finished" or record.get("exitCode") != 0:
        raise ValueError("Draw browser acceptance did not succeed")
    if pin is None or f"Draw Pages browser acceptance passed for {pin[0]} ({pin[1]})" not in report.splitlines():
        raise ValueError("Draw browser acceptance did not verify the current candidate pins")
    return True


def acceptance_report(workspace: Path) -> str:
    path = workspace / ".cache" / "f" / "runs" / ACCEPTANCE_ID / "output.log"
    with path.open("rb") as stream:
        stream.seek(max(0, path.stat().st_size - 8192))
        return stream.read().decode("utf-8", errors="replace")


def promotion_command(candidate: Path, destination: Path, plan: dict, *, dry_run: bool = False) -> list[str]:
    command = [
        "repo", PUBLISHER, "promote", "--candidate", str(candidate), "--receipt-sha256", plan["receiptSha256"],
        "--destination", str(destination),
    ]
    for adoption in plan["adoptions"]:
        command.extend(("--adopt", adoption))
    if dry_run:
        command.append("--dry-run")
    return command


def promote(workspace: Path, acceptance, pin: tuple[str, str]) -> None:
    candidate = acceptance.CANDIDATE
    destination = acceptance.BASELINE
    acceptance.verified_candidate(candidate, workspace)
    if acceptance.candidate_pin(candidate) != pin:
        raise ValueError("The accepted candidate changed before promotion")
    acceptance.preview_pin(destination, acceptance.BASELINE_PIN)
    checker = script(TICKET / "draw-pages-promotion-check-dec28.py")
    plan = checker.inspect(candidate, destination, False)
    subprocess.run(promotion_command(candidate, destination, plan, dry_run=True), cwd=workspace, check=True)
    subprocess.run(promotion_command(candidate, destination, plan), cwd=workspace, check=True)
    installed = checker.inspect(candidate, destination, True)
    if installed["protected"] != plan["protected"]:
        raise ValueError("A protected Pages file changed during Draw promotion")
    if acceptance.candidate_pin(destination) != pin:
        raise ValueError("The installed Draw release differs from the accepted candidate")
    receipt = candidate.parent / "r0548-promoted.json"
    receipt.write_text(json.dumps({"version": pin[0], "manifestSha256": pin[1], **installed}, ensure_ascii=False, indent=2) + "\n",
                       encoding="utf-8")
    print(f"Installed Draw Pages release {pin[0]} in {destination}", flush=True)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--watch-acceptance", action="store_true")
    args = parser.parse_args()
    workspace = Path.cwd()
    if not TICKET.is_relative_to(workspace):
        parser.error("Run from the shared semio workspace")
    acceptance = script(ACCEPTANCE_SCRIPT)
    producer = acceptance.ticket_script("watch-draw-release-candidate-dec30")
    if args.watch_acceptance:
        print(f"Waiting for Draw browser acceptance {ACCEPTANCE_ID}", flush=True)
    while True:
        record = producer.producer_record(ACCEPTANCE_ID)
        complete = record.get("state") == "finished" and record.get("exitCode") == 0
        pin = acceptance.candidate_pin(acceptance.CANDIDATE) if complete else None
        report = acceptance_report(workspace) if complete else ""
        if acceptance_ready(record, report, pin):
            promote(workspace, acceptance, pin)
            return
        if not args.watch_acceptance:
            raise ValueError("Draw browser acceptance is still running")
        time.sleep(30)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        raise SystemExit(str(error))
