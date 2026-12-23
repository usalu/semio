"""🩹 Merge a locally overwritten version (.cache/f/lost/<id>) with the version that replaced it.

Usage: merge-lost.py <lost id> [--fix]   The base is the recorded version closest to the replacing one."""
import difflib, json, os, runpy, subprocess, sys, tempfile
T = os.path.dirname(os.path.abspath(__file__))
f = runpy.run_path(T + '/fetch-missing.py', run_name='fetch')
D = '.cache/f/lost/' + sys.argv[1]; path = json.load(open(D + '/.lost.json'))['path']
ours = open(D + '/' + os.path.basename(path), encoding='utf8').read(); theirs = open(path, encoding='utf8').read()
def blob(h):
    try: return open(f'/Volumes/semio-store/v1/blobs/{h[:2]}/{h}', encoding='utf8').read()
    except (OSError, TypeError, UnicodeDecodeError): return None
def distance(a, b):
    a, b = a.splitlines(), b.splitlines(); return sum(1 for l in difflib.unified_diff(a, b, n=0, lineterm='') if l[:1] in '+-')
best = None
for v in f['histories'](lambda p: p == path)[path]:
    t = blob(v[2])
    if t is None or t == theirs: continue
    score = distance(t, theirs) + distance(t, ours)
    if best is None or score <= best[0]: best = (score, v[0], t)
print(path[-110:], 'base', best and best[:2])
with tempfile.TemporaryDirectory() as d:
    for n, t in (('o', ours), ('b', best[2]), ('t', theirs)): open(f'{d}/{n}', 'w', encoding='utf8').write(t)
    r = subprocess.run(['git', 'merge-file', '-p', f'{d}/o', f'{d}/b', f'{d}/t'], capture_output=True, text=True)
print('conflicts', r.returncode, 'against theirs', distance(r.stdout, theirs), 'against ours', distance(r.stdout, ours))
if '--fix' in sys.argv and r.returncode == 0: open(path, 'w', encoding='utf8').write(r.stdout)
elif r.returncode: print('\n'.join(l for l in difflib.unified_diff(ours.splitlines(), r.stdout.splitlines(), lineterm='', n=0))[:5000])
