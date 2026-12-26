#!/usr/bin/env python3
"""🔎️ Lists mounted files that a round's snapshot lacked, for the replication work: python3 missing-files.py <round log>…. One line each in live-tree/missing-files.tsv: target, mounting file, state in live, newest journal entry of the target and of the mounting file, machines that have the target with content hash and file time. Asks with the read-only mesh verb `read`."""
import concurrent.futures as cf, glob, json, os, pickle, re, subprocess, sys, time
os.chdir('/Users/ueli/Documents/semio'); T = os.path.dirname(os.path.abspath(__file__)); G = T + '/🗑️generated/live-tree'
sys.path.insert(0, T); entries = pickle.load(open(f'{G}/journal.pickle', 'rb'))['entries']; own = json.load(open('.cache/f/machine.json'))['originId']; wanted = {}
decode = lambda t: re.sub(r'\\u\{([0-9a-fA-F]+)\}', lambda m: chr(int(m[1], 16)), t)
for log in sys.argv[1:]:
    for l in open(log, 'rb').read().decode('utf8', 'ignore').splitlines():
        if not l.startswith('MOUNT '): continue
        _, target, source = l.split('\t')
        if not source.endswith('.rs'):
            hits = [p for p in glob.glob(glob.escape(source.rstrip('/')) + '*') if p.endswith('.rs')]
            folder = os.path.dirname(os.path.dirname(target))
            while not hits and len(folder) >= len(source) - 40 and folder: hits = [f'{folder}/🦀️.rs'] if os.path.exists(f'{folder}/🦀️.rs') and f'{folder}/🦀️.rs'.startswith(source) else []; folder = os.path.dirname(folder)
            source = hits[0] if hits else source + '… (cut in the log)'
        wanted[decode(target)] = source
paths = sorted(wanted); stamp = lambda ms: time.strftime('%d %H:%M:%S', time.localtime(ms / 1000)); have = {p: [] for p in paths}; silent = []
def last(p):
    if not entries.get(p): return 'never published'
    h, op, s, _ = max(entries[p]); return f"{op} {stamp(int(h.split('-')[0]))} {h.split('-', 2)[2]} {(s or '')[:12]}"
def ask(origin):
    try: r = subprocess.run(['repo', 'fleet', 'mesh', 'call', origin, 'read', '--input=-', '--language=en'], input=json.dumps({'paths': paths}, ensure_ascii=False), capture_output=True, text=True, timeout=60); return origin, json.loads(r.stdout)['result']['rows']
    except (subprocess.TimeoutExpired, ValueError, KeyError): return origin, None
with cf.ThreadPoolExecutor(2) as pool:
    for origin, rows in pool.map(ask, [o for o in [f'g1-m{n:02}' for n in range(1, 24)] + ['g1-server'] if o != own]):
        if rows is None: silent.append(origin); continue
        for r in rows:
            if 'sha256' in r and r['path'] in have: have[r['path']].append(f"{origin} {r['sha256'][:12]} {stamp(r['mtimeMs'])}")
with open(f'{T}/live-tree/missing-files.tsv', 'w', encoding='utf8') as f:
    print('missing file', 'mounted by', 'in live now', 'journal: missing file', 'journal: mounting file', 'machines that have it (hash, file time)', sep='\t', file=f)
    for p in paths: print(p, wanted[p], 'yes' if os.path.exists(p) else 'no', last(p), last(wanted[p]), '; '.join(have[p]) or 'none that answered', sep='\t', file=f)
print(len(paths), 'files,', sum(bool(v) for v in have.values()), 'found,', sum(not entries.get(p) for p in paths), 'never published,', sum(os.path.exists(p) for p in paths), 'in live now; no answer:', ' '.join(silent))
