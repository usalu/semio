"""🔬 Runs the fresh Process playground acceptance sequentially in Chrome."""
from datetime import datetime
import json
import os
from pathlib import Path
import subprocess
from time import sleep
from urllib.error import URLError
from urllib.request import urlopen


TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
URL = "http://127.0.0.1:6022/"
SCENARIOS = (
    ("boot", "process-chrome-fresh-boot.json"),
    ("role-commit", "process-concrete-role-during-load.json"),
    ("role-cancel", "process-concrete-role-cancel-load.json"),
    ("viewer", "process-actions-viewer.json"),
)

FOLLOWUP_SCENARIOS = (
    ("historyedit", "process-actions-historyedit.json"),
    ("machines-robotic", "process-actions-machines-robotic.json"),
)


def await_playground():
    while True:
        try:
            with urlopen(URL, timeout=3) as response:
                if response.status == 200:
                    return
        except (URLError, TimeoutError):
            sleep(3)


def run(tag, args, environment):
    path = GENERATED / f"{tag}.log"
    print(f"{datetime.now().astimezone().isoformat()} starting {tag}: {path}", flush=True)
    with path.open("w") as log:
        subprocess.run(["repo", *args], env=environment, stdout=log, stderr=subprocess.STDOUT, check=True)
    report = next(json.loads(line) for line in reversed(path.read_text().splitlines()) if line.startswith("{"))
    print(json.dumps({"tag": tag, "report": report}), flush=True)
    return report


def run_chrome(scenarios, bun, environment):
    failed = []
    for case, scenario in scenarios:
        tag = f"fresh-process-chrome-{case}"
        command = [
            "capacity", "run", "--memory=1800", "--cpu=1", "--",
            "repo", *bun, str(TICKET / "verify-process-chrome.ts"),
        ]
        try:
            run(tag, command, {**environment, "TAG": tag, "SCENARIO": scenario})
        except subprocess.CalledProcessError:
            print(f"{tag} failed. See {GENERATED / f'{tag}.log'}", flush=True)
            failed.append(case)
    return failed


def main():
    await_playground()
    environment = {**os.environ, "SEMIO_LANGUAGE": "en", "PROCESS_URL": URL, "PROCESS_ACTION_PRELOAD": "1"}
    bun = ["tools", "exec", "--light", "bun", "--"]
    publication = [*bun, str(TICKET / "verify-fresh-process-publication.ts")]
    closure = [*bun, str(TICKET / "verify-fresh-process-closure.ts")]
    proof = run("fresh-process-publication-before", publication, environment)
    extensions = run("fresh-process-closure-before", closure, environment)
    environment["HUB_RECEIPT"] = proof["receiptPath"]
    failed = run_chrome(SCENARIOS, bun, environment)
    stable = run("fresh-process-publication-after", publication, environment)
    stable_extensions = run("fresh-process-closure-after", closure, environment)
    assert proof == stable, "The served Process publication changed during Chrome acceptance"
    assert extensions == stable_extensions, "The served Process extension closure changed during Chrome acceptance"
    if failed:
        raise SystemExit(f"Chrome cases failed: {', '.join(failed)}")
    print("Fresh Process primary Chrome and publication acceptance passed.", flush=True)
    failed = run_chrome(FOLLOWUP_SCENARIOS, bun, environment)
    if not failed:
        print("Fresh Process History Edit and Robotic Chrome acceptance passed.", flush=True)
    world_failed = run_chrome((("world", "process-actions-world.json"),), bun, environment)
    final = run("fresh-process-publication-final", publication, environment)
    final_extensions = run("fresh-process-closure-final", closure, environment)
    assert proof == final, "The served Process publication changed during the Chrome follow-up cases"
    assert extensions == final_extensions, "The served Process extension closure changed during the Chrome follow-up cases"
    if failed or world_failed:
        raise SystemExit(f"Chrome follow-up cases failed: {', '.join(failed + world_failed)}")


if __name__ == "__main__":
    main()
