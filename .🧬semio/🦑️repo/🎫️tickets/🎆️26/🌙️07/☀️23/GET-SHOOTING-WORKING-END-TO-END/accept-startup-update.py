"""🧪️ Verify a staged Shooting startup update before local Pages promotion."""

import argparse
import json
import os
from pathlib import Path
import runpy
from subprocess import CalledProcessError
from time import time_ns

TICKET = Path(__file__).resolve().parent
release = runpy.run_path(str(TICKET / "release-after-native.py"))
BROWSER = release["BROWSER"]
PYTHON = release["PYTHON"]
run = release["run"]
wait_for_build = release["wait_for_native"]
wait_for_run = release["wait_for_run"]
sha = release["sha"]
acceptance_receipt_mark = release["acceptance_receipt_mark"]
COLD_RESPONSE_BUDGET = 40 * 1024 * 1024


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sibling", type=Path, required=True)
    parser.add_argument("--candidate", type=Path, required=True)
    parser.add_argument("--stage-status", type=Path)
    parser.add_argument("--after-acceptance", type=Path)
    parser.add_argument("--chrome", type=Path)
    parser.add_argument("--journey-output", type=Path)
    parser.add_argument("--remaining-only", action="store_true", help="Run the browser checks outside recovery for diagnosis")
    args = parser.parse_args(argv)
    if args.stage_status:
        wait_for_build(args.stage_status)
    if args.after_acceptance:
        wait_for_run(args.after_acceptance)
    candidate = args.candidate.resolve(strict=True)
    receipt = candidate / ".semio-site.json"
    accepted = sha(receipt)
    pinned = [candidate, "--receipt-sha256", accepted]
    started = time_ns() // 1_000_000
    failures = []

    def check(name, command, **kwargs):
        print(f"Starting Shooting browser phase {name}", flush=True)
        try:
            run(command, **kwargs)
        except CalledProcessError as error:
            failures.append((name, error.returncode))
    recovery = [
        *BROWSER, *PYTHON, TICKET / "run-browser-acceptance.py", *pinned,
        "--case", "worker-recovery", "--case", "library-handover", "--case", "repeated-recovery",
    ]
    if args.chrome:
        recovery.extend(["--chrome", args.chrome])
    release_environment = {
        key: value for key, value in os.environ.items()
        if key not in {
            "SEMIO_TEST_RECOVERY_CONTROL", "SEMIO_TEST_RECOVERY_RETRY_BASELINE",
            "SEMIO_WORKER_IMPORT_TRACE_ASSET", "SEMIO_HANDOVER_TRACE_ASSET",
        }
    }
    geometry = [*BROWSER, *PYTHON, TICKET / "run-browser-acceptance.py", *pinned, "--case", "geometry"]
    if args.chrome:
        geometry.extend(["--chrome", args.chrome])
    check("geometry", geometry)
    accessibility = [*BROWSER, *PYTHON, TICKET / "run-browser-acceptance.py", *pinned, "--case", "accessibility", "--case", "contrast"]
    if args.chrome:
        accessibility.extend(["--chrome", args.chrome])
    check("accessibility and contrast", accessibility)
    network = [*BROWSER, *PYTHON, TICKET / "network-startup.py", *pinned, "--max-response-bytes", str(COLD_RESPONSE_BUDGET)]
    if args.chrome:
        network.extend(["--chrome", args.chrome])
    check("network startup", network, env=dict(os.environ, NETWORK_REQUIRE_NO_STALE_COMPLETION="1"))
    cancel = [*BROWSER, *PYTHON, TICKET / "network-cancel.py", *pinned]
    if args.chrome:
        cancel.extend(["--chrome", args.chrome])
    check("large import cancellation", cancel, env=dict(os.environ, NETWORK_REQUIRE_IN_APP_RETRY="1"))
    journey_env = dict(os.environ, SEMIO_SITE_PORT="0", SEMIO_SITE_RECEIPT_SHA256=accepted)
    journey_env.pop("SEMIO_SITE_JOURNEY_OUTPUT", None)
    if args.journey_output:
        output = args.journey_output.resolve()
        if not output.is_relative_to((TICKET / "🗑️generated").resolve(strict=True)):
            raise ValueError("The Chromium journey output must be under the ticket generated folder")
        output.mkdir()
        journey_env["SEMIO_SITE_JOURNEY_OUTPUT"] = str(output)
    check("Chromium journeys", [*BROWSER, "sh", args.sibling / "site-journey.sh", candidate], env=journey_env)
    check("WebKit picker", [*BROWSER, *PYTHON, TICKET / "run-cross-browser.py", *pinned, "--case", "webkit"])
    check(
        "Firefox picker", [*BROWSER, *PYTHON, TICKET / "run-firefox-bidi-import.py", *pinned],
        env=dict(os.environ, SEMIO_FIREFOX_INTERCEPT_PICKER="1"),
    )
    check("Firefox drop", [*BROWSER, *PYTHON, TICKET / "run-firefox-bidi-drop.py", *pinned])
    check("portable backup", [*BROWSER, *PYTHON, TICKET / "run-backup-smoke.py", *pinned])
    if not args.remaining_only:
        check("browser recovery and handover", recovery, env=release_environment)
    if failures:
        raise ValueError(f"Failed Shooting browser phases {failures}")
    if sha(receipt) != accepted:
        raise ValueError("The candidate receipt changed during browser acceptance")
    if args.remaining_only:
        print(f"Shooting browser diagnostics passed for {accepted}", flush=True)
        return None
    if args.journey_output:
        with (output / "browser-accepted.json").open("x", encoding="utf-8") as file:
            json.dump({"candidate": str(candidate), "receiptSha256": accepted, "startedAtMs": started}, file)
            file.write("\n")
    print(acceptance_receipt_mark(accepted), flush=True)
    return accepted


if __name__ == "__main__":
    main()
