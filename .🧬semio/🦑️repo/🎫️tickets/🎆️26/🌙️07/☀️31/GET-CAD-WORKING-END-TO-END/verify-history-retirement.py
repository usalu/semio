"""🧪 Verify typed child-history retirement on the next CAD browser and native outputs."""

import argparse
import os
import re
import subprocess
import time
from pathlib import Path


TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
ROOT = TICKET.parents[6]
PREVIOUS = "59ba1d06a6f7c5d5ff0f004b1ba7fcffbd6ca7b60a1aaea73261840b9e0bf282"


def wait_for(path, pattern):
    deadline = time.monotonic() + 10_800
    while time.monotonic() < deadline:
        if path.is_file() and (match := re.search(pattern, path.read_text(errors="replace"), re.MULTILINE)):
            return match
        time.sleep(5)
    raise TimeoutError(f"No matching completion receipt in {path.name}")


def browser(environment):
    log = Path(environment.get("CAD_VERIFY_BUILD_LOG", GENERATED / "hub-cad-history-retirement-build.log"))
    terminal = wait_for(log, r"^Current CAD History component build exit (\d+)$")
    if int(terminal[1]) != 0:
        return int(terminal[1])
    digest = wait_for(log, r"^Current CAD History component sha256 ([0-9a-f]{64})$")[1]
    if digest == environment.get("CAD_VERIFY_PREVIOUS", PREVIOUS):
        raise ValueError("The History correction must produce a new CAD component")
    cases = "cad-journey cad-journey-editing cad-journey-history cad-journey-viewer cad-journey-io cad-journey-context"
    return subprocess.run(["sh", str(TICKET / "stage-all.sh"), "--split"], cwd=ROOT, env={
        **environment, "CAD_ARCHIVE_PROBE": "1", "CAD_ARCHIVE_DIAGNOSTICS": "1", "LANGS": "en de", "CAD_JOURNEY_CASES": cases,
        "CAD_JOURNEY_OUTPUT": str(GENERATED / f"all-journeys-{digest[:12]}-{environment.get("CAD_VERIFY_LABEL", "history-retirement")}"),
    }).returncode


def child_history(environment):
    browser_log = Path(environment.get("CAD_VERIFY_BROWSER_LOG", GENERATED / "final-history-retirement-browser.log"))
    browser_result = wait_for(browser_log, r"^Current CAD History browser verification exit (\d+)$")
    if int(browser_result[1]) != 0:
        return int(browser_result[1])
    build_log = Path(environment.get("CAD_VERIFY_BUILD_LOG", GENERATED / "hub-cad-history-retirement-build.log"))
    digest = wait_for(build_log, r"^Current CAD History component sha256 ([0-9a-f]{64})$")[1]
    return subprocess.run([
        "repo", "capacity", "run", "--lang=en", "--memory=1792", "--cpu=1", "--", "sh", str(TICKET / "browser-followup.sh"),
        "--granted", digest, "child-history",
    ], cwd=ROOT, env={
        **environment, "CAD_ARCHIVE_DIAGNOSTICS": "1", "CAD_ACCEPTANCE_FROZEN": "1", "CAD_FOLLOWUP_VERIFY_SERVED": "1",
        "CAD_FOLLOWUP_OUTPUT": str(GENERATED / f"followup-{digest[:12]}-child-history-archive"),
    }).returncode


def native(environment):
    wait_for(GENERATED / "final-native-demo-serial.log", r"^Current native CAD demo-serial exit (\d+)$")
    manifest = "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust"
    ingress = ["sh", str(TICKET / "admit.sh"), "3584", "1", "sh", str(TICKET / "link-probe.sh")]
    serial = ["--", "--test-threads=1", "--nocapture"]
    guarded = {**environment, "CAD_OVER_PCT": "170", "CAD_CAP_MB": "6144"}
    history = subprocess.run([
        *ingress, "cad-history-retirement-current", manifest, "test", "-p", "semio-s-artifact-cad-cad-editor", "--no-fail-fast",
        "--test", "cad_editor_history_convergence", "--test", "cad_editor_view_model", *serial,
    ], cwd=ROOT, env=guarded).returncode
    print(f"Current CAD native History editor exit {history}", flush=True)
    hub = native_hub(environment)
    return history or hub


def native_hub(environment):
    hub_manifest = "🌎️hub/🧩️compositions/📐️cad/📦️packages/🦀️rust"
    ingress = ["sh", str(TICKET / "admit.sh"), "3584", "1", "sh", str(TICKET / "link-probe.sh")]
    guarded = {**environment, "CAD_OVER_PCT": "170", "CAD_CAP_MB": "6144"}
    label = environment.get("CAD_VERIFY_NATIVE_HUB_LABEL", "cad-hub-history-retirement")
    handoff_log = GENERATED / "native-cad-handoff-dedicated-current.log"
    if label == "cad-current-hub-viewer-descriptor" and handoff_log.exists():
        wait_for(handoff_log, r"^Current CAD handoff command lanes and import progress exit (\d+)$")
    hub = subprocess.run([
        *ingress, label, hub_manifest, "test", "--no-fail-fast", "--lib",
        "-p", "semio-hub-cad", "-p", "semio-hub-cad-component", "--", "--test-threads=1", "--nocapture",
    ], cwd=ROOT, env=guarded).returncode
    print(f"Current CAD native viewer and descriptor exit {hub}", flush=True)
    return hub


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("browser", "native", "native-hub", "child-history"))
    method = {"browser": browser, "native": native, "native-hub": native_hub, "child-history": child_history}[parser.parse_args().mode]
    return method(os.environ)


if __name__ == "__main__":
    raise SystemExit(main())
