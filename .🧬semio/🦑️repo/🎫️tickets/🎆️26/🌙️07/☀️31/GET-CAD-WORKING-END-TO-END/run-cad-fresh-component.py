"""🧊️ Own a uniquely named CAD build and retain its held-source witness."""
import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import subprocess
import time

HERE = Path(__file__).resolve().parent
GENERATED = HERE / "🗑️generated"
spec = importlib.util.spec_from_file_location("cad_component_owner", HERE / "run-cad-obj-component.py")
owner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(owner)


def digest_bytes(data):
    return hashlib.sha256(data).hexdigest()


def process_alive(pid):
    """👤️ Check process existence without sending a termination signal."""
    if pid <= 0:
        return False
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
            return False
        try:
            code = wintypes.DWORD()
            return bool(kernel.GetExitCodeProcess(handle, ctypes.byref(code))) and code.value == 259
        finally:
            kernel.CloseHandle(handle)
    try:
        os.kill(pid, 0)
        return True
    except (OSError, OverflowError):
        return False


def attest_source(root, snapshot, tracked, manifest):
    """🛂️ Verify the exact mounted snapshot and tracked inputs under its live lease."""
    root = root.resolve(strict=True)
    manifest = manifest.resolve(strict=True)
    if not manifest.is_relative_to(root):
        raise ValueError("compiler artifact is outside the snapshot")
    receipt_path = root.with_name(root.name + ".receipt.json")
    owner_path = root.with_name(root.name + ".lock") / "owner"
    owner_id = owner_path.read_text(encoding="utf-8").strip()
    receipt_bytes = receipt_path.read_bytes()
    receipt = json.loads(receipt_bytes)
    full = receipt.get("digest", "")
    live_root = receipt.get("liveRoot")
    if (not owner_id.isdecimal() or not process_alive(int(owner_id)) or receipt.get("consistent") is not True
            or not re.fullmatch(r"sha256:[a-f0-9]{64}", full) or not full.startswith(snapshot)
            or not isinstance(live_root, str) or not Path(live_root).is_absolute()
            or Path(live_root).resolve() != owner.ROOT.resolve()
            or Path(receipt.get("snapshotRoot", "")).resolve() != root):
        raise ValueError("live source receipt does not identify this snapshot")
    if any(owner.digest(root / path) != wanted for path, wanted in tracked.items()):
        raise ValueError("tracked source differs from invocation")
    if (owner_path.read_text(encoding="utf-8").strip() != owner_id or not process_alive(int(owner_id))
            or receipt_path.read_bytes() != receipt_bytes):
        raise ValueError("source lease changed while observing")
    return {"snapshot": snapshot, "fullSnapshot": full, "sourceRoot": str(root), "leaseOwner": int(owner_id),
            "snapshotReceiptSha256": digest_bytes(receipt_bytes),
            "trackedSources": {str(path): sha for path, sha in tracked.items()}}


def find_source(manifest, snapshot, tracked):
    """🔎️ Find the held snapshot containing a compiler-reported manifest."""
    for root in manifest.parents:
        if root.with_name(root.name + ".receipt.json").is_file():
            return attest_source(root, snapshot, tracked, manifest)
    raise ValueError("no held source receipt for compiler manifest")


def component_command():
    """🦀️ Name the exact standard CAD Wasm owner command."""
    return ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1",
            "--", "build", "--manifest-path", str(owner.ROOT / "🌎️hub/Cargo.toml"),
            "-p", "semio-hub-cad-component", "--lib", "--target", "wasm32-wasip2", "--message-format=json"]


def resource_restart_evidence(text, driver, command, tracked, is_present):
    """🛂️ Admit only the exact retired pre-compilation typed disk refusal."""
    if is_present(91944) or is_present(91905):raise ValueError("prior owner absence is not established")
    if driver.splitlines()!=["Warm CAD owner PID 91944; verified predecessor exit 137 and no live predecessor owner"]:raise ValueError("prior driver identity is ambiguous")
    lines=text.splitlines()
    commands=[line.removeprefix("Scoped CAD component build ") for line in lines if line.startswith("Scoped CAD component build ")]
    try:
        if len(commands)!=1 or json.loads(commands[0])!=command:raise ValueError("different prior owner command")
    except (ValueError,TypeError) as error:raise ValueError("different prior owner command") from error
    sources=[]
    for line in lines:
        if line.startswith("Source at invocation "):
            match=re.fullmatch(r"Source at invocation ([a-f0-9]{64}) (.+)",line)
            if not match:raise ValueError("invalid prior source row")
            sources.append((Path(match.group(2)),match.group(1)))
    if len(sources)!=len(tracked) or len(dict(sources))!=len(sources) or dict(sources)!=tracked:raise ValueError("tracked corrective sources changed")
    snapshots=re.findall(r"(?m)^Source snapshot (sha256:[a-f0-9]{12,64}): [^\n]*This run reads only the snapshot[^\n]*$",text)
    terminals=list(re.finditer(r"(?m)^repo cargo exit (-?\d+)$",text))
    refusals=list(re.finditer(r"(?m)^Partition / has only [0-9.]+ GiB free \([0-9.]+% used\): this command needs [0-9.]+ GiB \([^\n]+\), after automatic collection\. Largest consumers: .+$",text))
    if len(snapshots)!=1 or len(terminals)!=1 or terminals[0].group(1)!="1" or text[terminals[0].end():].strip() or len(refusals)!=1 or refusals[0].start()>terminals[0].start():raise ValueError("no unique typed terminal disk refusal")
    if re.search(r'(?m)^\s*(?:Compiling|Checking|Finished|Running)\s|^\[cargo:(?:build|test)\]|"reason"\s*:\s*"(?:compiler-artifact|build-finished)"',text):raise ValueError("prior command entered compilation")
    return {"snapshot":snapshots[0],"oldLogSha256":digest_bytes(text.encode("utf-8"))}


def verify_resource_restart(tracked,command):
    """🔒️ Bind the fixed predecessor evidence to currently matching corrective sources."""
    from watch_priority_owners import alive
    previous=GENERATED/"cad-fresh-after-warden-137.log"
    driver=GENERATED/"cad-fresh-after-warden-137-driver.log"
    for path in (GENERATED/"cad-fresh-after-warden-137-receipt.json",GENERATED/"cad-fresh-after-warden-137-source-witness.json"):
        if path.exists() or path.is_symlink():raise ValueError("prior producer already published evidence")
    if previous.is_symlink() or driver.is_symlink() or not previous.is_file() or not driver.is_file():raise ValueError("regular prior evidence files required")
    first=previous.read_bytes();owner_text=driver.read_bytes()
    evidence=resource_restart_evidence(first.decode("utf-8"),owner_text.decode("utf-8"),command,tracked,alive)
    if previous.read_bytes()!=first or driver.read_bytes()!=owner_text or any(owner.digest(owner.ROOT/path)!=sha for path,sha in tracked.items()) or alive(91944) or alive(91905):raise ValueError("prior evidence or tracked sources moved during restart check")
    return evidence


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--label", required=True)
    parser.add_argument("--resource-restart-from", choices=["after-warden-137"])
    args = parser.parse_args()
    if not re.fullmatch(r"[a-z0-9-]+", args.label) or len(args.label)>32:
        parser.error("--label requires at most 32 lowercase letters, digits or hyphens")
    log_path = GENERATED / f"cad-fresh-{args.label}.log"
    witness_path = GENERATED / f"cad-fresh-{args.label}-source-witness.json"
    receipt_path = GENERATED / f"cad-fresh-{args.label}-receipt.json"
    if log_path.exists() or witness_path.exists() or receipt_path.exists():
        raise RuntimeError("unique witness and receipt paths required")
    tracked = {path: owner.digest(owner.ROOT / path) for path in owner.tracked_paths()}
    command = component_command()
    restart = None
    if args.resource_restart_from is not None:
        if args.label == args.resource_restart_from:parser.error("restart requires a new label")
        restart = verify_resource_restart(tracked, command)
        claim = GENERATED / "cad-fresh-after-warden-137-resource-restart-claim.json"
        with claim.open("x", encoding="utf-8") as evidence:
            json.dump({"version":1,"previous":args.resource_restart_from,"label":args.label,**restart},evidence,ensure_ascii=False)
            evidence.flush()
            os.fsync(evidence.fileno())
    with log_path.open("x", encoding="utf-8") as log:
        print("Scoped CAD component build", json.dumps(command, ensure_ascii=False), file=log, flush=True)
        if restart is not None:
            print("Resource-only predecessor", json.dumps(restart, ensure_ascii=False), file=log, flush=True)
        for path, sha in tracked.items():
            print("Source at invocation", sha, path, file=log, flush=True)
        if restart is not None:
            if verify_resource_restart(tracked, command) != restart:
                raise RuntimeError("resource predecessor changed before Cargo admission")
            print(f"Warm CAD owner PID {os.getpid()}; verified resource predecessor {args.resource_restart_from}", flush=True)
        else:
            print(f"CAD fresh owner PID {os.getpid()}; label {args.label}", flush=True)
        process = subprocess.Popen(command, cwd=owner.ROOT, stdout=log, stderr=subprocess.STDOUT)
        snapshot = None
        witness = None
        try:
            with log_path.open(encoding="utf-8", errors="replace") as observed:
                while True:
                    offset = observed.tell()
                    line = observed.readline()
                    if line and not line.endswith("\n"):
                        observed.seek(offset)
                        line = ""
                    if line:
                        match = re.search(r"Source snapshot (sha256:[a-f0-9]+): .*This run reads only the snapshot", line)
                        if match:
                            if snapshot is not None:
                                raise RuntimeError("multiple source snapshots")
                            snapshot = match.group(1)
                        if witness is None and snapshot and line.startswith('{"reason":"compiler-artifact"'):
                            try:
                                row = json.loads(line)
                                manifest = Path(row["manifest_path"])
                                if manifest.is_absolute():
                                    witness = find_source(manifest, snapshot, tracked)
                            except (OSError, ValueError, KeyError, TypeError, json.JSONDecodeError):
                                pass
                            if witness is not None:
                                owner.write_json(witness_path, witness)
                        continue
                    status = process.poll()
                    if status is not None:
                        break
                    time.sleep(2)
            status = process.wait()
            print("repo cargo exit", status, file=log, flush=True)
        finally:
            if process.poll() is None:
                process.terminate()
                process.wait()
    if status != 0:
        return status
    if witness is None or snapshot is None:
        raise RuntimeError("successful Cargo lacks the held-source witness")
    with log_path.open(encoding="utf-8", errors="replace") as log:
        actual_snapshot, artifact, completed = owner.read_build(log, Path(witness["sourceRoot"]) / owner.COMPONENT_MANIFEST)
    if actual_snapshot != snapshot or not completed or artifact is None or not artifact.is_file():
        raise RuntimeError("the exact successful Cargo artifact is required")
    sha = owner.digest(artifact)
    if sha == owner.REJECTED:
        raise RuntimeError("the component has the rejected artifact identity")
    owner.write_json(receipt_path, {"snapshot": snapshot, "component": str(artifact.resolve()), "sha256": sha,
        "size": artifact.stat().st_size, "trackedSources": {str(path): sha for path, sha in tracked.items()},
        "sourceWitness": {"file": witness_path.name, "sha256": owner.digest(witness_path)}})
    print("CAD component produced", sha, receipt_path, flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
