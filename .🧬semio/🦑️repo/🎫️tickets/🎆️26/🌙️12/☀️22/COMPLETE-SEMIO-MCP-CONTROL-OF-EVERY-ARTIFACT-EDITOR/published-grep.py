#!/usr/bin/env python3
"""🔦️ Searches every published version of files, not only the newest: python3 published-grep.py <regex> <path part>…; prints time, origin, whether live-next, live or neither holds that version, line and path."""
import concurrent.futures as cf, hashlib, os, pickle, re, sys, time
T = os.path.dirname(os.path.realpath(__file__)); os.chdir('/Users/ueli/Documents/semio'); E = pickle.load(open(T + '/🗑️generated/live-tree/journal.pickle', 'rb'))['entries']; rx = re.compile(sys.argv[1]); parts = sys.argv[2:]
sha = lambda p: hashlib.sha256(open(p, 'rb').read()).hexdigest() if os.path.isfile(p) else None
def look(job):
    p, h, s = job
    try: t = open(f'/Volumes/semio-store/v1/blobs/{s[:2]}/{s}', encoding='utf8').read()
    except (OSError, UnicodeDecodeError): return None
    m = rx.search(t); return (h, p, s, t[:m.start()].count('\n') + 1, t[t.rfind('\n', 0, m.start()) + 1:].split('\n')[0].strip()) if m else None
jobs = [(p, h, s) for p, v in E.items() if p.endswith(('.rs', '.toml')) and all(x in p for x in parts) for h, op, s, _ in v if op == 'put' and s]
with cf.ThreadPoolExecutor(16) as pool:
    for h, p, s, n, line in sorted(filter(None, pool.map(look, jobs)), key=lambda r: (r[1], r[0])):
        where = '+'.join(w for w, r in (('next', '.cache/native-mcp/live-next/'), ('live', '')) if sha(r + p) == s) or '-'; print(time.strftime('%d/%H:%M', time.localtime(int(h.split('-')[0]) / 1000)), h.split('-', 2)[2], s[:6], where, p[-110:] + ':' + str(n), line[:200], sep=' | ')
