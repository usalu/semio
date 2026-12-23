#!/usr/bin/env python3
"""🧊️ Keeps a frozen copy of the Rust sources under .cache/native-mcp/src, so that a build round is not disturbed by files that arrive meanwhile. Edits belong only into the shared tree.
python3 freeze.py            brings every changed file over; a file that refers to an absent module or crate keeps the newest version whose references exist
python3 freeze.py --status   lists the files that differ on purpose, without copying
freeze-hold.txt              optional: `<path>\\t<sha256>` per line, a version from the replica store to use instead of the live file"""
import ctypes, hashlib, json, os, re, runpy, subprocess, sys, time
ROOT = '/Users/ueli/Documents/semio'; TICKET = os.path.dirname(os.path.abspath(__file__)); OUT = f'{ROOT}/.cache/native-mcp/src'; INDEX = f'{ROOT}/.cache/native-mcp/src-index.json'
STORE = '/Volumes/semio-store/v1/blobs'; BASE = 'f7277870b18d'
TREES = ('🧰️framework', '✏️s', '🌎️hub', '.cargo', '.storybook', '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END'); FILES = ('Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', 'rustfmt.toml', 'package.json', 'nx.json', 'tsconfig.json', 'bunfig.toml', 'AGENTS.md', '📋️build-owners.json', '📋️project.json', '.gitignore', '.nxignore', '.mcp.json', 'bun.lock', '📜️script.ts', '🟦️.ts', '🔒️dependencies.json', '.🧬semio/🦑️repo/📋️config.toml')
SKIP = {'node_modules', 'target', '.cache', 'dist', '.nx', '__pycache__'}
clone = ctypes.CDLL(None, use_errno=True).clonefile
REFERENCE = {'.rs': re.compile(rb'(?m)^[ \t]*#\[path[ \t]*=[ \t]*"([^"]+)"\]|\binclude(?:_str|_bytes)?!\([ \t\n]*"([^"]+)"'), '.toml': re.compile(rb'\bpath[ \t]*=[ \t]*"([^"]+)"')}
MEMBER = re.compile('(?m)^[ \t]*"([^"\n*]+)",?[ \t]*$'.encode())
def read(path):
    try:
        with open(path, 'rb') as file: return file.read()
    except (FileNotFoundError, NotADirectoryError, IsADirectoryError): return None
def scan():
    found = {}
    def walk(folder):
        with os.scandir(f'{ROOT}/{folder}') as entries:
            for e in entries:
                p = f'{folder}/{e.name}'
                if e.is_symlink(): continue
                if e.is_dir():
                    if e.name not in SKIP: walk(p)
                elif not e.name.endswith(('.wasm', '.rlib', '.DS_Store')): s = e.stat(); found[p] = [s.st_mtime_ns, s.st_size, s.st_ino]
    for t in TREES: walk(t)
    for f in FILES:
        if os.path.exists(f'{ROOT}/{f}'): s = os.stat(f'{ROOT}/{f}'); found[f] = [s.st_mtime_ns, s.st_size, s.st_ino]
    return found
def put(path, data=None):
    target = f'{OUT}/{path}'; os.makedirs(os.path.dirname(target), exist_ok=True)
    try: os.unlink(target)
    except FileNotFoundError: pass
    if data is not None: open(target, 'wb').write(data)
    elif clone(f'{ROOT}/{path}'.encode(), target.encode(), 0): data = read(f'{ROOT}/{path}'); data is not None and open(target, 'wb').write(data)
    if os.path.exists(target): os.utime(target)
def absent(path, data):
    """🕳️ The files and crates `data` refers to that the frozen tree lacks; `#[path]` below an inline module is not resolved and therefore only counted when no folder of the way down has it."""
    kind = REFERENCE.get(os.path.splitext(path)[1]); missing = []
    if kind is None or data is None: return missing
    here = os.path.dirname(path)
    for m in kind.finditer(data):
        ref = next(g for g in m.groups() if g).decode('utf8', 'replace'); full = os.path.normpath(f'{here}/{ref}')
        if full.startswith(('..', '/')) or '$' in ref: continue
        if not os.path.exists(f'{OUT}/{full}') and not (path.endswith('.rs') and os.path.exists(os.path.normpath(f'{OUT}/{here}/x/{ref}'))): missing.append(full)
    if path == 'Cargo.toml': missing += [r for r in (m.decode() for m in MEMBER.findall(data)) if '/' in r and not os.path.exists(f'{OUT}/{r}/Cargo.toml')]
    return missing
def earlier(path):
    """🕰️ Older versions of the path, newest first: those of the replica's conflict log and store journals, then the last commit."""
    global past
    if past is None: past = runpy.run_path(f'{TICKET}/fetch-missing.py', run_name='fetch')['histories'](lambda p: p in wanted)
    for _, operation, digest, _ in reversed(past.get(path, [])):
        data = read(f'{STORE}/{digest[:2]}/{digest}') if digest and operation == 'put' else None
        if data is not None: yield data
    r = subprocess.run(['git', 'show', f'{BASE}:{path}'], cwd=ROOT, capture_output=True)
    if r.returncode == 0: yield r.stdout
os.makedirs(OUT, exist_ok=True); past = None; start = time.time()
state = json.loads(read(INDEX) or b'{"files": {}, "held": {}}'); files, held = state['files'], state['held']
if '--status' in sys.argv: print('\n'.join(f'{p}\t{why}' for p, why in held.items())); sys.exit()
now = scan(); holds = dict(l.rstrip('\n').split('\t')[:2] for l in open(f'{TICKET}/freeze-hold.txt', encoding='utf8') if '\t' in l) if os.path.exists(f'{TICKET}/freeze-hold.txt') else {}
changed = [p for p in now if files.get(p) != now[p] or p in held or not os.path.exists(f'{OUT}/{p}')]; gone = [p for p in files if p not in now]; overlaid = json.loads(read(f'{TICKET}/🗑️generated/shared/overlay.json') or b'{}'); changed = [p for p in changed if p not in overlaid]; gone = [p for p in gone if p not in overlaid]
subprocess.run([sys.executable, f'{TICKET}/as-of.py', '2026-12-22 14:55'], cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
late = json.loads(read(f'{TICKET}/🗑️generated/shared/as-of.json')); foreign = {p for p in changed if p in late and '🀄️wfc/' not in p and '🏗️fem/' not in p}
changed = [p for p in changed if p not in foreign]
for p in foreign: now[p] = None
print(len(foreign), 'later changes of other machines left out')
before = {p: read(f'{OUT}/{p}') for p in changed if p in files and p not in held and p.endswith(('.rs', '.toml'))}
for p in gone:
    try: os.unlink(f'{OUT}/{p}')
    except FileNotFoundError: pass
for p in changed: put(p)
held = {}
overlay = json.loads(read(f'{TICKET}/🗑️generated/shared/overlay.json') or b'{}')
for p, key in json.loads(read(f'{TICKET}/overlay-by-hand/paths.json') or b'{}').items():
    overlay[p] = key
    if key: open(f'{TICKET}/🗑️generated/shared/overlay/{key}', 'wb').write(read(f'{TICKET}/overlay-by-hand/{key}'))
for p, key in overlay.items():
    if key is None:
        try: os.unlink(f'{OUT}/{p}')
        except FileNotFoundError: pass
    else:
        data = read(f'{TICKET}/🗑️generated/shared/overlay/{key}')
        if data != read(f'{OUT}/{p}'): put(p, data); changed.append(p)
        now.setdefault(p, [0, 0, 0])
for p, digest in holds.items(): put(p, read(f'{STORE}/{digest[:2]}/{digest}')); held[p] = f'held by hand at {digest[:12]}'
fresh = set(changed); check = [p for p in now if p.endswith(('.rs', '.toml')) and p not in held and (gone or p in fresh)] if gone or changed else []
lacking = {}
for p in check:
    m = absent(p, read(f'{OUT}/{p}'))
    if m: lacking[p] = m
wanted = set(lacking)
for p, m in lacking.items():
    test = '/🧪️tests/' in p
    for data in ([before[p]] if before.get(p) else []) + (list(earlier(p)) if not test else []):
        if data != read(f'{ROOT}/{p}') and not absent(p, data): put(p, data); held[p] = 'older version, lacks ' + ', '.join(m[:3]); break
    else: held[p] = 'UNRESOLVED, lacks ' + ', '.join(m[:3])
for p in overlay: now[p] = None
json.dump({'files': now, 'held': held}, open(INDEX + '.n', 'w', encoding='utf8'), ensure_ascii=False); os.replace(INDEX + '.n', INDEX)
for kind in ('aggregate', 'aggregate-without-bim'):
    os.makedirs(f'{OUT}/{kind}', exist_ok=True)
    for name in ('Cargo.toml', 'Cargo.lock', 'lib.rs'):
        data = (read(f'{TICKET}/🗑️generated/G/{kind}/{name}') or b'').replace(f'"{ROOT}/'.encode(), f'"{OUT}/'.encode())
        if data != read(f'{OUT}/{kind}/{name}') and not (name == 'Cargo.lock' and os.path.exists(f'{OUT}/{kind}/{name}')): open(f'{OUT}/{kind}/{name}', 'wb').write(data)
if not os.path.lexists(f'{OUT}/node_modules'): os.symlink(f'{ROOT}/node_modules', f'{OUT}/node_modules')
bun = sorted(__import__('glob').glob(os.path.expanduser('~/Library/Caches/semio/runtimes/bun/90987a3a*/bun')))[0]
subprocess.run([bun, f'{TICKET}/styling-tokens.ts'], cwd=OUT, check=True, stdout=subprocess.DEVNULL)
print(f'{len(changed)} brought over, {len(gone)} removed, {len(held)} held, {time.time() - start:.0f} s')
for p, why in held.items():
    if '/🧪️tests/' not in p: print(f'  {p}: {why}')
