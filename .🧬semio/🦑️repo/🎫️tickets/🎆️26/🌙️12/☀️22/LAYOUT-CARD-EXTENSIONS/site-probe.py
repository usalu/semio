#!/usr/bin/env python3
"""📡️ Asks every mesh machine which of the given files it holds (read only listing): site-probe.py <path>…"""
import concurrent.futures as cf, json, os, subprocess, sys, time
machines = [f'g1-m{n:02}' for n in range(1, 23) if n not in (5, 9, 17, 19)] + ['g1-server']; wanted = sys.argv[1:]
dirs = sorted({os.path.dirname(p) for p in wanted})
def ask(origin):
    try: r = subprocess.run(['repo', 'fleet', 'mesh', 'call', origin, 'listing', '--input=-', '--language=en'], input=json.dumps({'dirs': dirs}, ensure_ascii=False), capture_output=True, text=True, errors='replace', timeout=120); rows = json.loads(r.stdout)['result']['rows']
    except Exception as e: return origin, None
    return origin, {f"{row['dir']}/{n}": (size, at) for row in rows for n, kind, size, at in row.get('entries', [])}
with cf.ThreadPoolExecutor(6) as pool: answers = dict(pool.map(ask, machines))
print('no answer:', [o for o, v in answers.items() if v is None])
for p in wanted:
    have = sorted(((at / 1000 if at > 1e11 else at), o, size) for o, v in answers.items() if v and p in v for size, at in [v[p]])
    print(p.split('🔨️modules/', 1)[-1], [(o, size, time.strftime('%d %H:%M', time.localtime(at))) for at, o, size in have[::-1][:4]], len(have))
