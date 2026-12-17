#!/usr/bin/env python3
"""🧷 Resolves the diff3 hunks of one review file by hand-chosen sides and writes the result into the tree.

Usage: resolve-lost-intent.py <relpath-substring> <choice,choice,...>   choice: ours | theirs | base | union
Backs the current file up to report-backup, marks the state entry `resolved`.
"""
import json, os, shutil, sys
HERE = os.path.dirname(os.path.abspath(__file__)); GEN = os.path.join(HERE, "🗑️generated")
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 7)); STATE = os.path.join(GEN, "report-state.json")
key, choices = sys.argv[1], sys.argv[2].split(",")
st = json.load(open(STATE)); hit = [(b, rel) for b, r in st["buckets"].items() for rel, v in r.items() if key in rel and v["status"] in ("conflict", "rewrite")]
assert len(hit) == 1, hit
b, rel = hit[0]
L = open(os.path.join(GEN, "report-review", rel), encoding="utf8").read().split("\n"); out = []; k = h = 0
while k < len(L):
    if not L[k].startswith("<<<<<<< "): out.append(L[k]); k += 1; continue
    m1 = next(j for j in range(k, len(L)) if L[j].startswith("||||||| ")); m2 = next(j for j in range(m1, len(L)) if L[j] == "=======")
    e = next(j for j in range(m2, len(L)) if L[j].startswith(">>>>>>> "))
    o, ba, th = L[k + 1:m1], L[m1 + 1:m2], L[m2 + 1:e]
    c = choices[h] if h < len(choices) else choices[-1]; h += 1
    out += {"ours": o, "theirs": th, "base": ba, "union": o + [x for x in th if x not in o]}[c]; k = e + 1
cur = os.path.join(ROOT, rel); bk = os.path.join(GEN, "report-backup", rel)
if not os.path.exists(bk): os.makedirs(os.path.dirname(bk), exist_ok=True); shutil.copy2(cur, bk)
open(cur, "w", encoding="utf8").write("\n".join(out))
st["buckets"][b][rel] = {"status": "resolved", "note": "by hand: " + sys.argv[2]}; json.dump(st, open(STATE, "w"), ensure_ascii=False, indent=1)
print("resolved", h, "hunks:", rel[-70:])
