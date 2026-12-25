#!/usr/bin/env python3
"""🧱️ Names every `#[path]`, include, crate path and relative TypeScript import below the given folders whose file is absent: missing-mounts.py <folder>…"""
import os, re, sys
os.chdir('/Users/ueli/Documents/semio'); SKIP = {'node_modules', 'target', '🗑️generated', '.cache', '.git'}; n = 0
RS = re.compile(r'^\s*#\[path\s*=\s*"([^"]+)"|\binclude(?:_str|_bytes)?!\(\s*"([^"]+)"', re.M); TOML = re.compile(r'\b(?:path|workspace)\s*=\s*"([^"]+)"'); TS = re.compile(r'''(?:^|\n)\s*(?:import|export)[^'"\n;]*?from\s*["'](\.[^"']+)["']|\bimport\(\s*["'](\.[^"']+)["']''')
for root in sys.argv[1:]:
    for folder, dirs, files in os.walk(root):
        dirs[:] = [d for d in dirs if d not in SKIP]
        for f in files:
            kind = RS if f.endswith('.rs') else TOML if f == 'Cargo.toml' else TS if f.endswith(('.ts', '.tsx')) and not f.endswith('.d.ts') else None
            if not kind: continue
            for m in kind.finditer(open(f'{folder}/{f}', encoding='utf8', errors='replace').read()):
                target = next((g for g in (m.groups() if m.groups() else ()) if g), None)
                if not target or '{' in target or '$' in target: continue
                full = os.path.normpath(f'{folder}/{target.split("?")[0]}')
                probe = f'{full}/Cargo.toml' if kind is TOML and not re.search(r'\.[a-z]+$', full) else full
                if not os.path.exists(probe) and '🤖️generated' not in full and 'generated' not in full: n += 1; print(f'{folder}/{f}', '→', target, sep='\t')
print(n, 'missing', file=sys.stderr)
