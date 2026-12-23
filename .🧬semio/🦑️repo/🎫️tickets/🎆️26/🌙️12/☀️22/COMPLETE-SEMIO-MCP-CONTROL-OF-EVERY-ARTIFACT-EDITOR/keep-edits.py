#!/usr/bin/env python3
"""🛟️ Watches .cache/f/lost: when the replica replaced a local edit with content this path already had (last commit or an earlier version),
the edit is put back. Genuinely new content from another machine is merged with the edit when both fit together; otherwise it stays and is reported. python3 keep-edits.py [--since epoch]"""
import hashlib, json, os, re, subprocess, sys, tempfile, time
BASE = 'f7277870b18d'; os.chdir('/Users/ueli/Documents/semio'); LOST = '.cache/f/lost'
RUSTC = os.path.expanduser('~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc')
since = float(sys.argv[2]) if len(sys.argv) > 2 else time.time()
done = {d for d in os.listdir(LOST) if os.path.getmtime(f'{LOST}/{d}') < since}
sha = lambda b: hashlib.sha256(b).hexdigest()
def known(path, before_ms, hlc, lost):
    r = subprocess.run(['git', 'show', f'{BASE}:{path}'], capture_output=True); s = {sha(r.stdout)} if r.returncode == 0 else set()
    for l in open('.cache/f/conflicts/events.jsonl', encoding='utf8', errors='replace'):
        try: e = json.loads(l)
        except ValueError: continue
        if e.get('path') == path and e.get('atMs', 0) < before_ms and e.get('hlc') != hlc and e.get('local') != lost: s |= {e.get('sha256'), e.get('base')}
    return s
def blob(sha):
    p = f"/Volumes/semio-store/v1/blobs/{(sha or '')[:2]}/{sha}"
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
def merged(path, theirs, ours, hlc=None, lost=None):
    """🔀️ Both edits of their common text, merged by lines or else by words, or None when they conflict or the result does not parse."""
    split = lambda b: b'\n'.join(t.replace(b'\n', b'\x02\x01') for t in re.findall(rb'[\w\x80-\xff]+|\s+|[^\w\s]', b)) + b'\n'
    join = lambda b: b.replace(b'\n', b'').replace(b'\x02\x01', b'\n')
    with tempfile.TemporaryDirectory() as d:
        for base in bases(path, hlc, lost):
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
    for d in sorted(set(os.listdir(LOST)) - done):
        meta = f'{LOST}/{d}/.lost.json'
        if not os.path.exists(meta): continue
        done.add(d); j = json.load(open(meta, encoding='utf8')); p = j['path']; mine = open(f"{LOST}/{d}/{j['name']}", 'rb').read()
        now = open(p, 'rb').read() if os.path.exists(p) else b''
        stamp = time.strftime('%H:%M:%S')
        if now == mine: continue
        if p.endswith('Cargo.lock'): print(stamp, 'lockfile replaced by', j['origin'], p, flush=True); continue
        if sha(now) in known(p, os.path.getmtime(meta) * 1000 - 2000, j['hlc'], j['sha256']):
            open(p, 'wb').write(mine); print(stamp, 'put back (old content from', j['origin'] + ')', p, flush=True)
        else:
            both = merged(p, now, mine, j['hlc'], j['sha256'])
            if both is None: print(stamp, 'CONFLICT with new content from', j['origin'], p, meta, flush=True)
            elif both == now: print(stamp, 'new content already has our edit', p, flush=True)
            else: open(p, 'wb').write(both); print(stamp, 'merged with new content from', j['origin'], p, flush=True)
    time.sleep(10)
