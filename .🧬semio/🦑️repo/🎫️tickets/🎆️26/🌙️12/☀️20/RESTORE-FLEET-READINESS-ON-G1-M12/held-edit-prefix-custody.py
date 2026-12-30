"""📐 Recover exact historical prefixes of locally retained documents."""

from collections import defaultdict
import hashlib
import json
import os
from pathlib import Path
import runpy
import shutil
import stat
import tempfile

HERE = Path(__file__).parent
CUSTODY = runpy.run_path(str(HERE / "held-edit-custody.py"))
CAS = runpy.run_path(str(HERE / "held-edit-cas-custody.py"))
RECOVERY = CUSTODY["RECOVERY"]
SOURCE = RECOVERY / "g1-m12-20261227-held-ledger-exact-0618"
OUT = RECOVERY / "g1-m12-20261227-held-ledger-prefix-0621"
MAX_FILE = 16 * 1024**2
SCAN_LIMIT = 128 * 1024**2


def candidates(wanted):
    """🔗 Read only known local paths and exact physical paths in the custody copies."""
    root = Path.cwd()
    for name in wanted:
        p = root / name
        if p.parent.resolve().is_relative_to(root):
            yield name, "live", p
    for name, folder, token, _ in CUSTODY["source_first"](wanted, root):
        if CUSTODY["TOKEN"].fullmatch(token):
            yield name, "source-first", folder / "b" / token[:2] / token
    for name, folder, token, _ in CUSTODY["smaller_archives"](wanted):
        if CUSTODY["TOKEN"].fullmatch(token):
            yield name, folder.name.removeprefix(CUSTODY["PREFIX"] + "-"), folder / "b" / token


def stable_bytes(path, budget):
    """🧷 Read an unchanging regular file without following its final path component."""
    signature = CUSTODY["signature"]
    try:
        info = path.lstat()
        if not stat.S_ISREG(info.st_mode) or info.st_size > min(MAX_FILE, budget[0]):
            return None
        with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW), "rb") as stream:
            if signature(os.fstat(stream.fileno())) != signature(info):
                return None
            value = stream.read(info.st_size + 1)
            budget[0] -= len(value)
            if len(value) != info.st_size or signature(os.fstat(stream.fileno())) != signature(info):
                return None
        return value if signature(path.lstat()) == signature(info) else None
    except OSError:
        return None


def matches(data, wanted):
    """🧮 Match exact UTF-8-independent byte prefixes at LF boundaries, with and without LF."""
    digest = hashlib.sha256()
    start = 0
    while start < len(data):
        end = data.find(b"\n", start)
        if end < 0:
            digest.update(data[start:])
            value = digest.hexdigest()
            if value in wanted:
                yield value, len(data)
            break
        digest.update(data[start:end])
        value = digest.hexdigest()
        if value in wanted:
            yield value, end
        digest.update(b"\n")
        value = digest.hexdigest()
        if value in wanted:
            yield value, end + 1
        start = end + 1


def archive(data, digest, directory=OUT):
    """🔒 Create a private, independently checked copy of an exact matching prefix."""
    target = directory / digest[:2] / digest
    target.parent.mkdir(mode=0o700, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=target.parent, prefix=".prefix-", delete=False) as handle:
        scratch = Path(handle.name)
        try:
            handle.write(data)
            handle.flush()
            os.fsync(handle.fileno())
            os.link(scratch, target)
        finally:
            scratch.unlink(missing_ok=True)
    with target.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != digest:
            raise OSError("the reconstructed prefix failed rehashing")
    CAS["sync_directory"](target.parent)


def main():
    """🛟 Try complete old content hashes without assuming append-only authorship."""
    baseline = json.loads((HERE / "🗑️generated" / "held-edit-custody-0618.json").read_bytes())
    already = json.loads((SOURCE / "receipt.json").read_bytes())
    if already["ledgerSha256"] != baseline["ledgerSha256"]:
        raise ValueError("the two ledger observations do not match")
    want = defaultdict(set)
    for row in baseline["rows"]:
        if row["status"] == "unverified" and row["sha256"] not in already["found"]:
            want[row["path"]].add(row["sha256"])
    os.umask(0o077)
    if shutil.disk_usage(RECOVERY).free < 14_495_514_624 + SCAN_LIMIT:
        raise OSError("insufficient space above the native disk floor")
    OUT.mkdir(mode=0o700)
    found = {}
    seen = set()
    budget = [SCAN_LIMIT]
    for name, source, path in candidates(want):
        unresolved = want[name] - set(found)
        if not unresolved:
            continue
        data = stable_bytes(path, budget)
        if data is None:
            continue
        identity = name, hashlib.sha256(data).hexdigest()
        if identity in seen:
            continue
        seen.add(identity)
        for digest, size in matches(data, unresolved):
            if digest not in found:
                archive(data[:size], digest)
                found[digest] = {"path": name, "bytes": size, "source": source, "fullSourceSha256": identity[1]}
    if hashlib.sha256(Path(".cache/f/unpublished-edits.jsonl").read_bytes()).hexdigest() != baseline["ledgerSha256"]:
        raise ValueError("the held-edit ledger changed during prefix recovery")
    receipt = {"version": 1, "ledgerSha256": baseline["ledgerSha256"], "found": found,
               "unverifiedPathVariants": sum(len(variants - set(found)) for variants in want.values()),
               "checkedBytes": SCAN_LIMIT - budget[0], "recoveredBytes": sum(row["bytes"] for row in found.values())}
    with (OUT / "receipt.json").open("x", encoding="utf-8") as handle:
        json.dump(receipt, handle, ensure_ascii=False, indent=1)
        handle.flush()
        os.fsync(handle.fileno())
    CAS["sync_directory"](OUT)
    CAS["sync_directory"](RECOVERY)
    print(json.dumps({key: value for key, value in receipt.items() if key != "found"} | {"recoveredPathVariants": len(found)}))


if __name__ == "__main__":
    main()
