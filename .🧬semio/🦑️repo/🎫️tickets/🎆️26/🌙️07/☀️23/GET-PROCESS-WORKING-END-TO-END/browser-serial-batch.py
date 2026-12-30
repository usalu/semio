#!/usr/bin/env python3
"""🦊 Run a fresh serial browser batch beneath one retained capacity grant."""
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import time
import urllib.request

from browser_preload_provenance import digest as preload_digest, reconnect_digest
from case_retry import TreeSampler, archive_attempt, suspension_evidence

TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
CASES = {
    "light": [("panels", 9533), ("docs", 9534), ("place", 9535), ("steps", 9533), ("transfer", 9534), ("history", 9535), ("viewer", 9536), ("responsive", 9541), ("locale", 9542), ("tutorial-recording", 9544), ("remove-workshop-machine", 9551), ("drop-step", 9552), ("place-de", 9566), ("remove-workshop-machine-de", 9567), ("faults", 9568), ("range", 9569), ("stock", 9570), ("hover", 9571), ("range-import", 9572)],
    "heavy": [("historyedit", 9533), ("history-reference", 9533), ("history-capability", 9533), ("world", 9534), ("viewer-copy", 9546), ("edited-roundtrip", 9545), ("machines", 9548), ("machines-all", 9535), ("machines-update", 9536), ("machines-import", 9533), ("machines-closed-glb", 9540), ("machines-metal", 9534), ("machines-concrete", 9535), ("machines-robotic", 9536), ("constraints", 9550), ("reconnect", 9543), ("interactions", 9536), ("cancel-load", 9537), ("load-trace", 9538), ("role-cycle", 9539)],
    "diagnostic": [("cdiag", 9553), ("cdiag2", 9554), ("cdiag3", 9555), ("idiag", 9556), ("mdiag", 9557), ("mexplore", 9558), ("open", 9559), ("pldiag", 9560), ("transferdiag", 9562), ("vdiag", 9563), ("wu", 9564), ("hprobe", 9565), ("viewer-close-diagnostic", 9547)],
}
ACTION = {name for stage in CASES.values() for name, _ in stage} - {"interactions", "cancel-load", "load-trace", "role-cycle"}


def selection(stage, requested):
    gated = {"history-reference": os.environ.get("PROCESS_BROWSER_HISTORY_REFERENCE") == "1",
             "history-capability": os.environ.get("PROCESS_BROWSER_HISTORY_CAPABILITY") == "1"}
    choices = [case for case in CASES.get(stage, ()) if gated.get(case[0], True)]
    if not choices or len(requested) != len(set(requested)) or any(name not in dict(choices) for name in requested):
        raise ValueError("unknown stage, duplicate or out-of-stage case")
    return [case for case in choices if not requested or case[0] in requested]


def scenario(name):
    return f"process-actions-{name}.json" if name in ACTION else f"process-{name}.json"


def verify(tag, name, process, robotic):
    definition = (TICKET / scenario(name)).read_bytes().rstrip(b"\n")
    expected = json.loads(definition)
    report = json.loads((GENERATED / f"{tag}-report.json").read_text())
    run = report["run"]
    if run.get("preloadSha256") != preload_digest(scenario(name)) or (name == "reconnect" and run.get("reconnectPreloadSha256") != reconnect_digest()):
        return False
    if run["tag"] != tag or run["scenario"] != scenario(name) or run["scenarioSha256"] != hashlib.sha256(definition).hexdigest() or run["passed"] is not True or run["expectedSteps"] != len(expected) or run["ranSteps"] != len(expected) or run["failures"] != [] or report["consoleErrors"] != []:
        return False
    return all(f"{run[key]['wasmSha256']} {run[key]['provenanceSha256']}" == value for key, value in (("hubReceipt", process), ("roboticReceipt", robotic)))


def save(path, state):
    temporary = path.with_suffix(".tmp")
    temporary.write_text(json.dumps(state, indent=2) + "\n")
    temporary.replace(path)


def require_preview_alive(pid):
    if os.name != "nt":
        os.kill(pid, 0)
        return
    import ctypes
    from ctypes import wintypes
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    kernel.OpenProcess.restype = wintypes.HANDLE
    kernel.GetExitCodeProcess.argtypes = [wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD)]
    kernel.CloseHandle.argtypes = [wintypes.HANDLE]
    handle = kernel.OpenProcess(0x1000, False, pid)
    if not handle:
        raise ProcessLookupError(f"preview supervisor {pid} is unavailable")
    try:
        code = wintypes.DWORD()
        if not kernel.GetExitCodeProcess(handle, ctypes.byref(code)) or code.value != 259:
            raise ProcessLookupError(f"preview supervisor {pid} exited")
    finally:
        kernel.CloseHandle(handle)


def wait_for_preview(pid, url, seconds, cancelled):
    deadline = time.monotonic() + seconds
    while True:
        if cancelled():
            raise InterruptedError("preview wait cancelled")
        require_preview_alive(pid)
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise TimeoutError(f"preview {url} not ready within {seconds}s")
        try:
            with urllib.request.urlopen(url, timeout=min(2, remaining)) as response:
                if 200 <= response.status < 400:
                    return
        except OSError:
            pass
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise TimeoutError(f"preview {url} not ready within {seconds}s")
        time.sleep(min(2, remaining))


def main(argv):
    if argv == ["--scenario-files"]:
        for stage in CASES:
            for name, _ in selection(stage, []):
                print(scenario(name))
        return 0
    if len(argv) < 2 or not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]{0,60}", argv[0]):
        raise ValueError("usage: browser-serial-batch.py FRESH_PREFIX light|heavy [CASE ...]")
    prefix, stage = argv[:2]
    cases = selection(stage, argv[2:])
    memory = 1800 if stage == "light" else 2600
    grant = os.environ.get("SEMIO_HOST_CAPACITY_GRANT")
    plan = json.loads(os.environ.get("SEMIO_HOST_CAPACITY_PLAN", "null"))
    if os.environ.get("SEMIO_HOST_CAPACITY") == "off" or not grant or not isinstance(plan, dict) or plan.get("id") != grant or plan.get("memoryMegabytes", 0) < memory:
        raise ValueError("batch requires a matching retained outer capacity grant")
    process, robotic = os.environ.get("EXPECTED_PROCESS_IDENTITY", ""), os.environ.get("EXPECTED_ROBOTIC_IDENTITY", "")
    if not all(re.fullmatch(r"[0-9a-f]{64} [0-9a-f]{64}", identity) for identity in (process, robotic)):
        raise ValueError("expected Process and Robotic identities are required")
    preview = os.environ.get("BROWSER_PREVIEW_PID", "")
    if preview and not re.fullmatch(r"[1-9][0-9]*", preview):
        raise ValueError("BROWSER_PREVIEW_PID must be a positive PID")
    preview_wait = os.environ.get("BROWSER_PREVIEW_WAIT_SECONDS", "300")
    if preview and (not preview_wait.isdecimal() or not 1 <= int(preview_wait) <= 3600):
        raise ValueError("BROWSER_PREVIEW_WAIT_SECONDS must be between 1 and 3600")
    GENERATED.mkdir(exist_ok=True)
    claims = [f"{prefix}-{stage}-batch", *(f"{prefix}-{name}" for name, _ in cases)]
    for tag in claims:
        if any(GENERATED.glob(f"{tag}.*")) or any(GENERATED.glob(f"{tag}-*")):
            raise ValueError(f"tag already has output: {tag}")
    for tag in claims:
        with (GENERATED / f"{tag}.claim").open("x") as claim:
            claim.write(f"{os.getpid()}\n")
    path = GENERATED / f"{prefix}-{stage}-batch.json"
    state = {"stage": stage, "grant": grant, "cases": {name: {"status": "pending"} for name, _ in cases}}
    save(path, state)
    active = None
    cancelled = None

    def stop(signum, _frame):
        nonlocal cancelled
        cancelled = signum
        if active is not None and active.poll() is None:
            active.send_signal(signum)

    old_handlers = {sig: signal.signal(sig, stop) for sig in (signal.SIGINT, signal.SIGTERM)}
    try:
        for name, port in cases:
            if cancelled is not None:
                break
            tag = f"{prefix}-{name}"
            entry = state["cases"][name]
            entry.update(status="running", tag=tag)
            save(path, state)
            if preview:
                try:
                    wait_for_preview(int(preview), os.environ.get("PROCESS_URL", "http://127.0.0.1:6022/"), int(preview_wait), lambda: cancelled is not None)
                except (OSError, ValueError) as error:
                    entry.update(status="cancelled" if cancelled is not None else "failed", error=str(error))
                    save(path, state)
                    break
            env = os.environ | {"TAG": tag, "SCENARIO": scenario(name), "BIDI_PORT": str(port), "LIGHT": "1", "BROWSER_MEMORY": str(memory), "PRELOAD_FILE": "actions-preload.js" if name in ACTION or name in ("interactions", "cancel-load") else "", "SEMIO_SCHEDULER_DIRECTORY": str(GENERATED / f"{tag}-child-scheduler")}
            retries = int(os.environ.get("BROWSER_CASE_RETRIES", "1"))
            for attempt in range(retries + 1):
                started_ms = int(time.time() * 1000)
                try:
                    with (GENERATED / f"{tag}.supervisor").open("x") as log, TreeSampler([os.getpid(), *([int(preview)] if preview else [])]) as sampler:
                        active = subprocess.Popen([str(TICKET / "run-forest-render.sh")], cwd=TICKET, env=env, stdout=log, stderr=subprocess.STDOUT)
                        if cancelled is not None:
                            active.send_signal(cancelled)
                        code = active.wait()
                    entry["exit"] = code
                    if cancelled is not None:
                        entry.update(status="cancelled", exit=code)
                    else:
                        terminal = (GENERATED / f"{tag}.status").read_text().strip()
                        passed = code == 0 and terminal == "0" and verify(tag, name, process, robotic)
                        entry.update(status="passed" if passed else "failed", exit=code, terminal=terminal)
                except (OSError, ValueError, KeyError, TypeError) as error:
                    entry.update(status="failed", error=str(error))
                finally:
                    active = None
                    save(path, state)
                if entry["status"] != "failed" or attempt == retries:
                    break
                evidence = suspension_evidence(sampler.pids, started_ms, int(time.time() * 1000))
                if not evidence:
                    break
                folder = archive_attempt(GENERATED, tag, attempt + 1)
                entry.setdefault("attempts", []).append({"folder": folder.name, "suspensions": evidence})
                entry.update(status="running")
                save(path, state)
    finally:
        for sig, old in old_handlers.items(): signal.signal(sig, old)
    if cancelled is not None:
        return 128 + cancelled
    return 0 if all(case["status"] == "passed" for case in state["cases"].values()) else 1


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except (OSError, ValueError, TypeError, json.JSONDecodeError) as error:
        print(f"browser batch refused: {error}", file=sys.stderr)
        sys.exit(2)
