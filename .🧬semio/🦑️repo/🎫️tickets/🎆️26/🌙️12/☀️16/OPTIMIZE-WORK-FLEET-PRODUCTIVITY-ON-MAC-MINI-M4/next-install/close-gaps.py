"""🩹️ Closes half-landed imports: bundles entry modules with bun; for each "No matching export"/"Could not resolve" error finds the origin that last published the importer, reads that origin's exporter (sha-checked) and stages it when it is a pure superset of the live file (base = live sha) or missing live (base null); anything else is reported for review. Repeats until the entries bundle or nothing more can be staged; never writes the tree (landing is land-ours.py)."""
import base64, glob, hashlib, json, os, re, subprocess, sys
W, S = '/Users/ueli/Documents/semio/', '/private/tmp/claude-501/s/987926394926/scratchpad/'
BUN = '/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun'
out = sys.argv[1]; entries = sys.argv[2:]; os.makedirs(out, exist_ok=True)
NOEXP = re.compile(r'No matching export in "([^"]+)" for import "([^"]+)"\n(?:.*\n){0,3}?\s*at (\S+?):\d+:\d+')
NORES = re.compile(r'Could not resolve: "([^"]+)"[^\n]*\n(?:.*\n){0,3}?\s*at (\S+?):\d+:\d+')
def bundle(e):
    r = subprocess.run([BUN, 'build', '--target=bun', '--outdir=' + out + '/bundle', W + e], capture_output=True, text=True, timeout=300, cwd=W)
    return r.returncode, r.stderr
def last_publisher(path):
    best = None
    for p in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
        o = p.split('/origins/')[1].split('/')[0]
        for l in open(p, errors='replace'):
            if path not in l: continue
            try: d = json.loads(l)
            except ValueError: continue
            if d.get('path') == path and (best is None or d['hlc'] > best[0]): best = (d['hlc'], o)
    return best[1] if best else None
def read(o, path):
    r = subprocess.run([S + 'mc.sh', o, 'read', json.dumps({'paths': [path]}, ensure_ascii=False)], capture_output=True, text=True, env={**os.environ, 'CAP': '90000000'})
    row = json.loads(r.stdout)['answer']['result']['rows'][0]
    if not row.get('base64'): return None
    b = base64.b64decode(row['base64']); assert hashlib.sha256(b).hexdigest() == row['sha256']; return b
rel = lambda p: os.path.relpath(os.path.realpath(p if os.path.isabs(p) else W + p), os.path.realpath(W))
man, review, staged = [], [], {}
for rnd in range(12):
    gaps = []
    for e in entries:
        rc, err = bundle(e)
        gaps += [(rel(x), rel(i), n) for x, n, i in NOEXP.findall(err)]
        gaps += [(os.path.normpath(os.path.join(os.path.dirname(rel(i)), s)), rel(i), None) for s, i in NORES.findall(err) if s.startswith('.')]
    gaps = [g for g in dict.fromkeys(gaps) if g[0] not in staged and g[0] not in {r[0] for r in review}]
    if not gaps: break
    for exp, imp, name in gaps:
        o = last_publisher(imp); b = read(o, exp) if o else None; live = open(W + exp, 'rb').read() if os.path.exists(W + exp) else None
        if b is None: review.append((exp, imp, name, o, 'origin lacks the exporter')); continue
        if name and ('export' not in b.decode(errors='replace') or name not in b.decode(errors='replace')): review.append((exp, imp, name, o, 'origin version lacks the export too')); continue
        if live is not None:
            ll, bl = live.decode(errors='replace').splitlines(), set(b.decode(errors='replace').splitlines())
            if any(x not in bl for x in ll): review.append((exp, imp, name, o, 'origin version drops live lines')); continue
        f = os.path.join(out, '%03d' % len(man) + os.path.splitext(exp)[1]); open(f, 'wb').write(b)
        staged[exp] = 1; man.append({'path': exp, 'base': hashlib.sha256(live).hexdigest() if live else None, 'new': hashlib.sha256(b).hexdigest(), 'source': f, 'origin': o, 'importer': imp, 'name': name})
    json.dump(man, open(out + '/manifest.json', 'w'), ensure_ascii=False, indent=1)
    break
for m in man: print('STAGED from', m['origin'], m['path'], '| for', m['name'], 'imported by', m['importer'][-60:])
for r in review: print('REVIEW', r)
print('staged', len(man), '| review', len(review))
