#!/usr/bin/env python3
"""🔬️ Rerun the complete Process3D workspace after the three focused recoveries settle."""
import os
import subprocess
import sys
import time
from pathlib import Path


TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
GENERATED = TICKET / "🗑️generated"
MANIFEST = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.toml"
RECOVERY_SCRIPT = "recover-native-runner-loss-2026-12-04.py"
FOCUSED = GENERATED / "native-runner-loss-recovery-2026-12-04"


def focused_owner_alive(pid):
    if os.name == "nt":
        probe = subprocess.run(["tasklist", "/FI", f"PID eq {pid}", "/FO", "CSV", "/NH"], capture_output=True, text=True, timeout=15, check=True)
        return f'"{pid}"' in probe.stdout
    probe = subprocess.run(["ps", "-p", str(pid), "-o", "args="], capture_output=True, text=True, timeout=15)
    return probe.returncode == 0 and RECOVERY_SCRIPT in probe.stdout


def main():
    prior = GENERATED / "full-d1203-process3d-workspace-editor-edge" / "status"
    if prior.read_text().strip() != "workspace status=1":
        raise RuntimeError("Confirmed interrupted workspace predecessor required")
    pid = int((FOCUSED / "owner.pid").read_text())
    work = GENERATED / "full-process3d-workspace-recovery-2026-12-04"
    work.mkdir()
    (work / "owner.pid").write_text(f"{os.getpid()}\n")
    print(f"Waiting for focused native recovery owner {pid}", flush=True)
    while not (FOCUSED / "outcomes.json").exists() and focused_owner_alive(pid):
        time.sleep(20)
    command = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--", "test", "--locked", "--manifest-path", MANIFEST, "--workspace", "--no-fail-fast"]
    environment = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_SOURCE_SNAPSHOT_MODE": "on", "SEMIO_SOURCE_SNAPSHOT_FRESH": "1", "RUST_MIN_STACK": "67108864", "RUST_TEST_THREADS": "1"}
    print("Starting locked Process3D workspace", flush=True)
    with (work / "tool.log").open("x") as output:
        result = subprocess.run(command, cwd=ROOT, env=environment, stdout=output, stderr=subprocess.STDOUT)
    (work / "status").write_text(f"workspace status={result.returncode}\n")
    return result.returncode


if __name__ == "__main__":
    sys.exit(main())
