"""🌊️ Records which finished crates the machines publish to the shared cache in a time window, as it happens (entries can be evicted later), with machine, time and the digests of the .rlib and .rmeta. Reads the cache server's records only. usage, from the checkout root: wave-of-crates.py <begin 'YYYY-MM-DD HH:MM:SS'> <minutes> <rows.jsonl>"""
import collections, json, os, re, sys, time
begin = time.mktime(time.strptime(sys.argv[1], '%Y-%m-%d %H:%M:%S')) * 1000; end = begin + float(sys.argv[2]) * 60000; L = '/Users/ueli/Documents/semio/.cache/b/p/m/fleet/cache-server'; P = L + '/fleet/provenance.jsonl'
name = re.compile(rb'lib([a-z][a-z0-9_]+?)(?:-[0-9a-f]{8,}|@@[^\x00-\x1f]*?)?\.(rlib|rmeta)[\x00-\x20]{0,10}?.{0,4}?([0-9a-f]{64})', re.S)
def crates(r):
    for n in (r['y'], r['y'][2:]):
        try: data = open(f"{L}/v1/{r['n']}/{r['k']}/{r['y'][:2]}/{n}", 'rb').read(2000000); break
        except OSError: data = None
    if data is None: return None
    found = collections.defaultdict(dict)
    for m in name.finditer(data): found[m[1].decode()][m[2].decode()] = m[3].decode()
    return found
seen = set(); at = 0; missed = 0; others = 0; rows = 0
with open(sys.argv[3], 'a') as out:
    while True:
        with open(P, 'rb') as f:
            f.seek(at); chunk = f.read(); cut = chunk.rfind(b'\n') + 1; at += cut
        for line in chunk[:cut].splitlines():
            try: r = json.loads(line)
            except ValueError: continue
            if not begin <= r.get('t', 0) <= end or r['y'] in seen: continue
            seen.add(r['y']); c = crates(r)
            if c is None: missed += 1
            elif not c: others += 1
            for k, v in (c or {}).items(): out.write(json.dumps({'t': r['t'], 'o': r['o'], 'crate': k, **v}) + '\n'); rows += 1
        out.flush(); print(time.strftime('%T'), 'rows', rows, 'no crate', others, 'record gone', missed, flush=True)
        if time.time() * 1000 > end + 120000: break
        time.sleep(60)
