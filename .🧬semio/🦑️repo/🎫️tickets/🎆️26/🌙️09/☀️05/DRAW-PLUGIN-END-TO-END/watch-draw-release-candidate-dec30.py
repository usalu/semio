"""📦️ Stage and independently verify the production Draw candidate after its managed producers finish."""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import re
import runpy
import signal
import subprocess
from tempfile import NamedTemporaryFile, TemporaryDirectory
import time

DESCRIBE = os.environ.get("SEMIO_DRAW_NATIVE_RUN", "20270101T103925219Z-15475-hldray")
FRONTEND = "20270101T103925231Z-15474-53z1x9"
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


FRONTEND_COMMAND = ["repo", "capacity", "run", "--memory=1152", "--", "repo", "./📜️script.ts", "dev", "browser-build", "draw", "release"]
RUN_HEADER = re.compile(r"^(?:Run|Lauf) ([0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+): (?:output and log are kept on this machine in|Ausgabe und Protokoll liegen auf dieser Maschine in) ")


def verify_native_publication(workspace: Path, producer: dict) -> dict:
    verify = runpy.run_path(str(TICKET / "verify-pages-inventory-dec28.py"))["verify_native_producer"]
    return verify(workspace, (workspace / DRAW_CORE).parent, producer)


def verify_frontend_publication(workspace: Path, producer: dict) -> dict:
    verify = runpy.run_path(str(TICKET / "verify-pages-inventory-dec28.py"))["verify_vite_producer"]
    return verify(workspace, workspace / VITE_OUTPUT, producer)


def launch_frontend(workspace: Path) -> str:
    child = subprocess.Popen(FRONTEND_COMMAND, cwd=workspace, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, encoding="utf-8", bufsize=1)
    run_id = None
    try:
        for line in child.stdout:
            if run_id is None and (header := RUN_HEADER.match(line)):
                run_id = header.group(1)
            print(line if len(line) < 8192 else "[frontend] managed artifact record written to its run log\n", end="", flush=True)
        code = child.wait()
    except KeyboardInterrupt:
        child.send_signal(signal.SIGINT)
        child.wait()
        raise
    if code != 0 or run_id is None:
        raise ValueError("The governed frontend producer did not finish with its managed run ID")
    return run_id


def ordered_frontend(workspace: Path, policy_path: Path) -> str:
    raw = policy_path.read_bytes()
    policy = json.loads(raw)
    native = policy.get("nativeProducer")
    frontend = policy.get("viteProducer")
    if native != {"id": DESCRIBE, "command": PRODUCERS[0][1]} or not isinstance(frontend, dict) or frontend.get("command") != PRODUCERS[1][1]:
        raise ValueError("Pinned producer policy changed before ordered build")
    if not producer_ready(producer_record(DESCRIBE), DESCRIBE, PRODUCERS[0][1]):
        raise ValueError("Pinned native producer is still running")
    native_files = verify_native_publication(workspace, native)
    run_id = launch_frontend(workspace)
    if not producer_ready(producer_record(run_id), run_id, PRODUCERS[1][1]):
        raise ValueError("Frontend producer has no successful terminal receipt")
    fresh = {"id": run_id, "command": PRODUCERS[1][1]}
    verify_frontend_publication(workspace, fresh)
    if verify_native_publication(workspace, native) != native_files:
        raise ValueError("Pinned native generation changed during frontend build")
    if policy_path.read_bytes() != raw:
        raise ValueError("Producer policy changed during frontend build")
    policy["viteProducer"] = fresh
    temporary = None
    try:
        with NamedTemporaryFile(mode="w", encoding="utf-8", dir=policy_path.parent, prefix=".draw-policy-", suffix=".json", delete=False) as stream:
            temporary = Path(stream.name)
            json.dump(policy, stream, ensure_ascii=False, indent=2)
            stream.write("\n")
            stream.flush()
            os.fsync(stream.fileno())
        if policy_path.read_bytes() != raw:
            raise ValueError("Producer policy changed before pinning frontend")
        temporary.replace(policy_path)
    finally:
        if temporary is not None:
            temporary.unlink(missing_ok=True)
    print(f"Pinned ordered Draw frontend producer {run_id}", flush=True)
    return run_id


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
    parser.add_argument("--ordered-frontend", action="store_true", help="Build the frontend after the pinned native generation succeeds")
    args = parser.parse_args()
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,15}", args.candidate):
        parser.error("Use a short lowercase candidate directory name")
    workspace = Path.cwd()
    if not (workspace / "📜️script.ts").is_file() or not TICKET.is_relative_to(workspace):
        parser.error("Run from the shared semio workspace")
    output = TICKET / "🗑️generated" / args.candidate
    if args.ordered_frontend and (output.exists() or output.is_symlink()):
        raise ValueError(f"Candidate path already exists: {output}")
    last_waiting = None
    while True:
        try:
            required = PRODUCERS[:1] if args.ordered_frontend else PRODUCERS
            waiting = [run_id for run_id, command in required if not producer_ready(producer_record(run_id), run_id, command)]
        except (subprocess.TimeoutExpired, subprocess.CalledProcessError) as error:
            print(f"Could not observe the producer receipt: {error}", flush=True)
            if not args.watch:
                return 2
        else:
            if not waiting:
                if args.ordered_frontend:
                    ordered_frontend(workspace, TICKET / "draw-release-required-sources.json")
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
