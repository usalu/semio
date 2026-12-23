#!/usr/bin/env python3
"""🕰️ Which source files other machines changed after a moment: python3 as-of.py "<YYYY-MM-DD HH:MM>" writes 🗑️generated/shared/as-of.json (path → version of that moment, newest version, origin)."""
import collections, json, os, runpy, sys, time
T = os.path.dirname(os.path.abspath(__file__)); at = time.mktime(time.strptime(sys.argv[1], '%Y-%m-%d %H:%M')) * 1000
TREES = ('🧰️framework/', '✏️s/', '🌎️hub/', 'Cargo.toml', 'Cargo.lock', '.cargo/')
fetch = runpy.run_path(f'{T}/fetch-missing.py', run_name='fetch')
found = fetch['histories'](lambda p: p.startswith(TREES) and '🛍️products/🦑️repo/' not in p and not ('/🏃️process/' in p and p.endswith('.json')) and not p.endswith(('.ts', '.tsx', '.md', '.py', '.mjs', '.wasm', '.html', '.css')))
out = {}
for path, versions in found.items():
    late = [v for v in versions if int(v[0].split('-')[0]) >= at and not v[0].endswith('-g1-m14')]
    if not late: continue
    then = [v for v in versions if int(v[0].split('-')[0]) < at]
    out[path] = {'then': then[-1][2] if then and then[-1][1] == 'put' else None, 'base': late[0][3], 'now': late[-1][2], 'operation': late[-1][1], 'origin': late[-1][0].split('-', 2)[2], 'known': bool(then)}
json.dump(out, open(f'{T}/🗑️generated/shared/as-of.json', 'w', encoding='utf8'), ensure_ascii=False)
print(len(out), collections.Counter(os.path.splitext(p)[1] for p in out), collections.Counter('/'.join(p.split('/')[:3]) for p in out).most_common(24), sum(not e['known'] for e in out.values()), 'new', sum(e['operation'] != 'put' for e in out.values()), 'deleted', sum(e['base'] != e['then'] for e in out.values()), 'base differs')
