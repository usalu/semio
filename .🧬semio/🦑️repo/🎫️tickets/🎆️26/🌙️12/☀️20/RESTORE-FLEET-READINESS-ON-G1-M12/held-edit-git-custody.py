"""📦 Search local Git index and tree blobs for exact held-edit bytes."""

from collections import defaultdict
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess

HERE = Path(__file__).parent
RECEIPT = HERE / "🗑️generated" / "held-edit-custody-0618.json"
GIT = ["repo", "tools", "exec", "--light", "git", "--"]
OID = re.compile(rb"[0-9a-f]{40,64}")
ENV = dict(os.environ, GIT_OPTIONAL_LOCKS="0", GIT_NO_REPLACE_OBJECTS="1", GIT_NO_LAZY_FETCH="1", GIT_TERMINAL_PROMPT="0")
MAX_OBJECT = 12 * 1024**2
BUDGET = 96 * 1024**2


def git_lines(args):
    """🔎 Read an exact Git query without the optional index write path."""
    result = subprocess.run(GIT + args, env=ENV, capture_output=True, timeout=16, check=True)
    return (line for line in result.stdout.split(b"\0") if line)


def search(paths):
    """🗂️ Enumerate index stages and a finite set of current local tree ancestors."""
    candidates = defaultdict(set)
    for line in git_lines(["ls-files", "--stage", "-z", "--", *paths]):
        columns, raw_name = line.split(b"\t", 1)
        mode, oid, stage = columns.split()
        name = os.fsdecode(raw_name)
        if mode in {b"100644", b"100755"} and OID.fullmatch(oid) and name in paths:
            candidates[oid].add((name, f"index stage {stage.decode()}"))
    for ref in ("HEAD", "HEAD~1", "HEAD~2", "HEAD~3", "refs/remotes/origin/main"):
        try:
            rows = list(git_lines(["ls-tree", "-r", "-z", ref, "--", *paths]))
        except subprocess.CalledProcessError:
            continue
        for line in rows:
            columns, raw_name = line.split(b"\t", 1)
            mode, kind, oid = columns.split()
            name = os.fsdecode(raw_name)
            if kind == b"blob" and mode in {b"100644", b"100755"} and OID.fullmatch(oid) and name in paths:
                candidates[oid].add((name, ref))
    return candidates


def match(candidates, paths):
    """🔬 Match regular blob content without substituting a Git object id for SHA-256."""
    recovered = defaultdict(set)
    digests = {name: set(hashes) for name, hashes in paths.items()}
    content_checked = 0
    count = 0
    plan = b"\n".join(sorted(candidates)) + b"\n"
    command = GIT + ["cat-file", "--batch-check"]
    checked = subprocess.run(command, input=plan, env=ENV, capture_output=True, timeout=22, check=True)
    eligible = []
    for line in checked.stdout.splitlines():
        bits = line.split()
        if len(bits) == 3 and bits[0] in candidates and bits[1] == b"blob" and bits[2].isdigit():
            length = int(bits[2])
            if length <= MAX_OBJECT and content_checked + length <= BUDGET:
                eligible.append((bits[0], length))
                content_checked += length
    if not eligible:
        return recovered, 0, 0

    with subprocess.Popen(GIT + ["cat-file", "--batch"], env=ENV, stdin=subprocess.PIPE, stdout=subprocess.PIPE) as stream:
        assert stream.stdin is not None and stream.stdout is not None
        for oid, length in eligible:
            stream.stdin.write(oid + b"\n")
            stream.stdin.flush()
            if stream.stdout.readline().strip().split() != [oid, b"blob", str(length).encode()]:
                raise ValueError("unexpected Git object response")
            body = stream.stdout.read(length)
            if len(body) != length or stream.stdout.read(1) != b"\n":
                raise ValueError("truncated Git blob")
            value = hashlib.sha256(body).hexdigest()
            for name, source in candidates[oid]:
                if value in digests[name]:
                    recovered[name, value].add((oid.decode(), source))
            count += 1
        stream.stdin.close()
        if stream.wait(timeout=12) != 0:
            raise OSError("Git blob reader failed")
    return recovered, count, content_checked


def main():
    """🧾 Produce a ticket receipt for exact historical matches without writing Git state."""
    prior = json.loads(RECEIPT.read_bytes())
    recovered_dir = Path.home() / ".local/share/semio/replica-recovery/g1-m12-20261227-held-ledger-exact-0618"
    recovered = json.loads((recovered_dir / "receipt.json").read_bytes())
    if recovered["ledgerSha256"] != prior["ledgerSha256"]:
        raise ValueError("the two ledger receipts differ")
    wanted = defaultdict(set)
    for row in prior["rows"]:
        if row["status"] == "unverified" and row["sha256"] not in recovered["found"]:
            wanted[row["path"]].add(row["sha256"])
    found, count, size = match(search(wanted), wanted)
    ledger = Path(".cache/f/unpublished-edits.jsonl").read_bytes()
    if hashlib.sha256(ledger).hexdigest() != prior["ledgerSha256"]:
        raise ValueError("live held-edit ledger changed during Git object search")
    rows = [{"path": name, "sha256": digest, "objects": sorted(sources)} for (name, digest), sources in sorted(found.items())]
    with (HERE / "🗑️generated" / "held-edit-git-0619.json").open("x", encoding="utf-8") as output:
        json.dump({"version": 1, "ledgerSha256": prior["ledgerSha256"], "rows": rows}, output, ensure_ascii=False, indent=1)
    print(json.dumps({"paths": len(wanted), "blobCount": count, "blobBytes": size, "matchedPathVariants": len(rows)}))


if __name__ == "__main__":
    main()
