"""🧭️ Inspect exact-cut browser prerequisites without dispatching a build, test, or server."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import time

CUT = "5f47d07cc8c22f8015836e29c9339a5df1602e97f4651a768741796f7ce87e32"
SOURCE = Path("/Users/ueli/.lv/o/3f08/c/5f47d07cc8c2")
HOLD = "20261211T003750002Z-83840-i5hz7n"
RUN_ID = re.compile(r"[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+")
DIGEST = re.compile(r"[a-f0-9]{64}")

def capacity_decision(free, hard, lookahead, headroom, reachable, waiters, memory):
    return free >= hard + lookahead and headroom >= memory and reachable >= memory and waiters == 0

def publisher_owner_available(generated):
    try:
        (generated / "browser-cold-launch.owner").lstat()
    except FileNotFoundError:
        return True
    return False


def require_live_pid(pid):
    if not isinstance(pid, int) or pid <= 0:
        raise ValueError("Invalid managed process identifier")
    if os.name == "nt":
        import ctypes
        from ctypes import wintypes
        kernel = ctypes.WinDLL("kernel32", use_last_error=True)
        kernel.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
        kernel.OpenProcess.restype = wintypes.HANDLE
        kernel.GetExitCodeProcess.argtypes = [wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD)]
        kernel.GetExitCodeProcess.restype = wintypes.BOOL
        kernel.CloseHandle.argtypes = [wintypes.HANDLE]
        kernel.CloseHandle.restype = wintypes.BOOL
        handle = kernel.OpenProcess(0x1000, False, pid)
        if not handle:
            raise ValueError("Managed process is not accessible")
        try:
            code = wintypes.DWORD()
            if not kernel.GetExitCodeProcess(handle, ctypes.byref(code)) or code.value != 259:
                raise ValueError("Managed process is not running")
        finally:
            kernel.CloseHandle(handle)
    else:
        os.kill(pid, 0)

def live_hold(workspace, hold_run, source_root, source_digest):
    if not RUN_ID.fullmatch(hold_run) or not DIGEST.fullmatch(source_digest):
        raise ValueError("Invalid source hold identity")
    run = workspace / ".cache/f/runs" / hold_run
    state = json.loads((run / "run.json").read_text())
    records = [json.loads(line) for line in (run / "output.log").read_text().splitlines() if line.startswith('{"status":"held",')]
    if state.get("state") != "running" or len(records) != 1:
        raise ValueError("Exact hold is not running")
    held = records[0]
    if held.get("digest") != source_digest or Path(held.get("sourceRoot", "")) != source_root or not source_root.is_dir():
        raise ValueError("Exact source identity is unavailable")
    expires = state["startedAtMs"] + held["durationMinutes"] * 60000
    if time.time() * 1000 >= expires:
        raise ValueError("Recorded source hold deadline has passed")
    require_live_pid(state["pid"])
    require_live_pid(held["pid"])
    holders = source_root.parent / ".holders" / source_digest[:12]
    if not any(path.name.split("-")[0] == str(held["pid"]) for path in holders.iterdir()):
        raise ValueError("Live source holder record is absent")
    return {"run": hold_run, "pid": held["pid"], "expiresAtMs": expires}

def managed_record(workspace, identifier, kind):
    if not identifier or not RUN_ID.fullmatch(identifier):
        raise ValueError("Missing managed " + kind + " proof run")
    run = workspace / ".cache/f/runs" / identifier
    state = json.loads((run / "run.json").read_text())
    if state.get("state") != "finished" or state.get("exitCode") != 0:
        raise ValueError("Managed " + kind + " proof did not complete successfully")
    records = []
    for line in (run / "output.log").read_text().splitlines():
        try:
            value = json.loads(line)
        except (ValueError, TypeError):
            continue
        if isinstance(value, dict) and (value.get("state") == kind or value.get("kind") == kind):
            records.append(value)
    if len(records) != 1:
        raise ValueError("Expected exactly one managed " + kind + " record")
    return state, records[0]

def frontend_proof(workspace, install_root, verify_run, expected_source):
    if not expected_source or not DIGEST.fullmatch(expected_source):
        raise ValueError("Expected installer source digest is required")
    state, verified = managed_record(workspace, verify_run, "ready")
    if not state.get("command", "").startswith("repo tools exec --light python") or "bim-worker-installed-check.py" not in state.get("command", "") or verified.get("source") != expected_source:
        raise ValueError("Independent installer verification is not bound to expected source")
    selected = install_root
    pointer_file = selected / "current.json"
    pointer_bytes = pointer_file.read_bytes()
    pointer = json.loads(pointer_bytes)
    generation = pointer.get("generation")
    if not isinstance(generation, str) or not DIGEST.fullmatch(generation) or generation != verified.get("generation"):
        raise ValueError("Verified frontend is not currently selected")
    directory = selected / "g" / generation
    exe = directory / "repo"
    if Path(verified.get("binary", "")) != exe:
        raise ValueError("Frontend path differs from verification")
    with exe.open("rb") as binary:
        digest = hashlib.file_digest(binary, "sha256").hexdigest()
    pair = json.loads((directory / "pair.json").read_text())
    release = json.loads((directory / "release-source.json").read_text())
    if digest != verified.get("sha256") or pair.get("frontend") != digest or release.get("source") != expected_source or release.get("binary") != {"name": exe.name, "sha256": digest, "bytes": exe.stat().st_size}:
        raise ValueError("Frontend receipt, source or bytes do not match")
    if pointer_file.read_bytes() != pointer_bytes:
        raise ValueError("Selected frontend changed during verification")
    return {"generation": generation, "sha256": digest, "source": expected_source, "binary": str(exe), "verificationRun": verify_run}

def workspace_proof(workspace, frontend, child_run, nonce):
    if not nonce or not DIGEST.fullmatch(nonce):
        raise ValueError("Exact workspace child challenge is required")
    child_state, child = managed_record(workspace, child_run, "workspace-materializer-child")
    exe, digest, source = frontend["binary"], frontend["sha256"], frontend["source"]
    expected = ("repo capacity run --memory=768 --cpu=1 --jobs=1 -- " + exe + " dev projection")[:200]
    if child_state.get("command") != expected or child != {"version":1,"kind":"workspace-materializer-child","pid":child.get("pid"),"nonce":nonce,"toolRepo":exe,"sourceMaterializer":exe} or not isinstance(child.get("pid"), int) or child["pid"] <= 0:
        raise ValueError("Managed workspace child projection proof does not match selected frontend")
    return {"generation":frontend["generation"],"sha256":digest,"source":source,"childRun":child_run,"childPid":child["pid"]}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-root", type=Path, default=SOURCE)
    parser.add_argument("--source-cut", default=CUT)
    parser.add_argument("--hold-run", default=HOLD)
    parser.add_argument("--install-root", type=Path, default=Path.home() / ".local/share/semio/repo")
    parser.add_argument("--frontend-run")
    parser.add_argument("--workspace-proof-run")
    parser.add_argument("--workspace-nonce")
    parser.add_argument("--expected-source")
    args = parser.parse_args()
    workspace = Path.cwd()
    result = {}
    try:
        available = publisher_owner_available(Path(__file__).parent / "🗑️generated")
        result["publisherOwner"] = {"ok": True} if available else {"ok": False, "reason": "Publisher owner marker exists"}
    except OSError as error:
        result["publisherOwner"] = {"ok": False, "reason": str(error)}
    for name, operation in (("sourceHold", lambda: live_hold(workspace, args.hold_run, args.source_root, args.source_cut)), ("frontend", lambda: frontend_proof(workspace, args.install_root, args.frontend_run, args.expected_source))):
        try:
            result[name] = {"ok": True, "evidence": operation()}
        except (OSError, ValueError, KeyError, TypeError, json.JSONDecodeError) as error:
            result[name] = {"ok": False, "reason": str(error)}
    try:
        if not result["frontend"]["ok"]:
            raise ValueError("Verified frontend is required")
        result["workspaceProof"] = {"ok": True, "evidence": workspace_proof(workspace, result["frontend"]["evidence"], args.workspace_proof_run, args.workspace_nonce)}
    except (OSError, ValueError, KeyError, TypeError, json.JSONDecodeError) as error:
        result["workspaceProof"] = {"ok": False, "reason": str(error)}
    try:
        repo = shutil.which("repo")
        if not repo:
            raise ValueError("Registered repo binary unavailable")
        status = json.loads(subprocess.check_output([repo, "capacity", "status", "--json"], timeout=20))
        disk, host, evaluation = status["disk"], status["host"], status["evaluation"]
        if not isinstance(disk, dict) or disk.get("version") != 1 or not disk.get("enabled"):
            raise ValueError("Current enforced disk observation is unavailable")
        free, hard, lookahead = disk["volume"]["freeBytes"], disk["thresholds"]["hardBytes"], disk.get("floor", {}).get("lookaheadBytes", 0)
        headroom, reachable, waiters = evaluation["headroomMegabytes"], evaluation["reachableMegabytes"], len(status.get("waiters", []))
        resident_grants = [grant["label"] for grant in status.get("grants", []) if grant.get("label")]
        warden = status.get("warden")
        if warden is None:
            warden = {}
        if not isinstance(warden, dict):
            raise ValueError("Current memory warden observation is invalid")
        normal = host["pressure"] == "normal" and host["swapOutMegabytesPerSecond"] == 0 and not warden.get("hold", False) and disk["gc"]["state"] != "running"
        facts = {"freeBytes": free, "hardBytes": hard, "lookaheadBytes": lookahead, "headroomMegabytes": headroom, "reachableMegabytes": reachable, "waiters": waiters, "normal": normal, "residentGrants": resident_grants, "diskCollection": disk["gc"]["state"]}
        result["freshSnapshotSmoke"] = {"ok": normal and capacity_decision(free, hard, lookahead, headroom, reachable, waiters, 768), "evidence": facts}
        result["privatePublisher"] = {"ok": result["publisherOwner"]["ok"] and normal and capacity_decision(free, hard, lookahead, headroom, reachable, waiters, 2048), "evidence": facts}
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError, json.JSONDecodeError) as error:
        result["capacity"] = {"ok": False, "reason": str(error)}
    result["advisoryOnly"] = True
    print(json.dumps(result, sort_keys=True))
    return 0 if all(value.get("ok") for key, value in result.items() if key != "advisoryOnly") else 3

if __name__ == "__main__":
    raise SystemExit(main())
