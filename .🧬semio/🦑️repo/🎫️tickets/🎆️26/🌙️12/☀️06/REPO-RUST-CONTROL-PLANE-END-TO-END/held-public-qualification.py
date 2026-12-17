"""Qualify the exact retained public frontend against its held-build receipt."""

from concurrent.futures import ThreadPoolExecutor
from hashlib import file_digest
import json
import os
from pathlib import Path
import subprocess
import sys
from time import sleep


SUITES = (
    "root-hygiene-e2e.py",
    "build-report-mcp-e2e.py",
    "build-plan-mcp-e2e.py",
    "fleet-readiness-e2e.py",
    "serve-status-e2e.py",
    "stage-native-noop-e2e.py",
    "build-plan-mcp-live-smoke.py",
)


def qualification(log, frozen=False):
    key, label = ("kind", "semio-private-frozen-release") if frozen else ("reason", "semio-repo-release-qualified")
    prefix = "{" + json.dumps(key) + ":" + json.dumps(label)
    with log.open(encoding="utf-8", errors="replace") as stream:
        receipt, = [json.loads(line) for line in stream if line.startswith(prefix)]
    candidate_path, expected = (
        (receipt["frontend"]["path"], receipt["frontend"]["digest"])
        if frozen else (receipt["candidate"], receipt["sha256"])
    )
    candidate = Path(candidate_path).resolve(strict=True)
    generated = (Path(__file__).parent / "🗑️generated").resolve(strict=True)
    if not candidate.is_relative_to(generated) or candidate.name not in {"repo", "repo.exe"}:
        raise ValueError(f"{candidate} is outside the private retained-artifact destination")
    with candidate.open("rb") as stream:
        digest = file_digest(stream, "sha256").hexdigest()
    if digest != expected:
        raise ValueError(f"{candidate} differs from its release receipt")
    return candidate, digest


def run(candidate, suite, *args):
    script = Path(__file__).with_name(suite)
    try:
        result = subprocess.run(
            [sys.executable, script, candidate, *args],
            capture_output=True, encoding="utf-8", timeout=150,
        )
        return result.returncode, result.stderr, result.stdout
    except subprocess.TimeoutExpired as error:
        return 124, str(error), ""


def producer_is_alive(pid):
    if pid <= 0:
        return False
    if os.name == "nt":
        import ctypes
        from ctypes import wintypes
        kernel = ctypes.WinDLL("kernel32", use_last_error=True)
        kernel.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
        kernel.OpenProcess.restype = wintypes.HANDLE
        kernel.GetExitCodeProcess.argtypes = [wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD)]
        kernel.CloseHandle.argtypes = [wintypes.HANDLE]
        handle = kernel.OpenProcess(0x1000, False, pid)
        if not handle:
            return ctypes.get_last_error() == 5
        try:
            code = wintypes.DWORD()
            return not kernel.GetExitCodeProcess(handle, ctypes.byref(code)) or code.value == 259
        finally:
            kernel.CloseHandle(handle)
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        return True
    return True


def wait_for_run(log):
    metadata = log.with_name("run.json")
    previously_absent = False
    while True:
        try:
            state = json.loads(metadata.read_bytes())
        except json.JSONDecodeError:
            sleep(2)
            continue
        if state.get("state") in {"finished", "failed", "cancelled"}:
            if state.get("state") != "finished" or state.get("exitCode") != 0:
                raise RuntimeError(f"Held run ended with exit {state.get('exitCode')}")
            return
        absent = not producer_is_alive(int(state["pid"]))
        if absent and previously_absent:
            raise RuntimeError(f"Held producer {state['pid']} left before writing a terminal outcome")
        previously_absent = absent
        sleep(3)

def main():
    log = Path(sys.argv[1])
    if "--wait" in sys.argv[2:]:
        wait_for_run(log)
    candidate, digest = qualification(log, frozen="--frozen" in sys.argv[2:])
    print(json.dumps({"candidate": str(candidate), "sha256": digest}), flush=True)
    failed = False
    with ThreadPoolExecutor(max_workers=3) as executor:
        operations = {suite: executor.submit(run, candidate, suite) for suite in SUITES}
        for suite, operation in operations.items():
            status, diagnostic, output = operation.result()
            print(json.dumps({"suite": suite, "status": status}), flush=True)
            if status:
                failed = True
                print(diagnostic[-2500:] or output[-1500:], flush=True)
    if "--go-fresh" in sys.argv[2:]:
        for selector in ("implicit", "prototype", "release"):
            status, diagnostic, output = run(candidate, "go-native-fresh-plan-probe.py", selector)
            print(json.dumps({"suite": "go-native-fresh-plan-probe.py", "selector": selector, "status": status}), flush=True)
            print(output.rstrip() if status == 0 else diagnostic[-2500:] or output[-1500:], flush=True)
            failed |= status != 0
    if "--scoped-inputs" in sys.argv[2:]:
        status, diagnostic, output = run(candidate, "scoped-inputs-public-smoke.py")
        print(json.dumps({"suite": "scoped-inputs-public-smoke.py", "status": status}), flush=True)
        print(output.rstrip() if status == 0 else diagnostic[-2500:] or output[-1500:], flush=True)
        failed |= status != 0
    if "--system-tool-miss-bun" in sys.argv[2:]:
        bun, = [sys.argv[index + 1] for index, value in enumerate(sys.argv[:-1]) if value == "--system-tool-miss-bun"]
        status, diagnostic, output = run(candidate, "system-tool-miss-public-smoke.py", bun, "--sha256", digest)
        print(json.dumps({"suite": "system-tool-miss-public-smoke.py", "status": status}), flush=True)
        print(output.rstrip() if status == 0 else diagnostic[-2500:] or output[-1500:], flush=True)
        failed |= status != 0
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
