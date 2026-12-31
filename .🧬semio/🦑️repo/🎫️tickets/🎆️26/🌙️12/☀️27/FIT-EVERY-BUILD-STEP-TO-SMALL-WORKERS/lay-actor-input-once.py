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
def seal(name, paths, deletes, title):
    json.dump({'version': 1, 'id': name, 'lane': 'agent', 'title': title, 'bases': {p: bases[p] for p in paths}, 'deletes': deletes}, open(NEW + 'stage.json', 'w'), ensure_ascii=False, indent=1)
    print(name, len(paths), 'files,', count, 'locks,', sum(os.path.getsize(NEW + 'tree/' + p) for p in paths if p not in deletes) >> 20, 'MiB')
seal('actor-input-is-decoded-once-stage', list(bases), old['deletes'], 'Actor input: one crate instantiates the typed JSON receiver, with its lock files')
