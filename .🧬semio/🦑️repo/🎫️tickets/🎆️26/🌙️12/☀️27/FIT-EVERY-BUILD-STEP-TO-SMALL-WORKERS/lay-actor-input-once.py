"""✂️ Lays the stage `actor-input-is-decoded-once-stage` on live's present text: source edits from `lean-actor-input-stage` (refused when live moved) and the two dependency lists in every tracked lock file that names the crates. usage, from the checkout root: lay-actor-input-once.py <list of lock files, one per line>"""
import hashlib, json, os, re, shutil, sys
S = os.path.expanduser('~/.local/share/semio/'); OLD = S + 'lean-actor-input-stage/'; NEW = S + 'actor-input-is-decoded-once-stage/'
old = json.load(open(OLD + 'stage.json')); sha = lambda p: hashlib.sha256(open(p, 'rb').read()).hexdigest()
bases = {}; shutil.rmtree(NEW + 'tree', ignore_errors=True)
for path, base in old['bases'].items():
    if path.endswith('Cargo.lock'): continue
    if sha(path) != base: sys.exit('live moved: ' + path)
    bases[path] = base
    if path in old['deletes']: continue
    os.makedirs(os.path.dirname(NEW + 'tree/' + path), exist_ok=True); shutil.copyfile(OLD + 'tree/' + path, NEW + 'tree/' + path)
CHANGES = {'semio-plugin-actor-input-wire': (set(), {'semio-framework-actor', 'semio-framework-pack-json-output-receiving'}), 'semio-plugin-actor-input-decoder': ({'semio-framework-actor', 'semio-framework-job-native-decode', 'semio-framework-value'}, set())}
count = 0
for path in open(sys.argv[1]).read().split('\n'):
    if not path or not os.path.exists(path): continue
    text = open(path, encoding='utf-8', newline='').read(); blocks = text.split('[[package]]')
    names = {m[1] for b in blocks if (m := re.match(r'\nname = "([^"]+)"', b))}
    for name, (add, gone) in CHANGES.items():
        at = [i for i, b in enumerate(blocks) if b.startswith(f'\nname = "{name}"\n')]
        if not at: continue
        if len(at) != 1 or not add <= names: sys.exit(f'unexpected {name} in {path}')
        m = re.search(r'dependencies = \[\n(.*?)\]', blocks[at[0]], re.S); have = re.findall(r'"([^"]+)"', m[1])
        if not gone <= set(have): sys.exit(f'already different: {name} in {path}')
        rows = ''.join(f' "{d}",\n' for d in sorted((set(have) | add) - gone))
        blocks[at[0]] = blocks[at[0]][:m.start(1)] + rows + blocks[at[0]][m.end(1):]
    after = '[[package]]'.join(blocks)
    if after == text: continue
    bases[path] = hashlib.sha256(text.encode()).hexdigest(); count += 1
    os.makedirs(os.path.dirname(NEW + 'tree/' + path), exist_ok=True); open(NEW + 'tree/' + path, 'w', encoding='utf-8', newline='').write(after)
MAIN = ('Cargo.lock', '✏️s/Cargo.lock', '🌎️hub/Cargo.lock', '🧰️framework/Cargo.lock'); LIMIT = 24 << 20
def seal(name, paths, deletes, after, title):
    root = S + name + '/'
    if root != NEW: shutil.rmtree(root + 'tree', ignore_errors=True)
    for path in paths:
        if root != NEW and path not in deletes: os.makedirs(os.path.dirname(root + 'tree/' + path), exist_ok=True); os.replace(NEW + 'tree/' + path, root + 'tree/' + path)
    os.makedirs(root, exist_ok=True); json.dump({'version': 1, 'id': name, 'lane': 'agent', 'title': title, 'bases': {p: bases[p] for p in paths}, 'deletes': deletes, 'after': after}, open(root + 'stage.json', 'w'), ensure_ascii=False, indent=1)
    print(name, len(paths), 'files', sum(os.path.getsize(root + 'tree/' + p) for p in paths if p not in deletes) >> 20, 'MiB')
locks = [p for p in bases if p.endswith('Cargo.lock') and p not in MAIN]; batches = [[]]; size = 0
for path in locks:
    n = os.path.getsize(NEW + 'tree/' + path)
    if size + n > LIMIT: batches.append([]); size = 0
    batches[-1].append(path); size += n
for i, batch in enumerate(batches, 1): seal(f'actor-input-is-decoded-once-locks-{i}-stage', batch, [], ['actor-input-is-decoded-once-stage'], f'Lock files after the actor input crates, part {i} of {len(batches)}')
seal('actor-input-is-decoded-once-stage', [p for p in bases if p not in locks], old['deletes'], [], 'Actor input: one crate instantiates the typed JSON receiver')
