#!/usr/bin/env python3
"""↩️ Restores the fleet bytes of already merged files whose intent the fleet supersedes (state -> theirs-kept). Usage: keep-theirs-lost-intent.py <substring>..."""
import json, os, shutil, sys
HERE = os.path.dirname(os.path.abspath(__file__)); GEN = os.path.join(HERE, "🗑️generated")
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 7)); STATE = os.path.join(GEN, "report-state.json")
st = json.load(open(STATE))
for key in sys.argv[1:]:
    for b, r in st["buckets"].items():
        for rel, v in r.items():
            bk = os.path.join(GEN, "report-backup", rel)
            if key in rel and v["status"] in ("merged", "token-merged", "resolved") and os.path.exists(bk):
                shutil.copyfile(bk, os.path.join(ROOT, rel)); v.update(status="theirs-kept", note="fleet supersedes; restored fleet bytes"); print("kept theirs:", rel[-80:])
json.dump(st, open(STATE, "w"), ensure_ascii=False, indent=1)
