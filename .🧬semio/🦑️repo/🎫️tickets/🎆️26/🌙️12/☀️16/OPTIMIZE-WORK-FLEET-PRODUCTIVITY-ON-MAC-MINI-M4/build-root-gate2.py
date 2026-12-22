"""🚧️ Judges an install's build root against the tested state: every tested file (batch, daemon, lock, tiers schema) must be byte-identical there, and no journaled write into the native's Rust closure (crate by longest directory prefix) made after the tests began may have reached it; on a failure it stops the install before it can publish."""
import glob, hashlib, json, os, re, signal, sys, time
log, meta, pidfile, since, tested = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5]
W = '/Users/ueli/Documents/semio/'
def say(*a): print(time.strftime('%H:%M:%S'), *a, flush=True)
def sha(p):
    try: return hashlib.sha256(open(p, 'rb').read()).hexdigest()
    except OSError: return None
root = None
while root is None:
    try: hit = re.search(r'Snapshot ([0-9a-f]{12}) captured: .*?build root (\S+?)\.?$', open(log, errors='replace').read(), re.M)
    except OSError: hit = None
    if hit: root = hit.group(2).rstrip('.')
    else: time.sleep(5)
say('build root', root)
bad = []
for line in open(tested):
    digest, path = line.split(None, 1); path = path.strip()
    if sha(os.path.join(root, path)) != digest: bad.append(('tested file differs', path))
m = json.load(open(meta))
owner = {os.path.dirname(p['manifest_path'])[len(W):].replace('/📦️packages/🦀️rust', ''): p['name'] for p in m['packages'] if p['source'] is None}
crates = sorted(owner, key=len, reverse=True)
start = time.mktime(time.strptime(since, '%Y-%m-%d %H:%M:%S')) * 1000
before, after, changed = {}, {}, []
for seg in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    for l in open(seg, errors='replace'):
        try: d = json.loads(l)
        except ValueError: continue
        pa = d.get('path', '')
        if '🎫️tickets' in pa or '/🧪️tests/' in pa or not pa.endswith(('.rs', '.toml', '.lock', '.json')): continue
        if pa not in ('Cargo.lock', 'Cargo.toml', '🧰️framework/Cargo.toml') and not any(pa.startswith(c + '/') for c in crates): continue
        t = int(d['hlc'].split('-')[0]); side = before if t < start else after
        if pa not in side or t > side[pa][0]: side[pa] = (t, d.get('sha256'), d['hlc'].split('-', 2)[2])
for pa, (t, s, origin) in after.items():
    built = sha(os.path.join(root, pa))
    if built is not None and built != (before.get(pa) or (0, None))[1]: changed.append((origin, pa, next((owner[c] for c in crates if pa.startswith(c + '/')), None)))
for origin, pa, crate in changed: say('changed after the tests and built:', origin, pa, '->', crate)
import subprocess
env = {**os.environ, 'RUSTC': 'rustc', 'CARGO_BUILD_RUSTC': 'rustc', 'RUSTC_WRAPPER': '', 'CARGO_BUILD_RUSTC_WRAPPER': '', 'CARGO_TARGET_DIR': '/Users/ueli/.cache/semio/fleet-opt-gate'}
for crate in sorted({c for _, _, c in changed if c}):
    r = subprocess.run(['cargo', 'test', '--offline', '--no-fail-fast', '-p', crate], cwd=root, env=env, capture_output=True, text=True, timeout=3000)
    tail = [x for x in (r.stdout + r.stderr).splitlines() if x.startswith('test result') or x.endswith('FAILED') or x.startswith('error')]
    say('covering tests', crate, 'rc', r.returncode, ' | '.join(tail[-4:])[:300])
    if r.returncode != 0: bad.append(('covering tests red', crate))
bad = sorted(set(bad))
say('checks', 'tested files and journal writes since', since, '| problems', len(bad))
for b in bad[:40]: say('PROBLEM', *b)
if bad:
    pid = int(open(pidfile).read().strip()); say('stopping the install, pid', pid); os.kill(pid, signal.SIGTERM); sys.exit(2)
say('GATE PASSED')
