"""🐍 Independent model of the shared owner vouch ledger.

Reads the fixture on stdin and prints, per step, which owners a read probes. A ledger vouches for an owner only together with the exact path rows (kind, path, fact) it was verified with: an owner with an id not in the ledger is probed in full; a vouched owner is probed when a change since the ledger cursor touches one of its path rows (equal path, a path below it, or a path above it unless the change is a modification of a directory). Every owner read is recorded afterwards. Standard library only.
"""
import json
import sys

d = json.load(sys.stdin)
ledger = set()
out = []


def touched(path, changes):
    for kind, directory, changed in changes:
        if changed == path or changed.startswith(path + "/") or (path.startswith(changed + "/") and not (directory == 1 and kind == "m")):
            return True
    return False


for step in d["steps"]:
    probed = []
    for owner, variant in d["scopes"][step["read"]].items():
        rows = d["rows"][variant]
        ident = (owner, tuple(sorted((r[0], r[1], r[2]) for r in rows)))
        if ident not in ledger or any(touched(r[1], step["changes"]) for r in rows):
            probed.append(owner)
        ledger.add(ident)
    out.append(sorted(probed))
print(json.dumps(out))
