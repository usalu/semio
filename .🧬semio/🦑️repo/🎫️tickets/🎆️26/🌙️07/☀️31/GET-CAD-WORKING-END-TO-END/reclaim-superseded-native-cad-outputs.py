import argparse
import contextlib
import fcntl
import json
import os
from pathlib import Path
import stat
import subprocess
import time

ROOT = Path("/Users/ueli/t/cad-test-b/debug/build")
BACKING = Path(".cache/b/r")
FLOOR = 10 * 1024**3
CANDIDATES = [
    ("semio-s-artifact-flow-flow-unit-tests-2", "d04506d969cc848b", "1af689d836036537"),
    ("semio-s-artifact-stdio-semio-model-io", "fe015555e25907b6", "edef938c1af254e3"),
    ("semio-s-artifact-cad-cad-editor-fixture-dispatch", "e18880fe9fa3f2b1", "f9244f1e9f85fb8d"),
    ("semio-s-artifact-cad-cad-editor-fixture-dispatch", "ab288094cfb3288a", "fa0ecbf2f59b26fe"),
    ("semio-s-artifact-stdio-semio-brep-member", "a3530a4fb066c7e7", "8406c0772de7a90b"),
    ("semio-s-artifact-stdio-semio-brep-member", "bc1c31716af3db31", "8406c0772de7a90b"),
    ("semio-s-artifact-stdio-semio-model-member", "7be0c34540809aee", "3fb6e459f207322a"),
    ("semio-s-artifact-stdio-semio-model-member", "f812f23a74146158", "3fb6e459f207322a"),
    ("semio-s-artifact-stdio-semio-presentation-member", "e0d8a5e1adaecc93", "c8e7378436c3378d"),
    ("semio-s-artifact-stdio-semio-presentation-member", "1782a786203e9892", "c8e7378436c3378d"),
    ("semio-s-artifact-stdio-semio-brep-member", "f52f952743b5b50a", "8406c0772de7a90b"),
    ("semio-s-artifact-stdio-semio-model-member", "58ef0f2511f15df3", "3fb6e459f207322a"),
    ("semio-s-artifact-stdio-semio-presentation-member", "9af5f69d29b82aeb", "c8e7378436c3378d"),
    ("semio-s-artifact-stdio-txt-tests", "dbd46fef1dd805d5", "9cb27b72ec4b3dda"),
    ("semio-s-artifact-stdio-txt-tests", "40ea148f9072ec06", "9cb27b72ec4b3dda"),
    ("semio-s-artifact-stdio-semio-graph-editor", "4cfe8462ce0d9f64", "1fec9823e85de8fd"),
    ("semio-s-artifact-stdio-semio-graph-editor", "be35ea63f2c7144a", "1fec9823e85de8fd"),
    ("semio-s-artifact-stdio-binary-mutations", "8436e81092487bf6", "5aeadf0db5a7e115"),
    ("semio-s-artifact-stdio-binary-mutations", "7418ee03e0f30124", "5aeadf0db5a7e115"),
    ("semio-s-artifact-stdio-semio-document-member", "d60f6a5602f34ba7", "82c540c2465d31e8"),
    ("semio-s-artifact-stdio-semio-document-member", "575b1babd413b3bf", "82c540c2465d31e8"),
]
IDENTITY = ("rustc", "features", "declared_features", "target", "profile", "path", "rustflags", "config", "compile_kind")

def unit(group, key):
    directory = ROOT / group / key
    if directory.resolve() != directory:
        raise ValueError(f"Redirected unit: {directory}")
    fingerprints = list((directory / "fingerprint").glob("*.json"))
    if len(fingerprints) != 1:
        raise ValueError(f"Ambiguous fingerprint: {directory}")
    name = fingerprints[0].stem
    if name.startswith("test-lib-"):
        artifact = f"{name.removeprefix('test-lib-')}-{key}"
    elif name.startswith("lib-"):
        artifact = f"lib{name.removeprefix('lib-')}-{key}.rlib"
    else:
        raise ValueError(f"Unknown output role: {name}")
    data = json.loads(fingerprints[0].read_text())
    output = directory / "out" / artifact
    info = output.lstat()
    if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
        raise ValueError(f"Unexpected output: {output}")
    return directory, output, info, (fingerprints[0].name, output.name.replace(f"-{key}", "-", 1), *(data[k] for k in IDENTITY))

def available():
    result = os.statvfs(BACKING)
    return result.f_bavail * result.f_frsize

def no_open_files(paths):
    result = subprocess.run(["/usr/sbin/lsof", "-nP", "-w", "--", *map(str, paths)],
                            capture_output=True, text=True, timeout=20)
    if result.returncode != 1 or result.stdout.strip() or result.stderr.strip():
        raise ValueError("Scratch outputs have an open consumer or their custody could not be established")

def no_scratch_command():
    result = subprocess.run(["/bin/ps", "-ax", "-o", "command="], capture_output=True,
                            check=True, text=True, timeout=5)
    if str(ROOT.parents[1]) in result.stdout:
        raise ValueError("A command names the scratch build root")

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    if ROOT.resolve() != ROOT or ROOT.stat().st_dev != BACKING.stat().st_dev:
        raise ValueError("Scratch outputs do not occupy the compiler backing device")
    before = available()
    if before >= FLOOR:
        print(json.dumps({"before": before, "after": before, "floor": FLOOR, "retired": []}))
        return
    no_scratch_command()
    accepted = []
    with contextlib.ExitStack() as locks:
        for group, key, successor in CANDIDATES:
            try:
                directory, output, old, identity = unit(group, key)
                _, keep, newer, keep_identity = unit(group, successor)
            except FileNotFoundError:
                continue
            if identity != keep_identity or newer.st_mtime_ns <= old.st_mtime_ns or time.time() - old.st_mtime < 24*3600:
                print(json.dumps({"skip": str(output), "reason": "replacement identity or age"}), flush=True)
                continue
            fd = os.open(directory / ".lock", os.O_RDWR | os.O_NOFOLLOW)
            locks.callback(os.close, fd)
            if not stat.S_ISREG(os.fstat(fd).st_mode):
                raise ValueError(f"Unexpected unit lock: {directory}")
            try:
                fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError:
                print(json.dumps({"skip": str(output), "reason": "held unit lock"}), flush=True)
                continue
            accepted.append((output, old, keep, newer))
        if accepted:
            no_open_files([row[0] for row in accepted])
        retired = []
        for output, old, keep, newer in accepted:
            current, survivor = output.lstat(), keep.lstat()
            if (current.st_dev,current.st_ino,current.st_mtime_ns,current.st_size,current.st_nlink) != (old.st_dev,old.st_ino,old.st_mtime_ns,old.st_size,old.st_nlink) or (survivor.st_dev,survivor.st_ino,survivor.st_mtime_ns,survivor.st_size) != (newer.st_dev,newer.st_ino,newer.st_mtime_ns,newer.st_size):
                raise ValueError(f"Output changed during custody checks: {output}")
            if args.apply and available() >= FLOOR:
                break
            print(json.dumps({"remove" if args.apply else "plan": str(output), "keep": str(keep),
                              "allocatedBytes": old.st_blocks*512}), flush=True)
            if args.apply:
                output.unlink()
                retired.append(str(output))
        print(json.dumps({"before": before, "after": available(), "floor": FLOOR, "retired": retired}), flush=True)

if __name__ == "__main__":
    main()
