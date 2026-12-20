#!/usr/bin/env python3
"""📏️ Estimates authored Rust bytes and files per crate of a Cargo workspace by following `mod` and `#[path]` declarations, to find crates over the repository source boundary."""
import json, os, re, subprocess, sys
MOD = re.compile(r'(?:#\[path\s*=\s*"([^"]+)"\]\s*)?(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*;')
def walk(path, seen):
    path = os.path.realpath(path)
    if path in seen or not os.path.isfile(path): return
    seen.add(path)
    text = open(path, encoding='utf-8', errors='replace').read()
    base = os.path.dirname(path)
    for explicit, name in MOD.findall(text):
        if explicit: walk(os.path.join(base, explicit), seen)
        else:
            stem = os.path.splitext(os.path.basename(path))[0]
            folder = base if stem in ('lib', 'main', 'mod') or path.endswith('🦀️.rs') else os.path.join(base, stem)
            for c in (os.path.join(folder, name + '.rs'), os.path.join(folder, name, 'mod.rs')):
                if os.path.isfile(c): walk(c, seen); break
manifest, max_bytes, max_files = sys.argv[1], 262144, 32
meta = json.loads(subprocess.check_output(['cargo', 'metadata', '--no-deps', '--offline', '--format-version', '1', '--manifest-path', manifest]))
rows = []
for p in meta['packages']:
    seen = set()
    for t in p['targets']:
        if 'lib' in t['kind'] or 'bin' in t['kind'] or 'cdylib' in t['kind'] or 'rlib' in t['kind']: walk(t['src_path'], seen)
    rows.append((sum(os.path.getsize(f) for f in seen), len(seen), p['name']))
for b, f, n in sorted(rows, reverse=True)[:int(sys.argv[2]) if len(sys.argv) > 2 else 15]:
    print(f"{'OVER ' if b > max_bytes or f > max_files else '     '}{b:>8} {f:>3} {n}")
