"""📋️ RETIRED (it took the current live sha as base, so a merely stale clone file would revert newer live work; our set is built from the item tables with 3-way rebases onto live instead). Builds the manifest of our next-install set from a prepared clone: every file under the clone's 🧰️framework that differs from the live tree, minus the sibling's paths (except the shared entry files, whose base is the sibling's landed sha), plus m06's held repo-cli split and m13's held rows file from the saved copies."""
import hashlib, json, os, sys
sys.exit('retired: build our set from the item tables (base and new sha per file) and rebase moved files onto live');
clone, out = sys.argv[1], sys.argv[2]; live = '/Users/ueli/Documents/semio/'
sib = json.load(open('/private/tmp/claude-501/s/894398857286/scratchpad/final/manifest.json'))
spaths = {}
def walk(o):
    if isinstance(o, dict):
        p = o.get('path') or o.get('file')
        if isinstance(p, str): spaths[p] = o.get('new') or o.get('sha256') or o.get('to')
        for v in o.values(): walk(v)
    elif isinstance(o, list):
        for x in o: walk(x)
walk(sib)
shared = {'🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs': 'bcc0133fc50c',
          '🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🧬️schema/🔣️.json': '481629b89c16'}
def sha(p):
    try: return hashlib.sha256(open(p, 'rb').read()).hexdigest()
    except OSError: return None
rows = []
for base, dirs, files in os.walk(os.path.join(clone, '🧰️framework')):
    dirs[:] = [d for d in dirs if d not in ('node_modules', 'target', '.cache', 'dist', 'pkg', '.venv', '__pycache__')]
    for n in files:
        c = os.path.join(base, n); rel = os.path.relpath(c, clone)
        if os.path.islink(c): continue
        a, b = sha(live + rel), sha(c)
        if a == b: continue
        if rel in shared: rows.append({'path': rel, 'base': shared[rel], 'new': b, 'source': c}); continue
        if any(rel == p or rel.startswith(p.rstrip('/') + '/') for p in spaths) or any(k.endswith(rel) for k in spaths): continue
        rows.append({'path': rel, 'base': a, 'new': b, 'source': c})
json.dump(rows, open(out, 'w'), ensure_ascii=False, indent=1)
print(len(rows), 'paths in our set')
