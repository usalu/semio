#!/usr/bin/env python3
"""🔌️ Checks (or tests) crates of crates-plugins.txt with plain Cargo, one Cargo workspace after another.
python3 native-plugins.py <round> [filter regex]; summary in 🗑️generated/shared/native-<round>-plugins.txt, one log per workspace beside it."""
import os, re, subprocess, sys, time
root = '/Users/ueli/Documents/semio'; os.chdir(root)
T = '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR'; S = T + '/🗑️generated/shared'
n = sys.argv[1]; want = re.compile(sys.argv[2] if len(sys.argv) > 2 else '.')
index = dict(l.rstrip('\n').split('\t') for l in open(S + '/crates.tsv', encoding='utf8'))
def workspace(manifest):
    m = re.search(r'^workspace\s*=\s*"([^"]+)"', open(manifest, encoding='utf8').read(), re.M); d = os.path.dirname(manifest)
    if m: return os.path.normpath(os.path.join(d, m[1]))
    while d:
        if os.path.exists(d + '/Cargo.toml') and re.search(r'^\[workspace\]', open(d + '/Cargo.toml', encoding='utf8').read(), re.M): return d
        d = os.path.dirname(d)
    return '.'
groups = {}
for c in open(T + '/crates-plugins.txt', encoding='utf8').read().split():
    if want.search(c): groups.setdefault(workspace(index[c]), []).append(c)
logs = f'{S}/native-{n}-plugins'; os.makedirs(logs, exist_ok=True); out = open(logs + '.txt', 'a', encoding='utf8')
for i, (w, crates) in enumerate(sorted(groups.items())):
    t = time.time(); log = f'{logs}/{crates[0]}.log'
    with open(log, 'wb') as f:
        code = subprocess.run(['sh', T + '/native-cargo.sh', 'check', '--offline', '--keep-going', '--jobs', '5', '--manifest-path', w + '/Cargo.toml', '--lib', *sum([['-p', c] for c in crates], [])], stdout=f, stderr=subprocess.STDOUT).returncode
    s = open(log, encoding='utf8', errors='replace').read()
    built = len(re.findall(r'^ +(?:Checking|Compiling)', s, re.M)); errors = len(re.findall(r'^error(?:\[|:)', s, re.M))
    print(f"{time.strftime('%H:%M:%S')} {i + 1}/{len(groups)} exit {code} built {built} errors {errors} {time.time() - t:.0f}s {' '.join(crates)}", file=out, flush=True)
print('all done', file=out, flush=True)
