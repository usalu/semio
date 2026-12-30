"""🌳 Census checkpoint-only Git objects through byte-verified tree edges."""

from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import runpy
import subprocess

TICKET = Path(__file__).resolve().parent
OLD = runpy.run_path(str(TICKET / "queue-private-ref-custody.py"))
BASE_COMMIT = b"5176def11ec0b343a2f3567488746b18a1da9633"
BASE_TREE = b"98077490b97bda6631ceb1cb3424df5b980aa877"
HEAD = b"f7277870b18d964408cebef473913eea67e1f6ed"
PREVIOUS = OLD["VAULT"] / "g1-m12-20261227-queued-private-refs-0938"
FRONTIER = OLD["VAULT"] / "g1-m12-20261227-private-ref-frontier-1201"
MODES = {b"40000": b"tree", b"100644": b"blob", b"100755": b"blob", b"120000": b"blob", b"160000": b"gitlink"}
ENV = dict(os.environ, GIT_OPTIONAL_LOCKS="0", GIT_NO_LAZY_FETCH="1", GIT_NO_REPLACE_OBJECTS="1", GIT_TERMINAL_PROMPT="0")
COMMAND = ["repo", "tools", "exec", "--light", "git", "--"]


def git(*args, input=None):
    """🔎 Read through repository Git ingress without lazy fetch or replacements."""
    return subprocess.run(COMMAND + list(args), input=input, env=ENV, capture_output=True, timeout=16, check=True).stdout


def git_id(kind, data):
    """🔏 Compute a Git object identity from its canonical framing."""
    return hashlib.sha1(kind + b" " + str(len(data)).encode() + b"\0" + data).hexdigest().encode()


def inspect(ids):
    """📐 Query exact owner-database metadata for one bounded batch."""
    if len(ids) > 1024:
        raise ValueError("metadata batch too large")
    output = git("cat-file", "--batch-check", input=b"".join(oid + b"\n" for oid in ids))
    result = {}
    for oid, line in zip(ids, output.splitlines(), strict=True):
        fields = line.split()
        if len(fields) != 3 or fields[0] != oid or not fields[2].isdigit():
            raise ValueError(f"unavailable object {oid.decode()}")
        result[oid] = (fields[1], int(fields[2]))
    return result


def bodies(metadata, limit):
    """📚 Verify each object stream against the requested order, kind and bytes."""
    if sum(size for _, size in metadata.values()) > limit:
        raise ValueError("object byte budget exceeded")
    data = git("cat-file", "--batch", input=b"".join(oid + b"\n" for oid in metadata))
    result = {}
    at = 0
    for oid, (kind, size) in metadata.items():
        end = data.index(b"\n", at)
        start = end + 1
        raw = data[start:start + size]
        if (data[at:end].split() != [oid, kind, str(size).encode()] or
                data[start + size:start + size + 1] != b"\n" or git_id(kind, raw) != oid):
            raise ValueError("Git object stream does not match the request")
        result[oid] = raw
        at = start + size + 1
    if at != len(data):
        raise ValueError("unexpected data after the Git object stream")
    return result


def decode_tree(data):
    """🌿 Read exact Git filenames and object IDs without character normalization."""
    children = {}
    at = 0
    while at < len(data):
        space = data.index(b" ", at)
        end = data.index(b"\0", space)
        mode, name = data[at:space], data[space + 1:end]
        if not name or name in children or end + 21 > len(data):
            raise ValueError("invalid Git tree")
        children[name] = (MODES[mode], data[end + 1:end + 21].hex().encode())
        at = end + 21
    return children


def checkpoint_roots():
    """🔖 Verify all preserved ref values and their current private root archives."""
    rows = json.loads(OLD["ref_bytes"](PREVIOUS, "manifest.json", 16384))
    if len(rows) != 17:
        raise ValueError("unexpected private ref count")
    roots, parents, commits = set(), set(), set()
    for row in rows:
        digest = row["queuedSha256"]
        if not OLD["DIGEST"].fullmatch(digest):
            raise ValueError("bad ref digest")
        ref = OLD["ref_bytes"](PREVIOUS, digest, 41)
        if OLD["sha"](ref) != digest or not OLD["OID"].fullmatch(ref):
            raise ValueError("bad private ref bytes")
        oid = ref.strip()
        raw = OLD["ref_bytes"](PREVIOUS, "referenced-objects/" + oid.decode(), 1024 * 1024)
        header, data = raw.split(b"\0", 1)
        kind, size = header.split()
        if int(size) != len(data) or git_id(kind, data) != oid:
            raise ValueError("bad private root bytes")
        if kind == b"tree":
            roots.add(oid)
        elif kind == b"commit":
            commits.add(oid)
            fields = [line.partition(b" ")[::2] for line in data.split(b"\n\n", 1)[0].splitlines()]
            roots.update(value for key, value in fields if key == b"tree")
            parents.update(value for key, value in fields if key == b"parent")
        else:
            raise ValueError("unexpected private ref type")
    if len(roots) != 17 or len(commits) != 8 or parents != {BASE_COMMIT}:
        raise ValueError("checkpoint anchor differs")
    return roots


def walk(roots):
    """🔭 Verify differing tree bodies and record every changed reachable object."""
    pending = {(BASE_TREE, root) for root in roots}
    seen, different, cache = set(), {}, {}
    skipped, total_tree_bytes = 0, 0
    gitlinks = set()
    while pending:
        scan = sorted(pending, key=lambda pair: (pair[0] or b"", pair[1]))[:32]
        pending.difference_update(scan)
        needs = sorted({oid for left, right in scan if left != right for oid in (left, right) if oid is not None and oid not in cache})
        if len(cache) + len(needs) > 2048:
            raise ValueError("distinct tree budget exceeded")
        if needs:
            metadata = inspect(needs)
            if any(kind != b"tree" for kind, _ in metadata.values()):
                raise ValueError("expected a Git tree")
            total_tree_bytes += sum(size for _, size in metadata.values())
            if total_tree_bytes > 16 * 1024 * 1024:
                raise ValueError("tree byte budget exceeded")
            cache.update({oid: decode_tree(data) for oid, data in bodies(metadata, 2 * 1024 * 1024).items()})
        for before, after in scan:
            if (before, after) in seen:
                continue
            seen.add((before, after))
            if before == after:
                skipped += 1
                continue
            different[after] = b"tree"
            base = cache.get(before, {})
            for path, (kind, oid) in cache[after].items():
                prior = base.get(path)
                if prior == (kind, oid):
                    skipped += kind == b"tree"
                    continue
                if kind == b"tree":
                    pending.add((prior[1] if prior is not None and prior[0] == b"tree" else None, oid))
                elif kind == b"gitlink":
                    gitlinks.add(oid)
                else:
                    different[oid] = kind
        if len(different) > 16384 or len(seen) > 8192:
            raise ValueError("checkpoint difference budget exceeded")
    return different, {"comparedTreePairs":len(seen),"equalSubtrees":skipped,"verifiedTreeBodies":len(cache),
                       "treeBytes":total_tree_bytes,"externalGitlinks":len(gitlinks)}


def main():
    """🧾 Produce a private-independent census with bounded observational cost."""
    if git("rev-parse","--verify","HEAD").strip() != HEAD:
        raise ValueError("live HEAD differs")
    if git("rev-parse","--verify",BASE_COMMIT.decode()+"^{tree}").strip() != BASE_TREE:
        raise ValueError("parent tree differs")
    git("merge-base","--is-ancestor",BASE_COMMIT.decode(),HEAD.decode())
    roots = checkpoint_roots()
    different, summary = walk(roots)
    metadata = {}
    names = sorted(different)
    for start in range(0,len(names),256):
        metadata.update(inspect(names[start:start+256]))
    if any(different[oid] != kind for oid,(kind,_) in metadata.items()):
        raise ValueError("checkpoint object types differ")
    archived = set()
    for vault, file, digest in [(FRONTIER,"manifest.json","7ab70664a39805443dde3f07a12189a03e2ae0b2e1f3c81ab89194ad0ee0cd52")]:
        raw = OLD["ref_bytes"](vault,file,32768)
        if OLD["sha"](raw) != digest:
            raise ValueError("old private custody receipt differs")
        archived.update(row["oid"].encode() for row in json.loads(raw)["objects"])
    archived.update(p.name.encode() for p in (PREVIOUS/"referenced-objects").iterdir())
    pending = {oid:entry for oid,entry in metadata.items() if oid not in archived}
    if git("rev-parse","--verify","HEAD").strip() != HEAD:
        raise ValueError("live HEAD moved during the census")
    receipt = {"version":1,"baseCommit":BASE_COMMIT.decode(),"baseTree":BASE_TREE.decode(),
               "roots":[oid.decode() for oid in sorted(roots)],
               "summary":summary,"differentObjects":len(metadata),"alreadyArchived":len(metadata)-len(pending),
               "objects":[{"oid":oid.decode(),"type":kind.decode(),"bytes":size} for oid,(kind,size) in pending.items()]}
    out = TICKET/"🗑️generated/private-checkpoint-delta-1205.json"
    with out.open("x",encoding="utf-8") as file:
        json.dump(receipt,file,separators=(",",":"))
    print(json.dumps({**summary,"roots":len(roots),"differentObjects":len(metadata),"pendingObjects":len(pending),
                      "pendingBytes":sum(size for _,size in pending.values()),"types":Counter(kind.decode() for kind,_ in pending.values()),
                      "receiptSha256":OLD["sha"](out.read_bytes())}))


if __name__ == "__main__":
    main()
