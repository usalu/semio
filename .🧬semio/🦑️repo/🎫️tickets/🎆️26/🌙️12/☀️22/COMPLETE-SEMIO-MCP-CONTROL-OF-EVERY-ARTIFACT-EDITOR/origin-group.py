#!/usr/bin/env python3
"""🏡️ Finds what an author has not published yet below some folders: python3 origin-group.py <origin> <folder>…. Lists the folders on that machine with the read-only mesh verb `listing`, reads every file whose size or time does not fit the newest publication and keeps those whose text is in no publication, also against a later one of another machine: machines announce older copies, and nobody can have built on a text they never saw. Copies land in peer-read/<origin>, rows (origin, path) in live-tree/rehearsal-extra.tsv; rows of the same origin and folders are replaced. A file the author has put back to an earlier text of their own after publishing another one is taken as well. A text g1-server announced does not count as newer: it announces what its own disk holds, often an older state. Files the author has deleted without publishing it are only named."""
import base64, hashlib, json, os, pickle, subprocess, sys, time
T = os.path.dirname(os.path.realpath(__file__)); G = T + '/🗑️generated/live-tree'; os.chdir('/Users/ueli/Documents/semio'); origin, heads = sys.argv[1], [a.rstrip('/') for a in sys.argv[2:]]
E = pickle.load(open(G + '/journal.pickle', 'rb'))['entries']; SKIP = {'node_modules', 'target', '.cache', '.git', '🗑️generated', '.DS_Store'}; ms = lambda h: int(h.split('-')[0]); sha = lambda d: hashlib.sha256(d).hexdigest()
def call(verb, request):
    for wait in (0, 5, 20, 60):
        time.sleep(wait)
        try: r = subprocess.run(['repo', 'fleet', 'mesh', 'call', origin, verb, '--input=-', '--language=en'], input=json.dumps(request, ensure_ascii=False), capture_output=True, text=True, timeout=120)
        except subprocess.TimeoutExpired: last = 'no answer within 120 s'; continue
        try: a = json.loads(r.stdout[r.stdout.index('{'):]); assert a['ok']; return a['result']
        except (ValueError, KeyError, AssertionError): last = (r.stdout + r.stderr)[-300:]
    sys.exit(f'{origin} does not answer: {last}')
files, todo = {}, list(heads)
while todo:
    r = call('listing', {'dirs': todo[:200]}); todo = todo[200:] + r['rest']
    if r['truncated']: print('TRUNCATED', r['truncated'][:3])
    for row in r['rows']:
        for n, k, size, at in row.get('entries', []):
            p = f"{row['dir']}/{n}"
            if n in SKIP: continue
            if k == 'd': todo.append(p)
            elif k == 'f': files[p] = (size, at)
here = lambda p: os.stat(p) if os.path.isfile(p) else None; want = []
for p, (size, at) in files.items():
    v = E.get(p); h = max(v) if v else None
    if h and h[1] == 'put': f = f'/Volumes/semio-store/v1/blobs/{h[2][:2]}/{h[2]}'; fits = os.path.isfile(f) and os.path.getsize(f) == size and at < ms(h[0]) + 120000
    elif h: fits = at < ms(h[0])
    else: s = here(p); fits = s and s.st_size == size
    if not fits: want.append(p)
print(len(files), 'files there,', len(want), 'to look at', flush=True); take, behind, size = [], [], 0
while want:
    part, size = [], 0
    while want and len(part) < 40 and (not part or size + files[want[-1]][0] < 1_500_000): size += files[want[-1]][0]; part.append(want.pop())
    r = call('read', {'paths': part}); got = {x['path']: x['base64'] for x in r['rows'] if 'base64' in x}
    for p in part:
        if p not in got: print('NOT READ', p); continue
        d = base64.b64decode(got[p]); s, v = sha(d), E.get(p, set()); known = {x for q in v for x in q[2:]}
        if s in known and v and s != max(v)[2] and max(v)[0].endswith(origin) and files[p][1] > ms(max(v)[0]): f = f'{G}/peer-read/{origin}/{p}'; os.makedirs(os.path.dirname(f), exist_ok=True); open(f, 'wb').write(d); take.append(p); print('BACK TO AN EARLIER TEXT', p); continue
        if s in known or os.path.isfile(p) and sha(open(p, 'rb').read()) == s: behind.append(p) if s != max(v, default=(0, 0, s))[2] else None; continue
        newest = max(v, default=None)
        if newest and ms(newest[0]) > files[p][1] + 120000 and not newest[0].endswith((origin, 'g1-server')): print('AGAINST A LATER PUBLICATION OF', newest[0].split('-', 2)[2], p)
        f = f'{G}/peer-read/{origin}/{p}'; os.makedirs(os.path.dirname(f), exist_ok=True); open(f, 'wb').write(d); take.append(p)
inside = lambda p: any(p == h or p.startswith(h + '/') for h in heads); gone = [p for p in {q for q in E if inside(q) and max(E[q])[1] == 'put'} if p not in files]
X = T + '/live-tree/rehearsal-extra.tsv'; old = [l.rstrip('\n').split('\t') for l in open(X, encoding='utf8')] if os.path.exists(X) else []
rows = [r for r in old if not (r[0] == origin and inside(r[1]))] + [[origin, p] for p in sorted(take)]; open(X, 'w', encoding='utf8').write(''.join('\t'.join(r) + '\n' for r in rows))
O = T + '/live-tree/rehearsal-origins.tsv'; have = [l.rstrip('\n').split('\t') for l in open(O, encoding='utf8')] if os.path.exists(O) else []; open(O, 'w', encoding='utf8').write(''.join('\t'.join(r) + '\n' for r in [r for r in have if r[1] not in heads] + [[origin, h] for h in heads]))
print(origin, len(take), 'unpublished files read,', len(behind), 'files there are older publications,', len(gone), 'published files are absent there'); [print('  +', time.strftime('%d %H:%M', time.localtime(files[p][1] / 1000)), 'changed' if p in E or here(p) else 'new', p[-120:]) for p in take]; [print('  absent there', p[-120:]) for p in gone[:15]]
