"""🛰️ Submit declared native CAD preflights when the named fleet workers are ready."""

import argparse
import json
import os
from pathlib import Path
import signal
import subprocess
import time
from watch_priority_owners import claim_expired_histories

TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
WORKERS = {"g1-m04": "linux-x64", "g1-m05": "win32-x64"}
WAIT_EXPIRED = "Readiness wait ended before a test was submitted"
TESTS = (
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧪️tests/🎮️playground-engines/🧪️tests/🟦️.ts",
    "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️produced-outputs/🧪️tests/🟦️.ts",
)


def readiness(origins, worker):
    """🔎 Read the published ready hint. The typed fleet gate owns admission."""
    try:
        row = json.loads((origins / worker / "ready.json").read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return None
    return row if isinstance(row, dict) and row.get("ready") is True else None


def preflight_passed(result):
    """🧪️ Require a positive executed-test census for every declared preflight file."""
    if not isinstance(result, dict) or result.get("version") != 1 or result.get("status") != "passed":
        return False
    rows = result.get("files")
    if not isinstance(rows, list) or not all(isinstance(row, dict) for row in rows):
        return False
    return (len(rows) == len(TESTS)
            and {row.get("file") for row in rows} == set(TESTS)
            and all(row.get("status") == "passed" and type(row.get("pass")) is int and row["pass"] > 0
                    and type(row.get("fail")) is int and row["fail"] == 0
                    and not row.get("notRun") and not row.get("unverified") for row in rows))


def verify_preflight_log(path):
    """📜️ Read the single declared test-file receipt from the command output."""
    receipt = None
    with path.open(encoding="utf-8", errors="replace") as log:
        for line in log:
            if not line.startswith("{"):
                continue
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if isinstance(row, dict) and row.get("version") == 1 and "files" in row:
                if receipt is not None:
                    return False
                receipt = row
    return preflight_passed(receipt)


def resume_decision(history):
    """🧾 Resume only a completed wait that never began a remote submission."""
    rows = history.splitlines()
    terminals = [row for row in rows if row.startswith("Fleet preflight exited ")]
    if rows[-1:] == ["Fleet preflight exited 0"] and terminals == rows[-1:]:
        return "skip"
    if rows[-1:] == [WAIT_EXPIRED] and not terminals and not any(row.startswith("Worker reports ready at digest ") for row in rows):
        return "retry"
    return "refuse"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--origins", type=Path, required=True, help="Fleet store's published origins directory")
    parser.add_argument("--wait", type=int, default=21600, help="Maximum readiness wait in seconds")
    parser.add_argument("--resume-unsubmitted", action="store_true", help="Resume expired waits with no remote submission")
    parser.add_argument("--worker", choices=WORKERS, help="Limit the run to one declared platform worker")
    args = parser.parse_args()
    workers = WORKERS if args.worker is None else {args.worker: WORKERS[args.worker]}
    if not args.origins.is_dir() or args.wait <= 0:
        parser.error("Provide the published origins directory and a positive wait limit")
    if any(not Path(path).is_file() for path in TESTS):
        parser.error("Run from the repository root with both declared preflight sources")
    logs = {}
    processes = {}
    outcomes = {}
    paths = {worker: GENERATED / f"cad-platform-{platform}-fleet-preflight.log" for worker, platform in workers.items()}
    if args.resume_unsubmitted:
        try:
            histories = {worker: path.read_text(encoding="utf-8") for worker, path in paths.items()}
            decisions = {worker: resume_decision(history) for worker, history in histories.items()}
            if "refuse" in decisions.values() or "retry" not in decisions.values():
                parser.error(f"Resume requires an expired unsubmitted wait and no ambiguous preflight: {decisions}")
            pending = {worker for worker, decision in decisions.items() if decision == "retry"}
            claim_expired_histories(paths, histories, pending, GENERATED, "cad-preflight-resume")
            outcomes.update((worker, 0) for worker, decision in decisions.items() if decision == "skip")
        except OSError as error:
            parser.error(f"Cannot claim existing preflight histories: {error}")
    deadline = time.monotonic() + args.wait
    try:
        for worker, path in paths.items():
            if worker in outcomes:
                continue
            log = logs[worker] = path.open("a" if args.resume_unsubmitted else "x", encoding="utf-8", buffering=1)
            print(f"Waiting for the {worker} readiness record before submitting the platform preflight", file=log)
        while len(outcomes) < len(workers):
            for worker, platform in workers.items():
                if worker in outcomes:
                    continue
                log = logs[worker]
                if worker in processes:
                    status = processes[worker].poll()
                    if status is not None:
                        if status == 0 and not verify_preflight_log(paths[worker]):
                            print("Preflight completed without both executed test results", file=log)
                            status = 1
                        outcomes[worker] = 128 - status if status < 0 else status
                        print(f"Fleet preflight exited {status}", file=log)
                    continue
                row = readiness(args.origins, worker)
                if row is not None:
                    print(f"Worker reports ready at digest {row.get('digest')} after attempt {row.get('attempts')}", file=log)
                    command = ["repo", "fleet", "run", "--on", worker, f"--platform={platform}", "--capability=test", "--memory=3072", "--seconds=1800", "test-file", "--json", *TESTS]
                    processes[worker] = subprocess.Popen(command, env={**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_FLEET_RUN_WIRE": "0"}, stdout=log, stderr=subprocess.STDOUT)
                elif time.monotonic() >= deadline:
                    outcomes[worker] = 3
                    print(WAIT_EXPIRED, file=log)
            if len(outcomes) < len(workers):
                time.sleep(10)
        return max(outcomes.values())
    finally:
        for process in processes.values():
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=20)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()
        for log in logs.values():
            log.close()


def terminate(_signum, _frame):
    """🛑 Let the normal cleanup retire our owned fleet commands."""
    raise KeyboardInterrupt


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, terminate)
    try:
        raise SystemExit(main())
    except KeyboardInterrupt:
        raise SystemExit(130)
