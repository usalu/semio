"""📦️ Install the exact accepted Shooting package through the canonical local publisher."""

import argparse
import json
import os
from pathlib import Path
import re
import runpy
from subprocess import CalledProcessError
import sys

TICKET = Path(__file__).resolve().parent
release = runpy.run_path(str(TICKET / "release-after-native.py"))
BROWSER = release["BROWSER"]
PYTHON = release["PYTHON"]
PUBLISH = release["PUBLISH"]
run = release["run"]
sha = release["sha"]
roster = release["roster"]
protect = release["protect"]
wait_for_success = release["wait_for_native"]
acceptance_receipt_mark = release["acceptance_receipt_mark"]
BROWSER_PHASE_CASES = ("accessibility contrast", "network-startup", "network-cancel", "webkit", "firefox-stock-import", "firefox-stock-dom-drop", "backup")


def staged_receipt_sha256(status):
    """🔏️ Reads the receipt pin printed by the successful staging verifier."""
    wait_for_success(status)
    log = status.with_name("output.log").read_text()
    hashes = re.findall(r"^Verified staged startup update: ([0-9a-f]{64})$", log, re.MULTILINE)
    if len(hashes) != 1:
        raise ValueError("The stage did not report exactly one verified receipt")
    return hashes[0]


def browser_run_record(status, runs_root):
    """🧾️ Reads a terminal repository browser run and its physical transcript."""
    root = runs_root.resolve(strict=True)
    resolved = status.resolve(strict=True)
    if status.is_symlink() or resolved.name != "run.json" or resolved.parent.parent != root:
        raise ValueError("Browser evidence must be a physical repository run record")
    record = release["wait_for_run"](resolved)
    log = resolved.with_name("output.log")
    if log.is_symlink():
        raise ValueError("Browser evidence requires a physical run transcript")
    return record, log.read_text().splitlines()


def require_successful_browser_run(record):
    """✅️ Rejects incomplete and unsuccessful browser runs."""
    if record.get("state") != "finished" or record.get("exitCode") != 0:
        raise RuntimeError(f"Browser run ended as {record['state']} with exit code {record.get('exitCode')}")


def verified_browser_run(status, runs_root, marker):
    """🔎️ Requires one exact marker from a successful browser run."""
    record, lines = browser_run_record(status, runs_root)
    require_successful_browser_run(record)
    if lines.count(marker) != 1:
        raise ValueError("Missing exact browser evidence for the staged receipt")
    return record


def verified_browser_phases(primary, retries, runs_root, receipt_sha):
    """🧩️ Verifies the complete diagnostics or the successful case groups and their targeted retests."""
    record, lines = browser_run_record(primary, runs_root)
    if record.get("state") == "finished" and record.get("exitCode") == 0:
        if lines.count(f"Shooting browser diagnostics passed for {receipt_sha}") != 1:
            raise ValueError("Missing exact browser diagnostics for the staged receipt")
        return record
    if record.get("state") != "failed" or record.get("exitCode") != 1 or not retries:
        require_successful_browser_run(record)
    if len({path.resolve() for path in (primary, *retries)}) != len(retries) + 1:
        raise ValueError("Browser phase evidence requires distinct run records")
    reports = [lines]
    for path in retries:
        retry, transcript = browser_run_record(path, runs_root)
        if retry.get("state") != "failed" or retry.get("exitCode") != 1:
            require_successful_browser_run(retry)
        reports.append(transcript)
    def recorded(token):
        return any(report.count(token) == 1 for report in reports)
    for group in BROWSER_PHASE_CASES:
        if not recorded(f"Shooting browser cases v1 {receipt_sha} {group}") and not all(
            recorded(f"Shooting browser case v1 {receipt_sha} {case}") for case in group.split()
        ):
            raise ValueError(f"Missing browser case group {group} for the staged receipt")
    return record


def verify_journey_report(journey_output, candidate, acceptance):
    output = journey_output / "report-.json"
    if output.stat().st_mtime_ns // 1_000_000 < acceptance["startedAtMs"]:
        raise ValueError("The Chromium journey report belongs to a previous run")
    report = json.loads(output.read_bytes())
    journeys = report["journeys"]
    if Path(report["folder"]).resolve(strict=True) != candidate or len(journeys) != 18:
        raise ValueError("The Chromium journey report does not cover the staged candidate")
    if {int(journey["id"]) for journey in journeys} != set(range(1, 19)):
        raise ValueError("The Chromium journey report is missing one or more journeys")
    if any(journey["status"] != "pass" for journey in journeys):
        raise ValueError("The Chromium journey report contains failed journeys")


def verify_dxf(sibling, journey_output, acceptance):
    output = journey_output / "15-Overview SVG.dxf"
    if output.stat().st_mtime_ns // 1_000_000 < acceptance["startedAtMs"]:
        raise ValueError("The DXF belongs to a previous browser run")
    wheels = sibling / "🗑️generated/d/archive-v0"
    sys.path[:0] = [str(path) for path in wheels.iterdir()]
    import ezdxf

    drawing = ezdxf.readfile(output)
    audit = drawing.audit()
    lines = len(drawing.modelspace().query("LINE"))
    if audit.errors or audit.fixes or lines != 2102:
        raise ValueError(f"Unexpected staged DXF: {lines} lines, {len(audit.errors)} errors, {len(audit.fixes)} fixes")
    print(f"Verified the fresh DXF: {lines} LINE entities, zero errors and zero repairs", flush=True)


def verify_installed(site, receipt, core=None):
    command = [*PYTHON, TICKET / "pages-check.py", site, "--exact-checkout", "--receipt", receipt]
    if core is not None:
        command.extend(("--component-core", core))
    run(command)
    protect(site)


def is_retained_core_stage(binding):
    """♻️ Identifies an explicitly staged renderer-only update."""
    return binding["coreSha256"] is None and binding["nativeSources"] == []


def verify_reused_core(site, prior, candidate, core):
    """♻️ Proves that an unchanged published core is retained across the renderer-only update."""
    previous_manifest = prior.parent / "🧾️packed.json"
    candidate_manifest = candidate / "🧾️packed.json"
    if previous_manifest.is_symlink() or candidate_manifest.is_symlink() or sha(previous_manifest) != sha(candidate_manifest):
        raise ValueError("The retained-core packed manifest changed")
    verify_installed(site, prior, core)
    run([*PYTHON, TICKET / "pages-check.py", prior.parent, "--receipt", prior, "--component-core", core])
    run([*PYTHON, TICKET / "pages-check.py", candidate, "--component-core", core])


def promote_exact(publisher, site, receipt, pin, previous, previous_pin, plan):
    verify_installed(site, previous)
    prior_roster = roster(previous)
    if sha(receipt) != pin or sha(previous) != previous_pin:
        raise ValueError("A Pages receipt changed before publication")
    command = [*PUBLISH, publisher, "promote", "--candidate", receipt.parent, "--receipt-sha256", pin, "--destination", site,
               "--expected-destination-receipt", previous_pin]
    with plan.open("x", encoding="utf-8") as file:
        run([*command, "--dry-run"], stdout=file)
    run([*PYTHON, TICKET / "pages_plan_check.py", site, previous, previous_pin, plan,
         "--candidate-receipt", receipt])
    if roster(site / ".semio-site.json") != prior_roster or sha(receipt) != pin:
        raise ValueError("Pages ownership or accepted bytes changed after the dry run")
    run(command)


def smoke_installed(args, site, receipt, pin, plan, environment):
    try:
        verify_installed(site, receipt, args.core)
        installed_pin = sha(site / ".semio-site.json")
        run([*BROWSER, "sh", args.sibling / "site-journey.sh", site, "1,18"],
            env=dict(environment, SEMIO_SITE_RECEIPT_SHA256=installed_pin))
        verify_installed(site, receipt, args.core)
    except CalledProcessError as error:
        if error.returncode not in (130, -2):
            run([*PYTHON, TICKET / "pages-check.py", args.prior.parent, "--receipt", args.prior])
            promote_exact(args.publisher, site, args.prior, args.prior_sha256, receipt, pin,
                          plan.with_name(f"{plan.stem}-rollback.log"))
            verify_installed(site, args.prior)
            print("Restored the prior verified Pages package after the installed browser check failed", flush=True)
        raise


def main(argv=None, *, accepted_run=None):
    parser = argparse.ArgumentParser(description=__doc__)
    if accepted_run is None:
        evidence = parser.add_mutually_exclusive_group(required=True)
        evidence.add_argument("--acceptance-status", type=Path)
        evidence.add_argument("--browser-evidence", nargs=2, type=Path, metavar=("DIAGNOSTICS_RUN", "RECOVERY_RUN"))
        parser.add_argument("--browser-phase-run", action="append", type=Path, default=[])
    producer = parser.add_mutually_exclusive_group(required=True)
    producer.add_argument("--native-status", type=Path)
    producer.add_argument("--native-core-sha256")
    parser.add_argument("--sibling", required=True, type=Path)
    parser.add_argument("--candidate", required=True, type=Path)
    receipt_pin = parser.add_mutually_exclusive_group(required=True)
    receipt_pin.add_argument("--candidate-sha256")
    receipt_pin.add_argument("--stage-status", type=Path)
    parser.add_argument("--stage-inputs", nargs=2, metavar=("PATH", "CHECKPOINT_SHA256"))
    parser.add_argument("--destination", required=True, type=Path)
    parser.add_argument("--prior", required=True, type=Path)
    parser.add_argument("--prior-sha256", required=True)
    parser.add_argument("--core", required=True, type=Path)
    parser.add_argument("--publisher", required=True, type=Path)
    parser.add_argument("--journey-output", type=Path)
    parser.add_argument("--plan", type=Path, default=TICKET / "🗑️generated/fresh-pages-plan-final.log")
    args = parser.parse_args(argv)
    accepted_sha256 = args.candidate_sha256 if args.candidate_sha256 is not None else staged_receipt_sha256(args.stage_status)
    candidate = args.candidate.resolve(strict=True)
    site = args.destination.resolve(strict=True)
    receipt = candidate / ".semio-site.json"
    if sha(receipt) != accepted_sha256 or sha(args.prior) != args.prior_sha256:
        raise ValueError("The accepted candidate or previous ownership receipt changed")
    print("Waiting for the pinned package's browser acceptance", flush=True)
    if args.native_status is not None:
        wait_for_success(args.native_status)
    elif sha(args.core) != args.native_core_sha256:
        raise ValueError("The accepted direct build's browser component changed")
    if accepted_run is None:
        if args.browser_evidence:
            if not args.stage_inputs or not args.journey_output:
                parser.error("Independent browser evidence requires the stage checkpoint and journey output")
            diagnostics, recovery = args.browser_evidence
            runs_root = Path.cwd() / ".cache/f/runs"
            if diagnostics.resolve() == recovery.resolve():
                raise ValueError("Diagnostics and recovery require distinct browser runs")
            accepted_run = verified_browser_phases(diagnostics, args.browser_phase_run, runs_root, accepted_sha256)
            verified_browser_run(recovery, runs_root, f"Shooting browser cases v1 {accepted_sha256} worker-recovery library-handover repeated-recovery")
        else:
            wait_for_success(args.acceptance_status)
            accepted_run = json.loads(args.acceptance_status.read_bytes())
            acceptance_log = args.acceptance_status.with_name("output.log").read_text()
            if acceptance_log.splitlines().count(acceptance_receipt_mark(accepted_sha256)) != 1:
                raise ValueError("Missing complete browser acceptance for the exact staged receipt")
    elif accepted_run["receiptSha256"] != accepted_sha256:
        raise ValueError("Browser acceptance and the staged receipt differ")
    journey_output = args.journey_output or args.sibling / "🗑️generated/site-journey"
    if args.journey_output and not journey_output.resolve(strict=True).is_relative_to((TICKET / "🗑️generated").resolve(strict=True)):
        raise ValueError("The accepted Chromium journey output must be under the ticket generated folder")
    verify_journey_report(journey_output, candidate, accepted_run)
    verify_dxf(args.sibling, journey_output, accepted_run)
    reused = False
    if args.native_core_sha256 is not None and args.stage_inputs:
        checkpoint, checkpoint_sha = args.stage_inputs
        release["verify_stage_inputs"](Path.cwd(), Path(checkpoint), checkpoint_sha, candidate, accepted_sha256)
        binding = json.loads(Path(checkpoint).read_bytes())["binding"]
        reused = is_retained_core_stage(binding)
    if reused:
        verify_reused_core(site, args.prior, candidate, args.core)
    pinned = [candidate, "--receipt-sha256", accepted_sha256]
    run([*BROWSER, *PYTHON, TICKET / "run-browser-acceptance.py", *pinned, "--case", "pages-entry"])
    run([*BROWSER, *PYTHON, TICKET / "run-backup-smoke.py", *pinned, "--bridge"])
    browser_check = [*PYTHON, TICKET / "check-browser-release.py", ".cache/b/p/m", "--copy-icon", "clipboard", "--source-root", Path.home() / ".rb/shooting"]
    if not reused:
        browser_check.extend(("--live-product-source-root", Path.cwd()))
    run(browser_check)
    run([*PYTHON, TICKET / "pages-check.py", candidate, "--component-core", args.core])
    if args.native_core_sha256 is not None and sha(args.core) != args.native_core_sha256:
        raise ValueError("The accepted direct build's browser component changed during verification")
    run([*PYTHON, TICKET / "pages-check.py", args.prior.parent, "--receipt", args.prior])
    plan = args.plan.resolve()
    if not plan.is_relative_to((TICKET / "🗑️generated").resolve(strict=True)):
        raise ValueError("The promotion plan must live under the ticket generated folder")
    smoke_env = dict(os.environ, SEMIO_SITE_PORT="0")
    smoke_env.pop("SEMIO_SITE_JOURNEY_OUTPUT", None)
    if args.journey_output:
        smoke = args.journey_output.with_name(args.journey_output.name + "-installed").resolve()
        smoke.mkdir()
        smoke_env["SEMIO_SITE_JOURNEY_OUTPUT"] = str(smoke)
    if args.stage_inputs:
        checkpoint, checkpoint_sha = args.stage_inputs
        release["verify_stage_inputs"](Path.cwd(), Path(checkpoint), checkpoint_sha, candidate, accepted_sha256)
    promote_exact(args.publisher, site, receipt, accepted_sha256, args.prior, args.prior_sha256, plan)
    smoke_installed(args, site, receipt, accepted_sha256, plan, smoke_env)
    print("Installed pinned Shooting release", accepted_sha256, flush=True)


if __name__ == "__main__":
    main()
