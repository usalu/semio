"""🐍 Independent model of the vouch ledger of a frozen source.

Reads the fixture on stdin and prints, per step, which owners a restarted worker probes. A ledger belongs to one source identity and is replaced when another source reads; an owner is vouched only with the exact rows it was recorded with, and a row outside the source root is never vouched. Standard library only.
"""
import json
import sys

d = json.load(sys.stdin)
source = None
ledger = set()
out = []

for step in d["steps"]:
    if step["source"] != source:
        source, ledger = step["source"], set()
    probed = []
    for owner, variant in d["owners"][step["read"]].items():
        rows = d["rows"][variant]
        ident = (owner, tuple(sorted((r[0], r[1], r[2]) for r in rows)))
        if ident not in ledger or any(r[1].startswith("/") for r in rows):
            probed.append(owner)
        ledger.add(ident)
    out.append(sorted(probed))
print(json.dumps(out))
