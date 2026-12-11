"""📋 Renders top-N tables (by host crate, defining crate, generic family) from wasm_size_attrib.py output."""
import sys, json
import numpy as np
from collections import defaultdict
sys.path.insert(0, __import__('os').path.dirname(__import__('os').path.abspath(__file__)))
from wasm_size_attrib import defining, strip_generics
import subprocess, re
short = lambda s: re.sub(r'semio_framework_value_retirement(?!_)', 'RET', re.sub(r'semio_framework_', 'sf_', s)).replace('RET::retirement::', 'RET::')

j = json.load(open(sys.argv[1])); z = np.load(sys.argv[1] + '.npz')
top = int(sys.argv[2]) if len(sys.argv) > 2 else 50
S, R, C, L = z['S'].astype(np.int64), z['R'], z['C'], z['live']
print(f"rlib functions {len(S)}, rlib code bytes {S.sum()}, live (matched into final) {L.sum()} fns / {S[L].sum()} B; final {j['final_funcs']} fns / {j['final_code_bytes']} B; matched final fns {j['matched_final']}\n")
def table(title, keys, names, n):
    tot = np.bincount(keys, S, len(names)); cnt = np.bincount(keys, minlength=len(names))
    lb = np.bincount(keys[L], S[L], len(names)); lc = np.bincount(keys[L], minlength=len(names))
    print(f"### {title}\n\n| # | name | live MB | live fns | live % | rlib MB | rlib fns |\n|---|---|---|---|---|---|---|")
    tl = lb.sum()
    for r, i in enumerate(np.argsort(-lb)[:n], 1):
        print(f"| {r} | `{names[i]}` | {lb[i]/1e6:.2f} | {lc[i]} | {100*lb[i]/tl:.1f} | {tot[i]/1e6:.2f} | {cnt[i]} |")
    print()
table('By host crate (rlib the instance was codegenned in)', C, j['crates'], top)
raw = j['families']
dem = subprocess.run([sys.argv[3]], input=chr(10).join(raw).encode(), capture_output=True).stdout.decode().split(chr(10))
fams = [short(strip_generics(d)) for d in dem[:len(raw)]]
roots = {}
rm = np.array([roots.setdefault(f, len(roots)) for f in fams], np.int64)
R0 = R
R = rm[R]
fams = list(roots)
dm = {}
dk = np.array([dm.setdefault(defining(f), len(dm)) for f in fams], np.int64)
dn = list(dm)
table('By defining crate (first path segment / trait crate)', dk[R], dn, top)
inst = np.bincount(R[L], minlength=len(fams))
lb = np.bincount(R[L], S[L], len(fams))
print(f"### By generic family (path without hash and generic args)\n\n| # | family | live MB | live instances | avg B | rlib MB |\n|---|---|---|---|---|---|")
tot = np.bincount(R, S, len(fams))
for r, i in enumerate(np.argsort(-lb)[:top], 1):
    print(f"| {r} | `{fams[i][:220]}` | {lb[i]/1e6:.2f} | {inst[i]} | {lb[i]//max(inst[i],1)} | {tot[i]/1e6:.2f} |")
print("\n### Families by instance count\n\n| # | family | live instances | live MB |\n|---|---|---|---|")
for r, i in enumerate(np.argsort(-inst)[:top], 1):
    print(f"| {r} | `{fams[i][:220]}` | {inst[i]} | {lb[i]/1e6:.2f} |")

full = dem[:len(raw)]
fid = {}
FK = np.array([fid.setdefault(f, len(fid)) for f in full], np.int64)[R0]
n = len(fid)
gb = np.bincount(FK[L], S[L], n); gc = np.bincount(FK[L], minlength=n)
gmax = np.zeros(n, np.int64); np.maximum.at(gmax, FK[L], S[L])
dup = gb - gmax
fnames = list(fid)
print(f"\n### Cross-crate duplicate instantiations (identical full demangled path incl. generic args, live)\n\nlive bytes in groups with more than one copy: {gb[gc>1].sum()/1e6:.1f} MB; removable by sharing one copy per group: {dup.sum()/1e6:.1f} MB ({100*dup.sum()/S[L].sum():.1f} % of live code); groups {int((gc>1).sum())}, extra copies {int((gc-1)[gc>1].sum())}\n")
print("| # | symbol | copies | MB each (max) | removable MB |\n|---|---|---|---|---|")
for r, i in enumerate(np.argsort(-dup)[:top], 1):
    print(f"| {r} | `{short(fnames[i])[:200]}` | {gc[i]} | {gmax[i]/1e6:.3f} | {dup[i]/1e6:.2f} |")
cs = np.bincount(FK[L], S[L], n)
dk2 = np.array([dm.setdefault(defining(strip_generics(f)), len(dm)) for f in fnames], np.int64)
dd = np.bincount(dk2, dup, len(dm))
print("\n### Removable duplicate MB by defining crate\n\n| # | crate | removable MB |\n|---|---|---|")
dn = list(dm)
for r, i in enumerate(np.argsort(-dd)[:30], 1):
    print(f"| {r} | `{short(dn[i])}` | {dd[i]/1e6:.2f} |")
