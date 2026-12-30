"""🗂️ Verify content-addressed custody of every locally recorded held edit."""

from collections import Counter, defaultdict
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import sqlite3
import stat
import time

HERE = Path(__file__).parent
RECOVERY = Path.home() / ".local/share/semio/replica-recovery"
PREFIX = "g1-m12-20261227"
DIGEST = re.compile(r"[0-9a-f]{64}")
TOKEN = re.compile(r"[0-9a-f]{12}")
ARCHIVES = ("visible", "current-42", "supplement", "live-download-claims", "tracked-delta",
            "tracked-follow-up-0400", "tracked-follow-up-0446", "tracked-follow-up-0506",
            "tracked-follow-up-0530", "tracked-follow-up-0550", "tracked-follow-up-0612")
BYTE_LIMIT = 256 * 1024**2


def signature(info):
    """🔐 Identify a regular file observation and detect concurrent modification."""
    return info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns, info.st_ctime_ns


def observe(path, budget):
    """👁️ Read and hash only a stable bounded regular file, without following a final link."""
    try:
        meta = path.lstat()
        if not stat.S_ISREG(meta.st_mode) or meta.st_size > budget[0]:
            return None
        with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW), "rb") as stream:
            before = signature(os.fstat(stream.fileno()))
            if before != signature(meta):
                return None
            digest = hashlib.file_digest(stream, "sha256").hexdigest()
            budget[0] -= meta.st_size
            after = signature(os.fstat(stream.fileno()))
        return digest if before == after == signature(path.lstat()) else None
    except OSError:
        return None


def source_first(wanted, root):
    """🔗 Resolve scoped absolute-path observations through the readonly recovery index."""
    folder = RECOVERY / f"{PREFIX}-source-first"
    index = folder / "index.sqlite"
    if index.with_name("index.sqlite-wal").exists():
        raise ValueError("the source-first index has an unsettled WAL")
    paths = {str(root / name): name for name in wanted}
    progress_deadline = time.monotonic() + 50
    with sqlite3.connect(index.as_uri() + "?mode=ro&immutable=1", uri=True) as db:
        db.set_progress_handler(lambda: int(time.monotonic() >= progress_deadline), 5000)
        placeholders = ",".join("?" for _ in paths)
        rows = db.execute(f"SELECT path,metadata FROM observed WHERE path IN ({placeholders})", tuple(paths)).fetchall()
        for absolute, metadata in rows:
            meta = json.loads(metadata)
            if not stat.S_ISREG(meta["mode"]):
                continue
            row = db.execute("SELECT id,sha FROM links WHERE dev=? AND ino=?", (meta["dev"], meta["ino"])).fetchone()
            if row:
                yield paths[absolute], folder, row[0], row[1]


def smaller_archives(wanted):
    """📂 Compare only exact target rows in the selected incremental manifests."""
    for label in ARCHIVES:
        folder = RECOVERY / f"{PREFIX}-{label}"
        with (folder / "manifest.jsonl").open(encoding="utf-8") as stream:
            for line in stream:
                row = json.loads(line)
                name, token = row["path"], row.get("id")
                if name in wanted and token is not None and row.get("stable", True):
                    yield name, folder, token, row.get("clone_sha256", row.get("sha256"))


def main():
    """🧾 Compare every exact ledger content variant with stable local custody bytes."""
    root = Path.cwd()
    ledger = root / ".cache/f/unpublished-edits.jsonl"
    before = signature(ledger.stat())
    data = ledger.read_bytes()
    if before != signature(ledger.stat()) or len(data) > 1024**2:
        raise ValueError("ledger changed during observation or exceeded one MiB")
    wanted = defaultdict(set)
    for row in map(json.loads, data.splitlines()):
        name, digest = row["path"], row["local"]["sha256"]
        rel = PurePosixPath(name)
        if rel.is_absolute() or any(part in {".", "..", ".git", ".cache"} for part in name.split("/")) or not DIGEST.fullmatch(digest):
            raise ValueError("invalid held path or content digest")
        wanted[name].add(digest)
    if not 1 <= len(wanted) <= 100:
        raise ValueError("held path scope outside the inventory limit")

    budget = [BYTE_LIMIT]
    variants = { (name, digest): set() for name, digests in wanted.items() for digest in digests }
    latest = {}
    for name in wanted:
        p = root / name
        if p.parent.resolve().is_relative_to(root):
            content = observe(p, budget)
            latest[name] = content
            if (name, content) in variants:
                variants[name, content].add("live")
    index_count = 0
    for name, folder, token, recorded in source_first(wanted, root):
        if not TOKEN.fullmatch(token):
            raise ValueError("invalid archive blob token")
        index_count += 1
        if recorded in wanted[name] and observe(folder / "b" / token[:2] / token, budget) == recorded:
            variants[name, recorded].add("source-first")
    for name, folder, token, declared in smaller_archives(wanted):
        if not TOKEN.fullmatch(token) or (declared and declared not in wanted[name]):
            continue
        content = observe(folder / "b" / token, budget)
        if (name, content) in variants and (declared is None or content == declared):
            variants[name, content].add(folder.name.removeprefix(PREFIX + "-"))

    states = Counter()
    rows = []
    for (name, digest), sources in sorted(variants.items()):
        status = "archived" if sources - {"live"} else "only-live" if sources else "unverified"
        states[status] += 1
        rows.append({"path": name, "sha256": digest, "custody": sorted(sources), "status": status})
    if before != signature(ledger.stat()):
        raise ValueError("ledger changed during custody verification")
    receipt = {"version": 1, "wallMs": int(datetime.now(timezone.utc).timestamp() * 1000),
               "ledgerSha256": hashlib.sha256(data).hexdigest(),
               "ledgerRows": len(data.splitlines()), "sourceFirstIndexRows": index_count,
               "paths": len(wanted), "states": dict(states),
               "stableLiveReads": sum(value is not None for value in latest.values()),
               "checkedBytes": BYTE_LIMIT - budget[0], "rows": rows}
    out = HERE / "🗑️generated" / "held-edit-custody-0618.json"
    with out.open("x", encoding="utf-8") as handle:
        json.dump(receipt, handle, ensure_ascii=False, indent=1)
    print(json.dumps({key: value for key, value in receipt.items() if key != "rows"}))


if __name__ == "__main__":
    main()
