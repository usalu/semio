"""📦️ Stage and independently verify the production Draw candidate after its managed producers finish."""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory
import time

DESCRIBE = "20261230T152647370Z-22484-8gl5yg"
FRONTEND = "20261230T152647381Z-22483-wus7xc"
PRODUCERS = (
    (DESCRIBE, "repo capacity run --memory=1280 -- repo ./📜️script.ts dev browser-describe draw"),
    (FRONTEND, "repo capacity run --memory=1152 -- repo ./📜️script.ts dev browser-build draw release"),
)
VITE_OUTPUT = Path(".cache/b/p/m/vite/release/a278957b8eb9dca2/out")
DRAW_CORE = Path(".cache/b/p/m/browser/release/modules/🖍️draw/semio_hub_draw_component.core.wasm")
TICKET = Path(__file__).resolve().parent


def producer_ready(record: dict, run_id: str, expected_command: str) -> bool:
    if record.get("id") != run_id or record.get("command") != expected_command:
        raise ValueError(f"Producer receipt mismatch for {run_id}")
    state = record.get("state")
    if state == "running":
        return False
    if state == "finished" and record.get("exitCode") == 0:
        return True
    raise ValueError(f"Producer {run_id} ended without a successful build: {state}, {record.get('exitCode')}")


def producer_record(run_id: str) -> dict:
    if not re.fullmatch(r"[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+", run_id):
        raise ValueError(f"Invalid managed run ID: {run_id}")
    try:
        response = subprocess.run(
            ["repo", "run-record", "show", run_id, "--json"],
            check=True, capture_output=True, encoding="utf-8", timeout=15,
        )
    except (subprocess.TimeoutExpired, subprocess.CalledProcessError) as error:
        local = Path.cwd() / ".cache" / "f" / "runs" / run_id / "run.json"
        if not local.is_file() or local.is_symlink():
            raise
        try:
            record = json.loads(local.read_bytes())
        except (OSError, ValueError):
            raise error from None
        if (not isinstance(record, dict) or record.get("version") != 1
                or record.get("id") != run_id or not isinstance(record.get("command"), str)
                or not isinstance(record.get("state"), str)
                or (record["state"] == "finished" and type(record.get("exitCode")) is not int)):
            raise
        return record
    return json.loads(response.stdout)


def stage(workspace: Path, candidate: Path) -> None:
    vite = workspace / VITE_OUTPUT
    core = workspace / DRAW_CORE
    witness = vite / ".semio-vite-sources.json"
    if not witness.is_file() or witness.is_symlink() or not core.is_file() or core.is_symlink():
        raise ValueError("Completed producers did not expose a regular Vite source witness and native Draw core")
    if candidate.exists() or candidate.is_symlink():
        raise ValueError(f"Candidate path already exists: {candidate}")
    print(f"Staging Draw release in {candidate}", flush=True)
    with TemporaryDirectory(prefix="r-", dir=candidate.parent) as temporary:
        staged = Path(temporary) / "out"
        subprocess.run(
            ["repo", "./📜️script.ts", "dev", "browser-pack", "draw", str(vite), str(staged)],
            cwd=workspace, env={**os.environ, "SEMIO_RELEASE_KIND": "release"}, check=True,
        )
        subprocess.run(
            [
                "repo", "tools", "exec", "--light", "python", "--", "-B",
                str(TICKET / "verify-pages-inventory-dec28.py"), str(staged),
                "--release", "--workspace", str(workspace), "--draw-core", str(core), "--vite-dist", str(vite),
            ],
            cwd=workspace, check=True,
        )
        if candidate.exists() or candidate.is_symlink():
            raise ValueError(f"Candidate path already exists: {candidate}")
        staged.rename(candidate)
    print(f"Verified Draw release candidate ready for browser acceptance: {candidate}", flush=True)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--candidate", required=True, help="Short and unused ticket-generated subdirectory name")
    parser.add_argument("--watch", action="store_true", help="Wait for these exact managed producers")
    args = parser.parse_args()
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,15}", args.candidate):
        parser.error("Use a short lowercase candidate directory name")
    workspace = Path.cwd()
    if not (workspace / "📜️script.ts").is_file() or not TICKET.is_relative_to(workspace):
        parser.error("Run from the shared semio workspace")
    output = TICKET / "🗑️generated" / args.candidate
    last_waiting = None
    while True:
        try:
            waiting = [run_id for run_id, command in PRODUCERS if not producer_ready(producer_record(run_id), run_id, command)]
        except (subprocess.TimeoutExpired, subprocess.CalledProcessError) as error:
            print(f"Could not observe the producer receipt: {error}", flush=True)
            if not args.watch:
                return 2
        else:
            if not waiting:
                stage(workspace, output)
                return 0
            if waiting != last_waiting:
                print(f"Waiting for Draw producer receipts: {', '.join(waiting)}", flush=True)
                last_waiting = waiting
            if not args.watch:
                return 0
        time.sleep(30)


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except KeyboardInterrupt:
        raise SystemExit(130)
    except ValueError as error:
        raise SystemExit(str(error))
