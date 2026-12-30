"""🔍 Check exact hold patch contexts against independently witnessed peer files."""

import base64
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys

TICKET = Path(__file__).parent
REPLICA = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica")
PATCHES = (
    "🗑️generated/native-owner-turn.patch",
    "🗑️generated/native-owner-turn-tests.patch",
    "publication-hold-typescript-v3.patch",
    "🗑️generated/hold-launcher-v3.patch",
)
PEER_DIGESTS = {
    "🔄️engine-refresh/📮️publish/🦀️.rs": "32685c90154b13d187e6c10d76a5390dc15821c73d83d61d050f1a438ef3c98c",
    "🔄️engine-refresh/🛬️follow/🦀️.rs": "e1d9f25178046e0a6e05acfe5c374163ad411a4e16c3963e438aea82efb564a1",
    "🏃️daemon/🦀️.rs": "2b49fe8546a82a103bdde14714926dbf04da32235dac92772e8586d555d29eed",
    "🟦️.ts": "8718ffa61651ea0e14ab179538c9d00594f9df7397c0cc58c459e5b5b46f7565",
    "🧬️schema/🔣️.json": "fb0d2aa8a60d52696fb0906fcc48ea82df489fc8e19db059e4f8e89e5aa91d36",
    "🥾️entry/🟨️.mjs": "f7b9941a93dd49466bf89724fc65829ead67fae1e8d3554f0bea92f62da2fbbf",
}
HUNK = re.compile(r"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@")


def contexts(patches):
    """🧩 Parse exact old-side contexts from the unified patch inputs."""
    result = {}
    for patch in patches:
        for section in re.split(r"(?m)(?=^--- (?:a/|/dev/null$))", patch):
            if not section:
                continue
            anchor, target, *body = section.splitlines(keepends=True)
            if not anchor.startswith("--- a/"):
                continue
            if target != "+++ b/" + anchor[6:]:
                raise ValueError("unexpected patch target")
            path = anchor[6:].rstrip("\n")
            if path in result:
                raise ValueError("file appears in more than one patch")
            hunks = []
            remaining_old = remaining_new = 0
            for line in body:
                if remaining_old == remaining_new == 0:
                    match = HUNK.match(line)
                    if match is None:
                        raise ValueError("missing hunk header")
                    old_start, old_count, _, new_count = match.groups()
                    remaining_old = int(old_count or 1)
                    remaining_new = int(new_count or 1)
                    old = []
                    hunks.append((int(old_start), old))
                    continue
                sign = line[0]
                if sign not in " +-":
                    raise ValueError("unsupported unified patch line")
                if sign in " -":
                    remaining_old -= 1
                    old.append(line[1:])
                if sign in " +":
                    remaining_new -= 1
                if min(remaining_old, remaining_new) < 0:
                    raise ValueError("hunk count mismatch")
            if remaining_old or remaining_new:
                raise ValueError("truncated hunk")
            result[path] = hunks
    return result


def compare(hunks, data):
    """📐 Compare old contexts without fuzzy matches or choosing ambiguous anchors."""
    lines = data.decode("utf-8").splitlines(keepends=True)
    results = []
    end = 0
    for start, old in hunks:
        offsets = [
            i for i in range(len(lines) - len(old) + 1)
            if old and lines[i:i + len(old)] == old
        ]
        if len(offsets) == 1 and offsets[0] >= end:
            offset = offsets[0]
            end = offset + len(old)
            results.append({"localLine": start, "peerLine": offset + 1, "state": "exact"})
        else:
            state = "missing" if not offsets else "ambiguous" if len(offsets) != 1 else "overlap"
            results.append({"localLine": start, "state": state})
    return results


def read_peer(paths):
    """🔗 Read only the pinned paths through the allowlisted peer mesh."""
    request = json.dumps({"paths": paths}, ensure_ascii=False)
    response = subprocess.run(
        ["repo", "fleet", "mesh", "call", "g1-server", "read", "--input=-", "--json"],
        input=request, capture_output=True, text=True, timeout=30, check=True,
    )
    answer = next(json.loads(line) for line in response.stdout.splitlines() if line.startswith("{"))
    if not answer["ok"]:
        raise ValueError("peer read refused")
    rows = answer["result"]["rows"]
    if len(rows) != len(paths) or {row["path"] for row in rows} != set(paths):
        raise ValueError("peer scope mismatch")
    for row in rows:
        path = row["path"]
        data = base64.b64decode(row["base64"], validate=True)
        wanted = PEER_DIGESTS[Path(path).relative_to(REPLICA).as_posix()]
        if hashlib.sha256(data).hexdigest() != wanted:
            raise ValueError(f"{path}: pinned peer bytes changed")
        yield path, data


def fixture():
    """🧪 Exercise shifted, missing and ambiguous old contexts."""
    patches = ["--- a/example\n+++ b/example\n@@ -1,2 +1,2 @@\n keep\n-old\n+new\n"]
    parsed = contexts(patches)["example"]
    assert compare(parsed, b"extra\nkeep\nold\n") == [{"localLine": 1, "peerLine": 2, "state": "exact"}]
    assert compare(parsed, b"keep\npeer\n") == [{"localLine": 1, "state": "missing"}]
    assert compare(parsed, b"keep\nold\nkeep\nold\n") == [{"localLine": 1, "state": "ambiguous"}]


def main():
    """🧭 Report the exact-context dispositions while retaining no source bytes."""
    fixture()
    if sys.argv[1:] == ["--fixture"]:
        print("three context fixture cases passed")
        return
    if sys.argv[1:]:
        raise ValueError("unsupported argument")
    hunks = contexts([(TICKET / name).read_text() for name in PATCHES])
    paths = [(REPLICA / relative).as_posix() for relative in PEER_DIGESTS]
    for offset in range(0, len(paths), 3):
        for path, data in read_peer(paths[offset:offset + 3]):
            local = Path(path).read_bytes()
            if any(row["state"] != "exact" for row in compare(hunks[path], local)):
                raise ValueError(f"{path}: exact local patch contexts changed or are ambiguous")
            print(json.dumps({"path": path, "hunks": compare(hunks[path], data)}, ensure_ascii=False), flush=True)


if __name__ == "__main__":
    main()
