"""🔎️ Finds the stored rlib of crates in the local content store by reading action records newest first; stops when every name is found. Reads only. usage: find-rlib.py <libname>..."""
import glob, json, os, re, sys, time
wanted = set(sys.argv[1:]); D = os.path.expanduser('~/.local/share/semio/lost-cache-index-2026-12-27/'); L = '/Users/ueli/Documents/semio/.cache/b/p/m/fleet/cache-server'
O = os.path.expanduser('~/.cache/semio/cas/v1/o/'); records = []
for store in [L] + sorted(glob.glob(D + '*/fleet/cache-server')):
    try: lines = open(store + '/fleet/provenance.jsonl')
    except OSError: continue
    for line in lines:
        try: r = json.loads(line)
        except ValueError: continue
        if r.get('t', 0) > 1798260000000: records.append((r['t'], f"{store}/v1/{r['n']}/{r['k']}/{r['y'][:2]}/", r['y'], r['o']))
records.sort(reverse=True); print('records', len(records), flush=True); looked = 0
for t, folder, y, origin in records:
    data = None
    for name in (y, y[2:]):
        try: data = open(folder + name, 'rb').read(); break
        except OSError: pass
    looked += 1
    if data is None: continue
    for name in list(wanted):
        at = data.find(name.encode())
        if at < 0 or b'.rlib' not in data: continue
        for m in re.finditer(name.encode() + rb'[^\x00-\x1f]*?\.rlib.{0,8}?([0-9a-f]{64})', data, re.S):
            h = m[1].decode(); path = next((p for p in (O + h[:2] + '/' + h, O + h[:2] + '/' + h[2:]) if os.path.exists(p)), None)
            print(time.strftime('%d %H:%M', time.localtime(t / 1000)), origin, name, h, path, path and os.path.getsize(path) >> 20, 'looked', looked, flush=True)
            if path: wanted.discard(name)
    if not wanted: break
print('looked', looked, 'missing', wanted)
