#!/usr/bin/env python3
"""H119: write one wrapper test file per target: imports the observed preload copy, then the target. Usage: wrap.py <wrap-dir> <preload-script> < files  (prints wrapper paths, one per input line)"""
import os, sys
wd, pre = sys.argv[1], sys.argv[2]
os.makedirs(wd, exist_ok=True)
for i, f in enumerate(l.strip() for l in sys.stdin if l.strip()):
    p = os.path.join(wd, f"w{i:04d}.test.ts")
    rp = "./" + os.path.relpath(pre, wd); rf = os.path.relpath(f, wd)
    open(p, "w").write(f'import "{rp}";\nawait import("{rf}");\nexport {{}};\n')
    print(p)
