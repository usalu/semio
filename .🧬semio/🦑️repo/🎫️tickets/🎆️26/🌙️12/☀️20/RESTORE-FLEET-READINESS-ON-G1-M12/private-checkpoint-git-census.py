"""📚 Census exact private checkpoint deltas through native Git tree comparison."""

from collections import Counter
import json
from pathlib import Path
import runpy

TICKET = Path(__file__).resolve().parent
AUDIT = runpy.run_path(str(TICKET/"private-checkpoint-delta.py"))
BASE_COMMIT = AUDIT["BASE_COMMIT"]
BASE_TREE = AUDIT["BASE_TREE"]
HEAD = AUDIT["HEAD"]
OLD = AUDIT["OLD"]
GIT = AUDIT["git"]
PREFIX = ("diff-tree","-r","-t","--raw","-z","--no-abbrev","--no-renames","--no-ext-diff","--no-commit-id","--diff-filter=AMT",BASE_TREE.decode())
MODES = {b"040000":b"tree",b"100644":b"blob",b"100755":b"blob",b"120000":b"blob",b"160000":b"gitlink"}


def delta(root):
    """🔎 Read exact changed-object IDs for one private snapshot root."""
    raw = GIT(*PREFIX, root.decode())
    if len(raw) > 32 * 1024 * 1024 or raw and not raw.endswith(b"\0"):
        raise ValueError("tree delta exceeded its byte bound or lacked framing")
    result = {root:b"tree"}
    changes = Counter()
    at = 0
    while at < len(raw):
        header = raw.index(b"\0",at)
        end = raw.index(b"\0",header+1)
        mode, mode_after, old, new, action = raw[at:header].split()
        at = end+1
        if end == header+1 or not mode.startswith(b":") or len(old) != 40 or len(new) != 40:
            raise ValueError("unexpected Git delta row")
        changes[action.decode()] += 1
        if mode_after != b"000000" and new != old:
            kind = MODES[mode_after]
            if result.setdefault(new,kind) != kind:
                raise ValueError("inconsistent Git object types")
    return result, changes


def main():
    """🧾 Verify baseline ancestry and collect a bounded exact recovery census."""
    if GIT("rev-parse","--verify","HEAD").strip() != HEAD:
        raise ValueError("local HEAD moved")
    GIT("merge-base","--is-ancestor",BASE_COMMIT.decode(),HEAD.decode())
    if GIT("rev-parse","--verify",BASE_COMMIT.decode()+"^{tree}").strip() != BASE_TREE:
        raise ValueError("checkpoint parent tree differs")
    changed = {}
    counts = Counter()
    roots = sorted(AUDIT["checkpoint_roots"]())
    for i, root in enumerate(roots,1):
        objects, changes = delta(root)
        for oid, kind in objects.items():
            if changed.setdefault(oid,kind) != kind:
                raise ValueError("Git object types conflict between checkpoints")
        if len(changed)>131072:
            raise ValueError("delta census exceeds object budget")
        counts.update(changes)
        print(json.dumps({"completedRoots":i,"totalRoots":len(roots),"uniqueObjects":len(changed)}),flush=True)
    links = sorted(oid.decode() for oid, kind in changed.items() if kind == b"gitlink")
    names = sorted(oid for oid, kind in changed.items() if kind != b"gitlink")
    raw = OLD["ref_bytes"](AUDIT["FRONTIER"],"manifest.json",32768)
    if OLD["sha"](raw)!="7ab70664a39805443dde3f07a12189a03e2ae0b2e1f3c81ab89194ad0ee0cd52":
        raise ValueError("frontier receipt changed")
    covered = {row["oid"].encode() for row in json.loads(raw)["objects"]}
    covered.update(path.name.encode() for path in (AUDIT["PREVIOUS"]/"referenced-objects").iterdir())
    pending = {oid:changed[oid] for oid in names if oid not in covered}
    if GIT("rev-parse","--verify","HEAD").strip() != HEAD:
        raise ValueError("local HEAD moved during the census")
    receipt = {"version":1,"base":BASE_COMMIT.decode(),"baseTree":BASE_TREE.decode(),
               "roots":[oid.decode() for oid in roots],"externalGitlinks":links,
               "differentObjects":len(names),"alreadyArchived":len(names)-len(pending),"changeRows":counts,
               "objects":[{"oid":oid.decode(),"type":kind.decode()} for oid,kind in pending.items()]}
    out = TICKET/"🗑️generated/private-checkpoint-delta-1205.json"
    with out.open("x",encoding="utf-8") as file:
        json.dump(receipt,file,separators=(",",":"))
    print(json.dumps({"roots":len(roots),"differentObjects":len(names),"alreadyArchived":len(names)-len(pending),
                      "pendingObjects":len(pending),"byType":Counter(kind.decode() for kind in pending.values()),
                      "externalGitlinks":len(links),"receiptSha256":OLD["sha"](out.read_bytes())}))



if __name__ == "__main__":
    main()
