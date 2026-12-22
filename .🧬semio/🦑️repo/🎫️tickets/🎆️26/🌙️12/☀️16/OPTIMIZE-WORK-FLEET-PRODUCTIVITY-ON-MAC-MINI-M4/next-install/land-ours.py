"""🛬️ Lands our next-install set as one batch (write-only tool: the read-only check is check-ours.py; any argument containing "dry" is refused with exit 64): checks every path first with land_checks (drift, source, open imports: nothing lands, exit 2), keeps rollback copies per target root, writes all paths in one pass, then strict-parses every changed TS/MJS and runs `node --check` on .mjs; any failure rolls every path back. Manifest rows: {path, base, new, source} with base null for new files and new null for deletions."""
import hashlib, json, os, shutil, subprocess, sys, time
if any('dry' in a.lower() for a in sys.argv[1:]): print('refused: land-ours.py only writes; use check-ours.py for a read-only check'); sys.exit(64)
man = json.load(open(sys.argv[1])); root = os.path.realpath(sys.argv[2] if len(sys.argv) > 2 else '/Users/ueli/Documents/semio')
keep = os.environ.get('LAND_ROLLBACK_ROOT', os.path.expanduser('~/.local/share/semio/land-ours-rollback')) + '/' + hashlib.sha256(root.encode()).hexdigest()[:12] + '/' + time.strftime('%Y%m%d-%H%M%S') + '/'
NODE, PARSE = '/Users/ueli/.local/bin/node', '/private/tmp/claude-501/s/894398857286/scratchpad/landing/strict/parse.mjs'
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import land_checks
found = land_checks.problems(man, root)
if found:
    print('NOTHING LANDS:', len(found)); [print('  ', k.upper(), p, d) for k, p, d in found[:20]]; sys.exit(2)
os.makedirs(keep, exist_ok=True); done = []
def rollback():
    for r in reversed(done):
        t = os.path.join(root, r['path']); b = keep + r['path']
        if os.path.exists(b): os.makedirs(os.path.dirname(t), exist_ok=True); shutil.copy2(b, t)
        elif os.path.exists(t): os.remove(t)
    print('ROLLED BACK', len(done))
t0 = time.time()
try:
    for r in man:
        t = os.path.join(root, r['path'])
        if os.path.exists(t): os.makedirs(os.path.dirname(keep + r['path']), exist_ok=True); shutil.copy2(t, keep + r['path'])
    for r in man:
        t = os.path.join(root, r['path']); done.append(r)
        if r['new'] is None: os.remove(t); continue
        os.makedirs(os.path.dirname(t), exist_ok=True); tmp = t + '.land-tmp'; shutil.copyfile(r['source'], tmp); os.replace(tmp, t)
    wrote = time.time() - t0
    ts = [os.path.join(root, r['path']) for r in man if r['new'] and r['path'].endswith(('.ts', '.mjs')) and not r['path'].endswith('.d.mts')]
    bad = subprocess.run([NODE, '--experimental-vm-modules', PARSE] + ts, capture_output=True, text=True) if ts else None
    if bad and bad.returncode: print(bad.stdout[-2000:]); rollback(); sys.exit(3)
    for p in [x for x in ts if x.endswith('.mjs')]:
        c = subprocess.run([NODE, '--check', p], capture_output=True, text=True)
        if c.returncode: print('node --check failed', p, c.stderr[-500:]); rollback(); sys.exit(3)
    print('landed', len(man), 'paths; writes', round(wrote, 2), 's; total', round(time.time() - t0, 2), 's; rollback copies', keep)
except Exception as e:
    print('ERROR', e); rollback(); sys.exit(4)
