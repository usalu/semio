#!/usr/bin/env python3
"""🧱️ Copies the tree of a flight set into a scratch overlay built by make-overlay.py: refuses a destination root outside /private/tmp, a path with a symlink on the way, a changed file whose overlay copy differs from the base of the set. usage: overlay-apply.py <set directory> <overlay root>"""
import hashlib, os, shutil, sys
S, D = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
if not D.startswith("/private/tmp/"): sys.exit("refused: overlay root outside /private/tmp")
sha = lambda p: hashlib.sha256(open(p, "rb").read()).hexdigest()
rows = [l.rstrip("\n").split("\t") for l in open(S + "/FILES", encoding="utf8") if not l.startswith("#") and l.strip()]
for state, base, new, rel in rows:
    t = os.path.join(D, rel)
    walk = os.path.dirname(t)
    while walk != D:
        if os.path.islink(walk): sys.exit(f"refused: {walk} is a symlink")
        walk = os.path.dirname(walk)
    if os.path.islink(t): sys.exit(f"refused: {t} is a symlink")
    if state == "changed" and (not os.path.isfile(t) or sha(t) != base): sys.exit(f"refused: {rel} differs from the base of the set")
    if state == "new" and os.path.exists(t): sys.exit(f"refused: {rel} exists")
for state, base, new, rel in rows:
    t = os.path.join(D, rel); os.makedirs(os.path.dirname(t), exist_ok=True); shutil.copyfile(os.path.join(S, "tree", rel), t)
    assert sha(t) == new
print("applied", len(rows), "files to", D)
