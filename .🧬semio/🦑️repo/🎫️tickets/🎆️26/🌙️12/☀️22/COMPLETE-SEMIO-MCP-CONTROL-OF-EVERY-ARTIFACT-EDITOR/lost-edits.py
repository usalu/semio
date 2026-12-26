#!/usr/bin/env python3
"""🕳️ Finds our edits that another machine's version has overwritten: python3 lost-edits.py <tree with our edits> <the same tree before them> <tree to judge>. For each file we changed: how many of our added code lines the judged tree lacks (path, lacking, added, first lacking line). Moved or renamed code shows up too, so read each hit."""
import collections, concurrent.futures as cf, os, re, sys
ours, before, judged = (a.rstrip('/') for a in sys.argv[1:4]); SKIP = {'node_modules', 'target', '.git', '.cache', '🗑️generated', '.🧬semio'}
paths = []
for top in ('🧰️framework', '✏️s', '🌎️hub'):
    for r, d, names in os.walk(f'{ours}/{top}'):
        d[:] = [x for x in d if x not in SKIP]
        paths += [f'{r}/{n}'[len(ours) + 1:] for n in names if n.endswith(('.rs', '.toml', '.ts', '.json', '.wit'))]
def read(t, p):
    try: return open(f'{t}/{p}', 'rb').read()
    except OSError: return None
def judge(p):
    a, b, c = read(ours, p), read(before, p), read(judged, p)
    if a == b or a == c: return None
    if c is None: return p, -1, 0, 'the file is not there'
    lines = lambda t: [re.sub(rb'\s+', b' ', l).strip() for l in (t or b'').split(b'\n')]
    added = [l for l in (collections.Counter(lines(a)) - collections.Counter(lines(b))) if len(l) > 12]; have = set(lines(c)); lacking = [l for l in added if l not in have]
    return (p, len(lacking), len(added), lacking[0].decode('utf8', 'replace')[:160]) if lacking else None
with cf.ThreadPoolExecutor(6) as pool:
    for row in sorted(filter(None, pool.map(judge, paths, chunksize=64)), key=lambda r: -r[1]): print(*row, sep='\t')
