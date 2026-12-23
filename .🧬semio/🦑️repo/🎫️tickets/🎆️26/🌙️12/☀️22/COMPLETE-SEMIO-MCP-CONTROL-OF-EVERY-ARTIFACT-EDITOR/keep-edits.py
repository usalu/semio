#!/usr/bin/env python3
"""🛟️ Watches .cache/f/lost. A lost copy is not necessarily this machine's edit: the replica also keeps incoming versions it holds back there, so
each copy is first looked up in the fleet journal by its sha256. A version another machine published is never merged or called ours: it is written
when it is that path's newest version, newer than the live file, and the live file holds no unpublished edit; otherwise it is reported as HELD with
both origins or left alone. Only a copy no other machine published is an edit of ours: it is put back when the replica replaced it with content the
path already had, merged with genuinely new content when both fit together, and otherwise reported.
python3 keep-edits.py [--since epoch] [--dry-run]; --dry-run judges the existing copies once and writes nothing."""
import glob, hashlib, json, mmap, os, re, subprocess, sys, tempfile, time
BASE = 'f7277870b18d'; os.chdir('/Users/ueli/Documents/semio'); LOST = '.cache/f/lost'
MACHINE = json.load(open('.cache/f/machine.json')); OWN = MACHINE['originId']; STORE = MACHINE['storeRoot'] + '/v1'
RUSTC = os.path.expanduser('~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc')
DRY = '--dry-run' in sys.argv
since = float(sys.argv[sys.argv.index('--since') + 1]) if '--since' in sys.argv else 0 if DRY else time.time()
done = {d for d in os.listdir(LOST) if os.path.getmtime(f'{LOST}/{d}') < since}
sha = lambda b: hashlib.sha256(b).hexdigest()
def known(path, before_ms, hlc, lost):
    r = subprocess.run(['git', 'show', f'{BASE}:{path}'], capture_output=True); s = {sha(r.stdout)} if r.returncode == 0 else set()
    for l in open('.cache/f/conflicts/events.jsonl', encoding='utf8', errors='replace'):
        try: e = json.loads(l)
        except ValueError: continue
        if e.get('path') == path and e.get('atMs', 0) < before_ms and e.get('hlc') != hlc and e.get('local') != lost: s |= {e.get('sha256'), e.get('base')}
    return s
def histories(paths):
    """📜️ Every journal entry of every machine for each of the paths, oldest first."""
    found = {p: [] for p in paths}
    wanted = [(p, b'"path":' + json.dumps(p, ensure_ascii=False).encode()) for p in found]
    for segment in glob.glob(f'{STORE}/origins/*/segments/*.jsonl'):
        try:
            with open(segment, 'rb') as file, mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ) as text:
                for path, needle in wanted:
                    at = text.find(needle)
                    while at >= 0:
                        end = text.find(b'\n', at); end = len(text) if end < 0 else end
                        try: e = json.loads(text[text.rfind(b'\n', 0, at) + 1:end])
                        except ValueError: e = {}
                        if e.get('path') == path: found[path].append(e)
                        at = text.find(needle, end)
        except (OSError, ValueError): continue
    for entries in found.values(): entries.sort(key=lambda e: e['hlc'])
    return found
def origin(e): return e['hlc'].split('-', 2)[2]
def first(entries, digest): return next((e for e in entries if e.get('sha256') == digest), None)
def committed(path):
    r = subprocess.run(['git', 'show', f'{BASE}:{path}'], capture_output=True)
    return sha(r.stdout) if r.returncode == 0 else None
def incoming(path, now, mine, entries):
    """📨️ The verdict on a copy that is not our edit, or None when it is one: (write it, message)."""
    lost, live = sha(mine), sha(now)
    published = first(entries, lost)
    if published is None: return (False, 'lost copy is the last commit, nothing of ours') if lost == committed(path) else None
    if origin(published) == OWN: return None
    head = entries[-1]; current = first(entries, live); theirs = origin(published)
    if head['operation'] != 'put' and head['hlc'] > published['hlc']: return (False, f'stale copy of {theirs}, the path was deleted later by {origin(head)}')
    if current is not None and current['hlc'] >= published['hlc']: return (False, f'stale copy of {theirs}, live ({origin(current)}) is newer')
    newest = max((first(entries, e['sha256']) for e in entries if e['operation'] == 'put'), key=lambda e: e['hlc'])
    if newest['sha256'] != lost: return (False, f'HELD: copy of {theirs} is superseded by a version of {origin(newest)} that is not this copy; live ({origin(current) if current else "unpublished, " + OWN})')
    if current is None and live != committed(path) and now: return (False, f'HELD: newer version of {theirs}, but live holds an unpublished edit of {OWN}')
    return (True, f'wrote newer version of {theirs}')
def blob(sha):
    p = f"{STORE}/blobs/{(sha or '')[:2]}/{sha}"
    return open(p, 'rb').read() if sha and os.path.exists(p) else None
def bases(path, hlc=None, lost=None):
    """🪜️ The texts both sides may have started from: the one the replica recorded for this overwrite first, then the last commit."""
    found = []
    for l in open('.cache/f/conflicts/events.jsonl', encoding='utf8', errors='replace'):
        try: e = json.loads(l)
        except ValueError: continue
        if e.get('path') == path and (e.get('hlc') == hlc or e.get('local') == lost): found.append(blob(e.get('base')))
    r = subprocess.run(['git', 'show', f'{BASE}:{path}'], capture_output=True)
    return [b for b in found[::-1] + [r.stdout if r.returncode == 0 else None] if b is not None]
def merged(path, theirs, ours, hlc=None, lost=None, later=frozenset()):
    """🔀️ Both edits of their common text, merged by lines or else by words, or None when they conflict or the result does not parse.
    A version first published after our copy was written (`later`) cannot be what it started from: merging over it would read our stale lines as removals."""
    split = lambda b: b'\n'.join(t.replace(b'\n', b'\x02\x01') for t in re.findall(rb'[\w\x80-\xff]+|\s+|[^\w\s]', b)) + b'\n'
    join = lambda b: b.replace(b'\n', b'').replace(b'\x02\x01', b'\n')
    with tempfile.TemporaryDirectory() as d:
        for base in (b for b in bases(path, hlc, lost) if sha(b) not in later):
            for before, after in ((bytes, bytes), (split, join)):
                assert after(before(theirs)) == theirs
                for n, b in (('theirs', theirs), ('base', base), ('ours', ours)): open(f'{d}/{n}', 'wb').write(before(b))
                r = subprocess.run(['git', 'merge-file', '-p', f'{d}/theirs', f'{d}/base', f'{d}/ours'], capture_output=True)
                if r.returncode: continue
                both = after(r.stdout)
                if path.endswith('.rs'):
                    open(f'{d}/both.rs', 'wb').write(both)
                    if b'error' in subprocess.run([RUSTC, '--edition', '2021', '-Zparse-crate-root-only', f'{d}/both.rs'], capture_output=True).stderr: continue
                if path.endswith('.json'):
                    try: json.loads(both)
                    except ValueError: continue
                return both
while True:
    batch = []
    for d in sorted(set(os.listdir(LOST)) - done):
        meta = f'{LOST}/{d}/.lost.json'
        if not os.path.exists(meta): continue
        done.add(d); j = json.load(open(meta, encoding='utf8')); p = j['path']
        try: mine = open(f"{LOST}/{d}/{j['name']}", 'rb').read()
        except OSError: continue
        now = open(p, 'rb').read() if os.path.exists(p) else b''
        if now != mine: batch.append((meta, j, p, mine))
    known_to_fleet = histories({p for _, _, p, _ in batch if not p.endswith('Cargo.lock')}) if batch else {}
    for meta, j, p, mine in batch:
        now = open(p, 'rb').read() if os.path.exists(p) else b''
        stamp = time.strftime('%H:%M:%S')
        if now == mine: continue
        if p.endswith('Cargo.lock'): print(stamp, 'lockfile replaced by', j['origin'], p, flush=True); continue
        verdict = incoming(p, now, mine, known_to_fleet[p])
        write, message = None, None
        if verdict is not None:
            write, message = (mine if verdict[0] else None), verdict[1]
        elif sha(now) in known(p, os.path.getmtime(meta) * 1000 - 2000, j['hlc'], j['sha256']):
            write, message = mine, f"put back (old content from {j['origin']})"
        else:
            written = os.path.getmtime(f"{LOST}/{os.path.basename(os.path.dirname(meta))}/{j['name']}") * 1000
            publications = {e['sha256']: int(e['hlc'].split('-')[0]) for e in reversed(known_to_fleet[p]) if e['operation'] == 'put'}
            both = merged(p, now, mine, j['hlc'], j['sha256'], {digest for digest, at in publications.items() if at > written})
            if both is None: message = f"CONFLICT with new content from {j['origin']}"
            elif both == now: message = 'new content already has our edit'
            else: write, message = both, f"merged with new content from {j['origin']}"
        if DRY: message = 'DRY ' + message
        elif write is not None:
            os.makedirs(os.path.dirname(p) or '.', exist_ok=True); open(p, 'wb').write(write)
        print(stamp, message, p, meta if 'CONFLICT' in message or 'HELD' in message else '', flush=True)
    if DRY: break
    time.sleep(10)
