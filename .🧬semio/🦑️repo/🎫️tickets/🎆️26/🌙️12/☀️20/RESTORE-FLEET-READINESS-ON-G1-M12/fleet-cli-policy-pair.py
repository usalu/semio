"""🔎 Observe the installed fleet diagnostic process and its embedded schema bytes."""

import ctypes
import hashlib
import json
import mmap
import os
from pathlib import Path
import subprocess
import time

BASE = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build")
POLICIES = {
    "roster": BASE / "🚢️fleet-status/🩺️why-not-ready/🔣️.json",
    "workerRead": BASE / "🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json",
}
PROBE = ["repo", "fleet", "status", "--json", "--origin=g1-m12", "--section=workers", "--language=en"]


def observe_process(process):
    """🪪 Read the concrete executable identity of the command and its children."""
    library = ctypes.CDLL("/usr/lib/libproc.dylib")
    queue = [process.pid]
    observed = set()
    for pid in queue:
        if len(queue) > 40:
            break
        path = ctypes.create_string_buffer(4096)
        if library.proc_pidpath(pid, path, len(path)):
            observed.add((pid, os.fsdecode(path.value)))
        children = (ctypes.c_int * 16)()
        library.proc_listchildpids(pid, children, ctypes.sizeof(children))
        queue.extend(child for child in children if child > 0 and child not in queue)
    return observed


def inspect(path, policies):
    """🧾 Compare exact authored schema bytes and distinctive keys in one stable binary."""
    with path.open("rb") as stream:
        first = os.fstat(stream.fileno())
        if not 4096 <= first.st_size <= 384 * 1024**2:
            return {"path": str(path), "bytes": first.st_size, "checked": False}
        with mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as data:
            digest = hashlib.sha256(data).hexdigest()
            matches = {name: data.find(content) for name, content in policies.items()}
            markers = {
                name: data.find(name.encode()) for name in
                ("worker read policy number", "bounded roster observation", "WorkerReadPolicy", "deadlineMilliseconds")
            }
        last = os.fstat(stream.fileno())
    retained = path.stat()
    identities = {(s.st_dev, s.st_ino, s.st_size, s.st_mtime_ns) for s in (first, last, retained)}
    if len(identities) != 1:
        raise RuntimeError("executable changed during observation")
    return {"path": str(path), "bytes": first.st_size, "sha256": digest, "checked": True,
            "exactSchemaOffsets": matches, "markerOffsets": markers}


def main():
    """🩺 Run the bounded read-only diagnostic and emit package identity evidence."""
    policies = {name: file.read_bytes() for name, file in POLICIES.items()}
    observed = set()
    with subprocess.Popen(PROBE, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as process:
        deadline = time.monotonic() + 1.8
        while process.poll() is None and time.monotonic() < deadline:
            observed.update(observe_process(process))
            time.sleep(0.015)
        output, error = process.communicate(timeout=15)
    print(json.dumps({"commandExit": process.returncode,
                      "workerReadPolicyPanic": b"worker read policy number" in error,
                      "unavailableSection": b"Section workers is not available" in error or b"Section workers is not available" in output,
                      "observedPrograms": len(observed),
                      "sourceSchemaSha256": {name: hashlib.sha256(data).hexdigest() for name, data in policies.items()}}))
    candidates = sorted({Path(path) for _, path in observed if Path(path).name == "repo"})
    if not candidates:
        raise RuntimeError("did not observe a repo executable")
    for path in candidates:
        print(json.dumps(inspect(path, policies)))


if __name__ == "__main__":
    main()
