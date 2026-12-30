"""🧾 Validate local change-set ledger sequencing without repairing or removing files."""

from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import stat
import sys

STAMP = re.compile(r"[0-9]{13}-[0-9]{6}-[a-z0-9][a-z0-9-]{0,39}")
LIMIT = 16 * 1024**2
FINISHED = {"set-applied", "set-rolled-back"}


def unique(items):
    """🔑 Reject ambiguous repeated object keys."""
    result = {}
    for key, value in items:
        if key in result:
            raise ValueError(f"duplicate key {key}")
        result[key] = value
    return result


def inspect(data):
    """🔎 Distinguish a closed ledger from incomplete or ambiguous evidence."""
    counts = Counter()
    opened = set()
    seen = set()
    if data and not data.endswith(b"\n"):
        return {"state": "unproven", "reason": "unterminated-record"}
    for index, line in enumerate(data.splitlines(), 1):
        try:
            row = json.loads(line, object_pairs_hook=unique)
            kind, ident = row["event"], row["id"]
            if not isinstance(ident, str) or not STAMP.fullmatch(ident):
                raise ValueError("invalid id")
            if kind == "set-applying" and ident not in seen:
                files = row["files"]
                if set(row) != {"event", "id", "files"} or not isinstance(files, list) or not files:
                    raise ValueError("invalid applying row")
                paths = set()
                for file in files:
                    if set(file) != {"path", "delete"} or type(file["delete"]) is not bool:
                        raise ValueError("invalid file record")
                    path = file["path"]
                    if not isinstance(path, str) or not path or "\\" in path or "\x00" in path or any(part in ("", ".", "..") for part in path.split("/")) or path in paths:
                        raise ValueError("unsafe or duplicate path")
                    paths.add(path)
                opened.add(ident)
                seen.add(ident)
            elif kind in FINISHED and ident in opened:
                expected = {"event", "id", "reason"} if kind == "set-rolled-back" else {"event", "id"}
                if set(row) != expected or (kind == "set-rolled-back" and not isinstance(row["reason"], str)):
                    raise ValueError("invalid terminal row")
                opened.remove(ident)
            else:
                raise ValueError("ambiguous sequence")
            counts[kind] += 1
        except (ValueError, KeyError, TypeError) as error:
            return {"state": "unproven", "reason": str(error), "row": index}
    result = {"state": "incomplete" if opened else "closed", "counts": counts, "pendingIds": sorted(opened)}
    if counts["set-rolled-back"] and not opened:
        result.update(state="unproven", reason="legacy-rollback-lacks-custody-proof")
    return result


def identity(info):
    """🪪 Identify one stable namespace entry and byte observation."""
    return info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns, info.st_ctime_ns


def read(root):
    """📂 Keep missing, unstable and residual custody separate from closed history."""
    ledger = root / "ledger.jsonl"
    before_root = root.lstat()
    if not stat.S_ISDIR(before_root.st_mode):
        raise ValueError("set directory is not a physical directory")
    with os.fdopen(os.open(ledger, os.O_RDONLY | os.O_NOFOLLOW), "rb") as stream:
        before = os.fstat(stream.fileno())
        if not stat.S_ISREG(before.st_mode) or before.st_size > LIMIT:
            raise ValueError("ledger outside regular-file scope")
        data = stream.read(LIMIT + 1)
        if identity(before) != identity(os.fstat(stream.fileno())) or identity(before) != identity(ledger.lstat()) or len(data) != before.st_size:
            raise ValueError("ledger changed during observation")
    with os.scandir(root) as entries:
        residual = []
        for count, item in enumerate(entries):
            if count > 4096:
                raise ValueError("set inventory exceeds bound")
            if item.name != "ledger.jsonl":
                residual.append(item.name)
    if identity(before_root) != identity(root.lstat()) or identity(before) != identity(ledger.lstat()):
        raise ValueError("set namespace or ledger changed during observation")
    result = inspect(data)
    if residual and result["state"] == "closed":
        result.update(state="unproven", reason="residual-set-entries")
    return {**result, "ledgerSha256": hashlib.sha256(data).hexdigest(), "ledgerBytes": len(data), "residualEntries": len(residual)}


if __name__ == "__main__":
    try:
        answer = read(Path(sys.argv[1]))
    except (OSError, ValueError) as error:
        answer = {"state": "unproven", "reason": str(error)}
    print(json.dumps(answer))
    raise SystemExit(0 if answer["state"] == "closed" else 2)
