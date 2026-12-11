"""⚖️ Compares per-crate rlib code bytes between two build dirs (baseline vs experiment): usage wasm_rlib_compare.py <dirA> <dirB>"""
import sys, os, glob, re
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from multiprocessing import Pool
from wasm_size_attrib import scan_rlib
def tot(p):
    r = scan_rlib(p); return r[0], int(r[1].sum()), len(r[1])
def run(d):
    ps = glob.glob(os.path.join(d, '**', '*.rlib'), recursive=True)
    with Pool(2) as pool: return {c: (b, n) for c, b, n in pool.map(tot, ps)}
if __name__ == '__main__':
    a, b = run(sys.argv[1]), run(sys.argv[2])
    common = [c for c in b if c in a]
    sa = sum(a[c][0] for c in common); sb = sum(b[c][0] for c in common)
    print(f"common crates {len(common)}: A {sa/1e6:.1f} MB / {sum(a[c][1] for c in common)} fns, B {sb/1e6:.1f} MB / {sum(b[c][1] for c in common)} fns, ratio {sb/sa:.3f}")
    for c in sorted(common, key=lambda c: -(a[c][0] - b[c][0]))[:25]:
        print(f"{c:60s} {a[c][0]/1e6:8.2f} -> {b[c][0]/1e6:8.2f}  ({a[c][1]} -> {b[c][1]} fns)")
    for c in ('semio_plugin_actor_input_wire', 'semio_plugin_actor_input_decoder'):
        print(c, a.get(c), b.get(c))
