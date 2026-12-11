"""🔬 Top generic families by code bytes inside one rlib: usage wasm_rlib_families.py <rlib> <demangler.exe> [top]"""
import sys, os, subprocess, re
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from wasm_size_attrib import scan_rlib, strip_generics
crate, sz, b2, h, rid, fams, _ = scan_rlib(sys.argv[1])
dem = subprocess.run([sys.argv[2]], input=chr(10).join(fams).encode(), capture_output=True).stdout.decode().split(chr(10))
roots = {}; rm = np.array([roots.setdefault(strip_generics(d), len(roots)) for d in dem[:len(fams)]])
k = rm[rid]; b = np.bincount(k, sz.astype(np.int64), len(roots)); c = np.bincount(k, minlength=len(roots)); names = list(roots)
print(crate, sz.sum() / 1e6, 'MB', len(sz), 'fns')
for i in np.argsort(-b)[:int(sys.argv[3]) if len(sys.argv) > 3 else 30]:
    print(f"{b[i]/1e6:7.2f} MB {c[i]:6d} x {names[i][:200]}")
