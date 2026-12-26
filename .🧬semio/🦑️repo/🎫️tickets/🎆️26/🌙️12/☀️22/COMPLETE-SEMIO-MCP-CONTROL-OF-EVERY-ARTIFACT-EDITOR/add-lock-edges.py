#!/usr/bin/env python3
"""🔩️ Adds what check-locks.py reports: each missing dependency line to the lock entry of its package, in cargo's order, and an entry for a workspace
package the lock does not know yet. No version changes and no registry packages: an edge needing one is listed and left out. A lock another machine
published after the local copy was written is taken from the fleet first. python3 add-lock-edges.py [--write]"""
import glob, hashlib, json, mmap, os, re, sys, time
here = os.path.dirname(os.path.abspath(__file__))
WRITE = '--write' in sys.argv
sys.argv = [sys.argv[0]]
check = {'__name__': 'check'}
exec(open(f'{here}/check-locks.py', encoding='utf8').read(), check)
exec(re.search(r'^def histories.*?(?=^def origin)', open(f'{here}/keep-edits.py', encoding='utf8').read(), re.M | re.S)[0])
MACHINE = json.load(open('.cache/f/machine.json')) if os.chdir(check['ROOT']) is None else None
STORE = MACHINE['storeRoot'] + '/v1'
ROOT, manifests = check['ROOT'], check['manifests']

def version(text): return tuple(int(x) for x in re.findall(r'\d+', text.split('+')[0].split('-')[0])[:3]) + (0, 0, 0)

def satisfies(have, requirement):
    if not isinstance(requirement, str) or requirement.strip() in ('', '*'): return True
    wanted = re.sub(r'^[\^=~ ]+', '', requirement.split(',')[0].strip().lstrip('>'))
    parts = [int(x) for x in re.findall(r'\d+', wanted)[:3]]
    keep = next((i + 1 for i, x in enumerate(parts) if x), len(parts))
    return version(have)[:keep] == tuple(parts[:keep]) and version(have)[:len(parts)] >= tuple(parts)

def order(dependency): name, _, rest = dependency.partition(' '); return (name, version(rest.split(' ')[0]) if rest else ())

def plan(lock):
    packages, missing, _, _ = check['examine'](lock)
    known = {}
    for package in packages: known.setdefault(package['name'], []).append(package)
    edges, added, refused = {}, {}, []
    def resolve(name, requirement, target, trail):
        """🧭️ The lock's spelling of a dependency, adding workspace packages it lacks; None when a registry package would be needed."""
        found = [p for p in known.get(name, []) if (target and not p['source']) or (not target and satisfies(p['version'], requirement))]
        if found:
            best = max(found, key=lambda p: version(p['version']))
            return name if len(known[name]) == 1 else f"{name} {best['version']}"
        if not target or target not in manifests or name in known: refused.append(f'{name} {requirement or ""}'.strip()); return None
        declared = manifests[target]['package'].get('version', '0.1.0')
        if not isinstance(declared, str): declared = manifests[check['workspace_of'](target)]['workspace'].get('package', {}).get('version', '0.1.0')
        entry = {'name': name, 'version': declared, 'source': False, 'deps': []}
        known[name] = [entry]; added[name] = entry
        for kind, dependency, needed, path, optional in check['declared'](target):
            if kind == 'dev' or optional or dependency in trail: continue
            spelled = resolve(dependency, needed, path, trail | {name})
            if spelled is None: del known[name], added[name]; return None
            entry['deps'] = sorted(set(entry['deps']) | {spelled}, key=order)
        return name
    for package, _, name, uses in missing:
        kind, requirement, target, _ = uses[0]
        spelled = resolve(name, requirement, target, {package['name']})
        if spelled: edges.setdefault((package['name'], package['version']), set()).add(spelled)
    return edges, added, refused

def apply(lock, edges, added):
    text = open(lock, encoding='utf8').read()
    head, *blocks = text.split('\n[[package]]\n')
    tail = ''
    end = re.search(r'\n(?=\[(?!\[package\]\])[\[a-z])', blocks[-1])
    if end: blocks[-1], tail = blocks[-1][:end.start()], blocks[-1][end.start():]
    final = text.endswith('\n')
    blocks = [b.rstrip('\n') for b in blocks]
    identity = lambda b: (re.search(r'^name = "([^"]+)"', b, re.M)[1], re.search(r'^version = "([^"]+)"', b, re.M)[1])
    for index, block in enumerate(blocks):
        name, number = identity(block)
        if (name, number) not in edges or re.search(r'^source = ', block, re.M): continue
        found = re.search(r'^dependencies = \[\n(.*?)^\]', block + '\n', re.M | re.S)
        have = re.findall(r'"([^"]+)"', found[1]) if found else []
        for new in sorted(edges[name, number], key=order):
            at = next((i for i, d in enumerate(have) if order(d) > order(new)), len(have)); have.insert(at, new)
        listed = 'dependencies = [\n' + ''.join(f' "{d}",\n' for d in have) + ']'
        blocks[index] = (block[:found.start()] + listed + block[found.end():].rstrip('\n')) if found else block + '\n' + listed
    for name, entry in sorted(added.items()):
        block = f'name = "{name}"\nversion = "{entry["version"]}"' + ('\ndependencies = [\n' + ''.join(f' "{d}",\n' for d in entry['deps']) + ']' if entry['deps'] else '')
        at = next((i for i, b in enumerate(blocks) if (identity(b)[0], version(identity(b)[1])) > (name, version(entry['version']))), len(blocks))
        blocks.insert(at, block)
    body = head + ''.join('\n[[package]]\n' + b + '\n' for b in blocks).rstrip('\n')
    open(lock, 'w', encoding='utf8').write(body + tail + ('\n' if final and not tail else ''))

locks = sorted(check['walk']('Cargo.lock'))
relative = {lock: os.path.relpath(lock, ROOT) for lock in locks}
fleet, taken = histories(set(relative.values())), []
for lock, path in relative.items():
    newest = fleet[path][-1] if fleet[path] else None
    if not newest or newest['operation'] != 'put' or newest['hlc'].split('-', 2)[2] == MACHINE['originId']: continue
    if newest['sha256'] == hashlib.sha256(open(lock, 'rb').read()).hexdigest() or int(newest['hlc'].split('-')[0]) <= os.path.getmtime(lock) * 1000: continue
    blob = f"{STORE}/blobs/{newest['sha256'][:2]}/{newest['sha256']}"
    if os.path.exists(blob):
        taken.append(path)
        if WRITE: open(lock, 'wb').write(open(blob, 'rb').read())
edges_total, added_total, changed, refused_all = 0, 0, [], {}
for lock, path in relative.items():
    edges, added, refused = plan(lock)
    for name in refused: refused_all.setdefault(name, []).append(path)
    if edges or added:
        changed.append(path); edges_total += sum(map(len, edges.values())); added_total += len(added)
        if WRITE: apply(lock, edges, added)
print(json.dumps({'written': WRITE, 'locks': len(locks), 'taken from the fleet first': taken, 'changed': len(changed), 'edges': edges_total, 'package entries': added_total,
                  'refused': {name: len(paths) for name, paths in refused_all.items()}}, ensure_ascii=False, indent=1))
json.dump({'changed': changed, 'refused': refused_all, 'taken': taken}, open('/private/tmp/claude-501/s/538182637839/scratchpad/lock-result.json', 'w'), ensure_ascii=False)
