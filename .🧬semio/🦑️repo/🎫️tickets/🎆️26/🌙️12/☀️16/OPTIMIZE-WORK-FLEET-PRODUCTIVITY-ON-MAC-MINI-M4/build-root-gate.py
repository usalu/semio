"""🚧️ Waits for the install's build snapshot ("Snapshot <digest> captured ... build root <dir>") and compares every file of the native's Rust closure (crate directories of the repo CLI plus the root manifests) in that build root with the tested live tree; on any difference it kills the install before it can publish and names the files."""
import hashlib, json, os, re, signal, subprocess, sys, time
log, meta, pidfile = sys.argv[1], sys.argv[2], sys.argv[3]
W = '/Users/ueli/Documents/semio/'
m = json.load(open(meta))
dirs = sorted({os.path.dirname(p['manifest_path'])[len(W):].replace('/📦️packages/🦀️rust', '') for p in m['packages'] if p['source'] is None})
def say(*a): print(time.strftime('%H:%M:%S'), *a, flush=True)
def sha(p):
    try: return hashlib.sha256(open(p, 'rb').read()).hexdigest()
    except OSError: return None
root = None
while root is None:
    try: text = open(log, errors='replace').read()
    except OSError: text = ''
    hit = re.search(r'Snapshot ([0-9a-f]{12}) captured: .*?build root (\S+?)\.?$', text, re.M)
    if hit: root = hit.group(2).rstrip('.')
    else: time.sleep(5)
say('build root', root)
files = ['Cargo.lock', 'Cargo.toml', '🧰️framework/Cargo.toml']
for d in dirs:
    for base, subdirs, names in os.walk(W + d):
        subdirs[:] = [s for s in subdirs if s not in ('target', 'node_modules', '.cache', 'dist', 'pkg', '.venv', '__pycache__', '.pytest_cache')]
        for n in names:
            if n.endswith(('.rs', '.toml', '.json', '.lock')): files.append(os.path.relpath(os.path.join(base, n), W))
files = sorted(set(files))
diff = [f for f in files if sha(W + f) != sha(os.path.join(root, f))]
say('compared', len(files), 'files of the native closure; differences', len(diff))
for f in diff[:40]: say('DIFF', f)
if diff:
    pid = int(open(pidfile).read().strip())
    say('stopping the install, pid', pid)
    os.kill(pid, signal.SIGTERM)
    sys.exit(2)
say('GATE PASSED: the build root equals the tested tree for the native closure')
