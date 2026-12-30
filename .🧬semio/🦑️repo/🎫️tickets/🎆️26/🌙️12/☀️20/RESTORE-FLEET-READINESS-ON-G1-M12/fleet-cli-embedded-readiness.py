"""📐 Extract bounded readiness JSON documents embedded in the installed binaries."""

import hashlib
import json
import mmap
import os
from pathlib import Path
import runpy

HERE = Path(__file__).parent
PAIR = runpy.run_path(str(HERE / "fleet-cli-policy-pair.py"))
READY_KEYS = {"maximumOrigins", "maximumEntries", "parallelism", "originMilliseconds",
              "maximumStatusBytes", "maximumTimingsBytes", "recentHours"}


def documents(data, source):
    """🔬 Decode only complete matching JSON documents under a fixed byte bound."""
    n = 0
    prefix = source[:133]
    limit = 192 * 1024
    while True:
        found = data.find(prefix, n)
        if found < 0:
            return
        n = found + len(prefix)
        fragment = data[found:found + limit].decode("utf-8", errors="replace")
        try:
            obj, end = json.JSONDecoder().raw_decode(fragment)
            exact = fragment[:end].encode("utf-8")
            if exact != data[found:found + len(exact)]:
                raise ValueError("invalid UTF-8 in embedded JSON")
        except ValueError:
            continue
        yield found, obj, hashlib.sha256(exact).hexdigest()


def read(path, source):
    """🪪 Confirm file identity and summarize the embedded limits without dumping them."""
    with path.open("rb") as stream:
        first = os.fstat(stream.fileno())
        if not 4096 <= first.st_size <= 384 * 1024**2:
            raise ValueError("installed executable is outside the observation bound")
        with mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as data:
            matches = list(documents(data, source))
        last = os.fstat(stream.fileno())
    signature = lambda info: (info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns)
    if signature(first) != signature(last) or signature(first) != signature(path.stat()):
        raise ValueError("installed executable changed during the scan")
    decoded = []
    for offset, obj, digest in matches:
        values = obj.get("definitions", {}).get("WorkerReadPolicy", {}).get("const", {})
        missing = sorted(key for key in READY_KEYS if type(values.get(key)) is not int or values[key] < 0)
        decoded.append({"offset": offset, "jsonDigest": digest, "missingOrInvalidNumericKeys": missing,
                        "knownKeys": sorted(values)})
    return {"generation": path.parent.name, "documents": decoded}


def main():
    """📦 Check the installed pair without starting or changing services."""
    source = PAIR["POLICIES"]["workerRead"].read_bytes()
    base = Path.home() / ".local/share/semio/repo/g"
    paths = sorted(base.glob("*/repo"))
    if not 1 <= len(paths) <= 5:
        raise ValueError("unexpected installed generation count")
    for path in paths:
        print(json.dumps(read(path, source)))


if __name__ == "__main__":
    main()
