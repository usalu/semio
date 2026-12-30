"""🧾 Check two historical held revisions against bounded authorized Git archive data."""

import base64
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
from urllib.parse import quote

TICKET = Path(__file__).parent
PRIOR = runpy.run_path(str(TICKET / "held-edit-last-custody.py"))
ARCHIVE = PRIOR["RECOVERY"] / "g1-m12-20261227-archive-git-0718"
TIP = "50d29c53c111ca25e3ad8cdd60aba3915e9b435d"
WANTED = {
    "Cargo.lock": "c4dca7a97b4ab7192bef4949c6baaff5fd340c910dd2e5cb8384e97e87ae0dc2",
    PRIOR["SCHEMA"]: "2f5767543955755732579a01ca4f0caf9722419cd03fb35613f5ec1fad6f1bf4",
}
API = ["repo", "tools", "exec", "--light", "gh", "--", "api", "--method", "GET"]
OID = re.compile(r"[a-f0-9]{40}")
LEDGER = "a9adb4567e792ce307e35b7e85e12c03365411a0c18fcab715334a1fca353c7a"


def read(route, *args):
    """🔍 Read the configured archive without writing locally or remotely."""
    return subprocess.run(API + [f"repos/usalu/semio/{route}", *args], stdout=subprocess.PIPE,
                          stderr=subprocess.PIPE, timeout=16, check=True).stdout


def save(raw, digest):
    """🔏 Create and independently verify only a matching historical version."""
    os.umask(0o077)
    ARCHIVE.mkdir(mode=0o700, exist_ok=True)
    if ARCHIVE.is_symlink() or ARCHIVE.stat().st_mode & 0o077:
        raise ValueError("archive location is not private")
    file = ARCHIVE / digest
    with file.open("xb") as stream:
        stream.write(raw)
        stream.flush()
        os.fsync(stream.fileno())
    if hashlib.sha256(file.read_bytes()).hexdigest() != digest:
        raise ValueError("archive verification failed")


def main():
    """📦 Check three archived revisions on or before the edit date and the current tip."""
    ledger = Path(".cache/f/unpublished-edits.jsonl").read_bytes()
    if hashlib.sha256(ledger).hexdigest() != LEDGER:
        raise ValueError("unpublished ledger changed")
    checked, results = {}, {}
    total = 0
    for path, digest in WANTED.items():
        commits = json.loads(read("commits", "-f", f"sha={TIP}", "-f", f"path={path}",
                                  "-f", "until=2026-12-21T00:00:00Z", "-F", "per_page=3", "--jq",
                                  "[.[] | {sha: .sha, at: .commit.committer.date}]"))
        if len(commits) > 3 or any(not OID.fullmatch(c["sha"]) for c in commits):
            raise ValueError("unbounded archived history result")
        seen = []
        for commit in [*commits, {"sha": TIP}]:
            try:
                meta = json.loads(read(f"contents/{quote(path, safe='/')}", "-f", f"ref={commit['sha']}",
                                       "--jq", "{sha,size,type}"))
            except subprocess.CalledProcessError:
                seen.append({**commit, "state": "not-established"})
                continue
            oid, size = meta["sha"], meta["size"]
            if not OID.fullmatch(oid) or type(size) is not int or size < 0 or meta["type"] != "file":
                raise ValueError("invalid remote content metadata")
            if oid not in checked:
                if size > 3 * 1024**2 or total + size > 8 * 1024**2:
                    seen.append({**commit, "oid": oid, "size": size, "state": "over-content-budget"})
                    continue
                raw = base64.b64decode(b"".join(read(f"git/blobs/{oid}", "--jq", ".content").split()), validate=True)
                header = f"blob {size}\0".encode()
                if len(raw) != size or hashlib.sha1(header + raw).hexdigest() != oid:
                    raise ValueError("remote bytes failed Git object verification")
                value = hashlib.sha256(raw).hexdigest()
                checked[oid] = value
                total += size
                if value == digest:
                    save(raw, digest)
            seen.append({**commit, "oid": oid, "size": size, "sha256": checked[oid],
                         "state": "exact" if checked[oid] == digest else "different"})
        results[path] = seen
    report = {"archivedTip": TIP, "ledgerSha256": LEDGER, "bytesVerified": total, "pathObservations": results}
    with (TICKET / "🗑️generated" / "held-archive-git-0718.json").open("x") as stream:
        json.dump(report, stream, ensure_ascii=False)
    print(json.dumps({"bytesVerified": total, "uniqueBlobs": len(checked),
                      "states": {path: [row["state"] for row in rows] for path, rows in results.items()}}))


if __name__ == "__main__":
    main()
