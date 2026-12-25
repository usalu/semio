"""🗂️ Incremental index of the fleet journal: reads segments in parallel and only what grew since the last call, then lists files whose newest published version is not here. python3 journal-index.py [--hours=48] [--history <path part>]"""
import collections, concurrent.futures as cf, fcntl, glob, hashlib, json, os, pickle, sys, time
os.chdir('/Users/ueli/Documents/semio')
T = os.path.dirname(os.path.abspath(__file__)); CACHE = f'{T}/🗑️generated/live-tree/journal.pickle'
STORE = '/Volumes/semio-store/v1'
hours = float(next((a[8:] for a in sys.argv if a.startswith('--hours=')), 48))
def load():
    try: return pickle.load(open(CACHE, 'rb'))
    except (OSError, EOFError, ValueError, KeyError, pickle.UnpicklingError): return {'offsets': {}, 'entries': {}, 'hours': 0}
def read(name, offset):
    try:
        with open(name, 'rb') as f: f.seek(offset); data = f.read()
    except OSError: return name, offset, []
    end = data.rfind(b'\n') + 1; out = []
    for line in data[:end].split(b'\n'):
        try: e = json.loads(line)
        except ValueError: continue
        p = e.get('path')
        if p and '🎫️tickets' not in p and not p.startswith(('.git/', '.%')): out.append((p, e['hlc'], e['operation'], e.get('sha256'), e.get('base')))
    return name, offset + end, out
def index():
    state = load()
    if hours > state['hours']: state = {'offsets': {}, 'entries': {}, 'hours': hours}
    cut = time.time() - state['hours'] * 3600; jobs = []
    folders = [f'{d}/segments' for d in glob.glob(f'{STORE}/origins/*')]
    def walk(d):
        found = []
        for root, _, names in os.walk(d):
            for n in names:
                p = f'{root}/{n}'
                try: s = os.stat(p)
                except OSError: continue
                if s.st_mtime >= cut and s.st_size > state['offsets'].get(p, 0): found.append((p, state['offsets'].get(p, 0)))
        return found
    with cf.ThreadPoolExecutor(12) as pool:
        for found in pool.map(walk, folders): jobs += found
        for name, offset, out in pool.map(lambda j: read(*j), jobs):
            state['offsets'][name] = offset
            for p, *rest in out: state['entries'].setdefault(p, set()).add(tuple(rest))
    pickle.dump(state, open(CACHE + '.new', 'wb')); os.replace(CACHE + '.new', CACHE)
    return state['entries'], len(jobs)
try: HASHES = pickle.load(open(CACHE + '.hashes', 'rb'))
except (OSError, EOFError, ValueError, KeyError, pickle.UnpicklingError): HASHES = {}
def sha(p):
    """🧮️ Content hash of a live file, remembered by its time and size."""
    try: s = os.stat(p)
    except OSError: return None
    if not os.path.isfile(p): return None
    key = (s.st_mtime_ns, s.st_size)
    if HASHES.get(p, (None,))[0] != key: HASHES[p] = (key, hashlib.sha256(open(p, 'rb').read()).hexdigest())
    return HASHES[p][1]
stamp = lambda h: time.strftime('%d %H:%M:%S', time.localtime(int(h.split('-')[0]) / 1000))
if __name__ == '__main__':
    began = time.time(); turn = open(CACHE + '.lock', 'w'); fcntl.flock(turn, fcntl.LOCK_EX); entries, read_count = index()
    print(f'{read_count} segments read, {len(entries)} paths, {time.time() - began:.0f}s', file=sys.stderr)
    if '--history' in sys.argv:
        part = sys.argv[sys.argv.index('--history') + 1]
        for p in sorted(entries):
            if part in p:
                print(p, 'live', (sha(p) or 'absent')[:10])
                for h, op, s, b in sorted(entries[p]): print('  ', stamp(h), h.split('-', 2)[2], op, (s or '')[:12], 'on', (b or '')[:12])
        sys.exit()
    states = collections.Counter()
    for p, versions in sorted(entries.items()):
        h, op, want, base = max(versions); here = sha(p)
        if op != 'put' or here == want or int(h.split('-')[0]) > (time.time() - 180) * 1000: continue
        known = {v for _, _, s, b in versions for v in (s, b)}
        state = 'absent' if here is None else 'older' if here in known else 'own'
        states[state] += 1; print(state, stamp(h), h.split('-', 2)[2], p, sep='\t')
    pickle.dump(HASHES, open(CACHE + '.hashes.new', 'wb')); os.replace(CACHE + '.hashes.new', CACHE + '.hashes')
    print(dict(states), file=sys.stderr)
