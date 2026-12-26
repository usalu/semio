#!/usr/bin/env python3
"""⏰️ Puts files of live-next that changed after the last dry run on the finished view: python3 view-late.py [--check] [=path…]. Since the freeze of 25 December only the named paths are written; every other newer file is listed as held back. A file is copied when the view holds our own text or the text live-next had before (the clone's base, live, or its newest publication); if the view holds something else, both changed: a three-way merge against that base, and without a clean one it is only named (exit 1). Adds the rows to landing-plan.tsv and rehearsal.tsv; writes only the view and these tables."""
import pathlib, subprocess, sys
if "--check" not in sys.argv and subprocess.run([sys.executable, str(pathlib.Path(__file__).resolve().parents[0] / "view-may-write.py")]).returncode:
    sys.exit(1)
import hashlib, json, os, pickle, subprocess, sys
T = os.path.dirname(os.path.realpath(__file__)); G = T + '/🗑️generated/live-tree'; os.chdir('/Users/ueli/Documents/semio'); V, N, B = '.cache/live-tree/view/', '.cache/native-mcp/live-next/', '.cache/live-tree/base/'
E = pickle.load(open(G + '/journal.pickle', 'rb'))['entries']; since = os.path.getmtime(G + '/index.log'); sha = lambda f: hashlib.sha256(open(f, 'rb').read()).hexdigest() if os.path.isfile(f) else None; tsv = lambda f: [l.rstrip('\n').split('\t') for l in open(f, encoding='utf8') if l.strip()]
plan, table = {r[4]: r for r in tsv(T + '/live-tree/landing-plan.tsv')}, {r[2]: r for r in tsv(T + '/live-tree/rehearsal.tsv')}; bad = 0; named = {x[1:] for x in sys.argv[1:] if x[0] == '='}; aside = {r[0] for r in tsv(T + '/live-tree/landing-theirs.tsv')} | {c['path'] for c in json.load(open(T + '/live-tree/view-fixes.json', encoding='utf8'))}
for top in ('✏️s', '🌎️hub', '🧰️framework'):
    for d, ds, fs in os.walk(N + top):
        ds[:] = [x for x in ds if x not in ('target', 'node_modules', '🗑️generated')]
        for f in fs:
            p = f'{d}/{f}'[len(N):]
            if f in ('Cargo.lock', '.DS_Store') or p in aside or os.path.getmtime(N + p) < since: continue
            new, now, before = sha(N + p), sha(V + p), sha(B + p); head = max(E.get(p, []), default=(None, 'put', None)); how = 'copied'
            if new == now: continue
            if now not in (None, before, sha(p) if sha(p) == before else before) and now != head[2]: how = 'merged'
            elif now != before and now is not None and before is not None: how = 'merged'
            if table.get(p, ['live'])[0].startswith('ours'): how = 'copied'
            text = open(N + p, 'rb').read()
            if how == 'merged':
                r = subprocess.run(['git', 'merge-file', '-p', '--diff3', V + p, B + p if before else '/dev/null', N + p], capture_output=True)
                if r.returncode: bad += p in named; print('BOTH CHANGED' if p in named else 'HELD BACK, both changed', p); continue
                text = r.stdout
                if text == open(V + p, 'rb').read(): continue
            if p not in named: print('HELD BACK', p); continue
            print(how, p[-150:])
            if '--check' in sys.argv: continue
            os.makedirs(os.path.dirname(V + p), exist_ok=True); open(V + p + '.new', 'wb').write(text); os.replace(V + p + '.new', V + p)
            plan[p] = ['write' if how == 'copied' else 'merge', 'after the dry run', sha(p) or '-', new, p]; table[p] = ['ours: write' if how == 'copied' else 'merged', '-', p]
if '--check' not in sys.argv:
    open(T + '/live-tree/landing-plan.tsv', 'w', encoding='utf8').write(''.join('\t'.join(r) + '\n' for r in plan.values())); open(T + '/live-tree/rehearsal.tsv', 'w', encoding='utf8').write(''.join('\t'.join(table[p]) + '\n' for p in sorted(table)))
sys.exit(bool(bad))
