"""🚀 Promote the exact accepted Draw release to the local Pages checkout."""
from __future__ import annotations

import argparse
from importlib.util import module_from_spec, spec_from_file_location
import json
import os
from pathlib import Path
import subprocess
from tempfile import NamedTemporaryFile
import time

TICKET = Path(__file__).resolve().parent
ACCEPTANCE_ID = os.environ.get("SEMIO_DRAW_ACCEPTANCE_RUN", "20270101T105407042Z-14615-tsio5o")
CROP_ID = os.environ.get("SEMIO_DRAW_CROP_RUN", "20270101T151432363Z-38710-8riv1n")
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


def crop_ready(record: dict, report: str, pin: tuple[str, str] | None, workspace: Path) -> bool:
    command = record.get("command", "")
    script_path = str(ACCEPTANCE_SCRIPT.relative_to(workspace))
    if record.get("id") != CROP_ID or script_path not in command or not command.endswith(" --watch-stage --crop"):
        raise ValueError("Draw browser crop verification receipt identity changed")
    if record.get("state") == "running":
        return False
    if record.get("state") != "finished" or record.get("exitCode") != 0:
        raise ValueError("Draw browser crop verification did not succeed")
    if pin is None or f"Draw browser crop verification passed for {pin[0]} ({pin[1]})" not in report.splitlines():
        raise ValueError("Draw browser crop verification did not verify the current candidate pins")
    return True


def verification_report(workspace: Path, run: str) -> str:
    path = workspace / ".cache" / "f" / "runs" / run / "output.log"
    with path.open("rb") as stream:
        stream.seek(max(0, path.stat().st_size - 8192))
        return stream.read().decode("utf-8", errors="replace")


def promotion_command(candidate: Path, destination: Path, plan: dict, *, dry_run: bool = False, previous_manifest_sha256: str | None = None) -> list[str]:
    command = [
        "repo", PUBLISHER, "promote", "--candidate", str(candidate), "--receipt-sha256", plan["receiptSha256"],
        "--destination", str(destination),
    ]
    if previous_manifest_sha256 is not None:
        command.extend(("--previous-manifest-sha256", previous_manifest_sha256))
    for adoption in plan["adoptions"]:
        command.extend(("--adopt", adoption))
    if dry_run:
        command.append("--dry-run")
    return command


def write_promotion_record(path: Path, record: dict) -> None:
    temporary = None
    try:
        with NamedTemporaryFile(mode="w", encoding="utf-8", dir=path.parent, prefix=".draw-", suffix=".json", delete=False) as stream:
            temporary = Path(stream.name)
            json.dump(record, stream, ensure_ascii=False, indent=2)
            stream.write("\n")
            stream.flush()
            os.fsync(stream.fileno())
        temporary.replace(path)
    finally:
        if temporary is not None:
            temporary.unlink(missing_ok=True)


def promote(workspace: Path, acceptance, pin: tuple[str, str]) -> None:
    candidate = acceptance.CANDIDATE
    destination = acceptance.BASELINE
    acceptance.verified_candidate(candidate, workspace)
    if acceptance.candidate_pin(candidate) != pin:
        raise ValueError("The accepted candidate changed before promotion")
    checker = script(TICKET / "draw-pages-promotion-check-dec28.py")
    intent = candidate.parent / "r0548-promoting.json"
    baseline = acceptance.BASELINE_PIN
    identity = {
        "version": pin[0], "manifestSha256": pin[1], "destination": str(destination.resolve()),
        "previewVersion": baseline[0], "previewManifestSha256": baseline[1],
    }
    recorded = None
    if intent.exists() or intent.is_symlink():
        if intent.is_symlink() or not intent.is_file():
            raise ValueError("The recorded Draw promotion is not a regular file")
        recorded = json.loads(intent.read_bytes())
        if (not isinstance(recorded, dict) or any(recorded.get(key) != value for key, value in identity.items())
                or "receiptSha256" not in recorded or "protected" not in recorded or not isinstance(recorded.get("adoptions"), list)):
            raise ValueError("The recorded Draw promotion belongs to a different candidate or checkout")
    journal = Path(str(destination.resolve()) + ".publishing") / "journal.json"
    if journal.exists() or journal.is_symlink():
        if recorded is None:
            raise ValueError("The Pages publisher has an unfinished journal without an approved Draw promotion")
        if checker.protected_files(destination) != recorded["protected"]:
            raise ValueError("A protected Pages file changed after promotion was planned")
        subprocess.run(promotion_command(candidate, destination, recorded, previous_manifest_sha256=baseline[1]), cwd=workspace, check=True)
    else:
        try:
            acceptance.preview_pin(destination, baseline)
        except ValueError:
            if recorded is None or acceptance.candidate_pin(destination) != pin:
                raise
        else:
            plan = checker.inspect(candidate, destination, False)
            expected = {**identity, "receiptSha256": plan["receiptSha256"], "protected": plan["protected"], "adoptions": plan["adoptions"]}
            if recorded is not None and recorded != expected:
                raise ValueError("The site receipt, adoption plan or a protected Pages file changed after promotion was planned")
            subprocess.run(promotion_command(candidate, destination, plan, dry_run=True, previous_manifest_sha256=baseline[1]), cwd=workspace, check=True)
            if recorded is None:
                write_promotion_record(intent, expected)
            recorded = expected
            subprocess.run(promotion_command(candidate, destination, plan, previous_manifest_sha256=baseline[1]), cwd=workspace, check=True)
    if journal.exists() or journal.is_symlink():
        raise ValueError("The Pages publisher has an unfinished installation journal")
    acceptance.verified_candidate(destination, workspace, installed=True)
    installed = checker.inspect(candidate, destination, True)
    if installed["protected"] != recorded["protected"] or installed["receiptSha256"] != recorded["receiptSha256"]:
        raise ValueError("The site receipt or a protected Pages file changed during Draw promotion")
    if acceptance.candidate_pin(destination) != pin:
        raise ValueError("The installed Draw release differs from the accepted candidate")
    receipt = candidate.parent / "r0548-promoted.json"
    write_promotion_record(receipt, {"version": pin[0], "manifestSha256": pin[1], **installed})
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
        print(f"Waiting for Draw browser acceptance {ACCEPTANCE_ID} and crop verification {CROP_ID}", flush=True)
    while True:
        try:
            record = producer.producer_record(ACCEPTANCE_ID)
            crop = producer.producer_record(CROP_ID)
        except (subprocess.TimeoutExpired, subprocess.CalledProcessError):
            if not args.watch_acceptance:
                raise
            print("Waiting to observe Draw verification after a receipt read failed", flush=True)
            time.sleep(30)
            continue
        accepted_terminal = record.get("state") == "finished" and record.get("exitCode") == 0
        crop_terminal = crop.get("state") == "finished" and crop.get("exitCode") == 0
        pin = acceptance.candidate_pin(acceptance.CANDIDATE) if accepted_terminal or crop_terminal else None
        accepted = acceptance_ready(record, verification_report(workspace, ACCEPTANCE_ID) if accepted_terminal else "", pin)
        cropped = crop_ready(crop, verification_report(workspace, CROP_ID) if crop_terminal else "", pin, workspace)
        if accepted and cropped:
            promote(workspace, acceptance, pin)
            return
        if not args.watch_acceptance:
            raise ValueError("Draw browser acceptance or crop verification is still running")
        time.sleep(30)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        raise SystemExit(str(error))
