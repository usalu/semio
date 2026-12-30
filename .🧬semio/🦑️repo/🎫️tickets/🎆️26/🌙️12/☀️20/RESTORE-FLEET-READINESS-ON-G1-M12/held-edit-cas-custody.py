"""🛟 Recover exact held edit bytes from local conflict custody or the fleet blob store."""

from collections import defaultdict
import hashlib
import json
import os
from pathlib import Path
import runpy
import shutil
import stat
import tempfile
import time

HERE = Path(__file__).parent
LOCAL = runpy.run_path(str(HERE / "held-edit-custody.py"))
RECOVERY = LOCAL["RECOVERY"]
STORE = Path("/Volumes/semio-store/v1/blobs")
OUT = RECOVERY / "g1-m12-20261227-held-ledger-exact-0618"
BUDGET = 80 * 1024**2


def sync_directory(path):
    """💾 Sync the parent namespace for the verified local archive."""
    descriptor = os.open(path, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        os.fsync(descriptor)
    finally:
        os.close(descriptor)


def copy_verified(source, digest, budget):
    """🔐 Write only an exact, stable variant into the private recovery directory."""
    data = source.lstat()
    valid = stat.S_ISREG(data.st_mode) and data.st_size <= budget[0]
    if not valid:
        return None
    target = OUT / digest[:2] / digest
    target.parent.mkdir(mode=0o700, exist_ok=True)
    identity = LOCAL["signature"]
    with os.fdopen(os.open(source, os.O_RDONLY | os.O_NOFOLLOW), "rb") as stream:
        if identity(os.fstat(stream.fileno())) != identity(data):
            return None
        with tempfile.NamedTemporaryFile(dir=target.parent, prefix=".b-", delete=False) as receipt:
            temporary = Path(receipt.name)
            try:
                content = hashlib.sha256()
                remaining = data.st_size
                while remaining:
                    block = stream.read(min(remaining, 256 * 1024))
                    if not block:
                        return None
                    content.update(block)
                    receipt.write(block)
                    remaining -= len(block)
                if stream.read(1) or content.hexdigest() != digest:
                    return None
                if identity(os.fstat(stream.fileno())) != identity(data) or identity(source.lstat()) != identity(data):
                    return None
                receipt.flush()
                os.fsync(receipt.fileno())
                os.link(temporary, target)
            finally:
                temporary.unlink(missing_ok=True)
    with target.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != digest:
            raise OSError("the recovery blob failed independent verification")
    sync_directory(target.parent)
    budget[0] -= data.st_size
    return data.st_size


def main():
    """📦 Reverify sources by digest and record recoverable variants without writing to the fleet."""
    prior = HERE / "🗑️generated" / "held-edit-custody-0618.json"
    baseline = json.loads(prior.read_bytes())
    wanted = defaultdict(list)
    for row in baseline["rows"]:
        if row["status"] == "unverified":
            wanted[row["sha256"]].append(row["path"])
    os.umask(0o077)
    if shutil.disk_usage(RECOVERY).free < 14_495_514_624 + BUDGET:
        raise OSError("insufficient space above the native disk floor")
    OUT.mkdir(mode=0o700)
    found = {}
    local_budget = [BUDGET]
    budget = [BUDGET]
    cutoff = time.monotonic() + 55
    lost = Path.cwd() / ".cache/f/lost"
    for folder, dirs, names in os.walk(lost):
        if time.monotonic() > cutoff:
            break
        for name in names:
            file = Path(folder) / name
            digest = LOCAL["observe"](file, local_budget)
            if digest not in wanted or digest in found:
                continue
            size = copy_verified(file, digest, budget)
            if size is not None:
                found[digest] = {"source": "local-conflict-custody", "bytes": size}
    attempted = 0
    for digest in sorted(set(wanted) - set(found)):
        if time.monotonic() > cutoff:
            break
        file = STORE / digest[:2] / digest
        attempted += 1
        try:
            size = copy_verified(file, digest, budget)
        except FileNotFoundError:
            continue
        if size is not None:
            found[digest] = {"source": "matching-fleet-blob", "bytes": size}
    latest = Path(".cache/f/unpublished-edits.jsonl").read_bytes()
    if hashlib.sha256(latest).hexdigest() != baseline["ledgerSha256"]:
        raise ValueError("the live held-edit ledger changed during recovery")
    receipt = {"version": 1, "ledgerSha256": baseline["ledgerSha256"], "wantedHashes": len(wanted),
               "triedFleetLooseBlobs": attempted, "found": found,
               "unverifiedPathVariants": sum(len(paths) for sha, paths in wanted.items() if sha not in found),
               "recoveredPathVariants": sum(len(wanted[sha]) for sha in found),
               "checkedLocalBytes": BUDGET - local_budget[0], "recoveredBytes": BUDGET - budget[0]}
    with (OUT / "receipt.json").open("x", encoding="utf-8") as handle:
        json.dump(receipt, handle, indent=1)
        handle.flush()
        os.fsync(handle.fileno())
    sync_directory(OUT)
    sync_directory(RECOVERY)
    print(json.dumps({key: value for key, value in receipt.items() if key != "found"}))


if __name__ == "__main__":
    main()
