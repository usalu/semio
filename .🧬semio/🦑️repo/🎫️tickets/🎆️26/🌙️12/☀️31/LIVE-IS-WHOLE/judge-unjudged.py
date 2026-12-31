"""🔬️ Judges the locks relock.py left out, without changing it or its state: a clone of its skeleton tree with empty stand-ins for the
.rs files Cargo discovers targets by, and one index that is the union of the hub's two. Cargo only ever runs `metadata --locked --offline`.
Usage, from the checkout root: python3 -I judge-unjudged.py <prepare|missing|judge|stage> <work folder> [log of relock.py | stage folder]"""
import glob, hashlib, json, os, shutil, subprocess, sys, time

sys.dont_write_bytecode = True
ROOT = os.getcwd()
RELOCK = glob.glob(os.path.join(ROOT, '.*', '*repo', '*tickets', '*26', '*12', '*27', 'FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS', 'relock'))[0]
sys.path.insert(0, RELOCK)
import lockfix, relock

SHARED = os.path.expanduser('~/.local/share/semio')
command, WORK = sys.argv[1], os.path.realpath(sys.argv[2])
STATE, HOMES, FOUND = os.path.join(WORK, 'state'), os.path.join(WORK, 'homes'), os.path.join(WORK, 'found.json')
SOURCES = {'store': os.path.join(ROOT, '.cache/b/r/m/cargo/home'), 'user': os.path.expanduser('~/.cargo')}
CUT = {'✏️s/🔌️plugins/🔊️acoustic': {('serde', '1.0.228'): ('serde_derive',)},
       '✏️s/🔌️plugins/🧱️block/🗿️artifacts/◻️2d': {('semio-s-plugin-block-exchange', '0.1.0'): ('semio-framework-job', 'semio-framework-replication-mutation', 'semio-framework-value', 'semio-s-plugin-block-hubs')}}
clone = lambda a, b: subprocess.run(['cp', '-c', '-R', a, b], check=True)
text = lambda path: open(path, encoding='utf8').read()


def live_lock(workspace):
    return text(os.path.join(ROOT, relock.lock_path(workspace)))


def entry(data):
    """🗃️ {version: record} of one sparse-index cache file, and its header."""
    parts = data[5:].split(b'\0')
    return data[:5] + parts[0] + b'\0', {parts[i]: parts[i + 1] for i in range(1, len(parts) - 1, 2)}


def union():
    """🤝️ One CARGO_HOME with every entry of both indexes; versions of a name that both know are joined."""
    home = os.path.join(HOMES, 'union')
    target = os.path.join(home, 'registry', 'index')
    os.makedirs(os.path.dirname(target))
    clone(os.path.join(SOURCES['store'], 'registry', 'index'), target)
    other = os.path.join(SOURCES['user'], 'registry', 'index')
    for folder, _, files in os.walk(other):
        for name in files:
            source = os.path.join(folder, name)
            there = os.path.join(target, os.path.relpath(source, other))
            if not os.path.exists(there):
                os.makedirs(os.path.dirname(there), exist_ok=True)
                clone(source, there)
            elif '.cache' in folder:
                head, have = entry(open(there, 'rb').read())
                more = entry(open(source, 'rb').read())[1]
                if set(more) - set(have):
                    have = {**more, **have}
                    open(there, 'wb').write(head + b''.join(v + b'\0' + r + b'\0' for v, r in have.items()))


def stand_ins(tree):
    """🎭️ An empty file for every .rs that Cargo could take a target from."""
    count = 0
    for folder, _, files in os.walk(tree):
        if 'Cargo.toml' not in files:
            continue
        live = os.path.join(ROOT, os.path.relpath(folder, tree))
        found = [p for pattern in ('src/lib.rs', 'src/main.rs', 'src/bin/*.rs', 'src/bin/*/main.rs', 'tests/*.rs', 'tests/*/main.rs', 'examples/*.rs', 'examples/*/main.rs', 'benches/*.rs', 'benches/*/main.rs', 'build.rs')
                 for p in glob.glob(os.path.join(glob.escape(live), pattern))]
        for path in found:
            there = os.path.join(tree, os.path.relpath(path, ROOT))
            os.makedirs(os.path.dirname(there), exist_ok=True)
            if not os.path.exists(there):
                open(there, 'w').close()
                count += 1
    return count


def opened():
    toml = relock.Toml()
    return toml, relock.Kept(ROOT, STATE, toml)


def cut(workspace, lock):
    """✂️ The two corrections relock.py's rules cannot make: dependency lines of switched-off features, found by reading."""
    head, *parts = lock.split('[[package]]\n')
    for i, part in enumerate(parts):
        gone = CUT[workspace].get((lockfix.field(part, 'name'), lockfix.field(part, 'version')), ())
        for name in gone:
            part = part.replace(f' "{name}",\n', '')
        parts[i] = part
    return '[[package]]\n'.join([head, *parts])


def prepare():
    os.makedirs(STATE)
    for name in ('index.json', 'tree'):
        clone(os.path.join(SHARED, 'relock', name), os.path.join(STATE, name))
    toml, kept = opened()
    changed, moved = kept.refresh()
    kept.save()
    print('renewed', len(changed), 'manifests,', len(moved), 'locks')
    print('stand-ins', stand_ins(kept.tree))
    for label, source in SOURCES.items():
        os.makedirs(os.path.join(HOMES, label, 'registry'))
        clone(os.path.join(source, 'registry', 'index'), os.path.join(HOMES, label, 'registry', 'index'))
    union()
    toml.close()


def left_out():
    return json.loads(text(sys.argv[3]).strip().split('\n')[-1])['left_out']


def needed(tree, folder, before):
    """🛒️ Outside packages Cargo must find: every locked one, and every name a reachable package of ours depends on."""
    manifest = tree.load(os.path.join(folder, 'Cargo.toml'))
    inside = lockfix.members(folder, manifest) | ({folder} if 'package' in manifest else set())
    todo, seen, names, absent = sorted(inside), set(), set(), []
    while todo:
        current = todo.pop()
        if current in seen:
            continue
        seen.add(current)
        if not os.path.isfile(os.path.join(current, 'Cargo.toml')):
            absent.append(os.path.relpath(current, tree.root))
            continue
        for dependency, dev, _, path, _, _ in tree.table(current)[2]:
            if dev and current not in inside:
                continue
            if path:
                todo.append(path)
            else:
                names.add(dependency)
    locked = {(lockfix.field(b, 'name'), lockfix.field(b, 'version')) for b in lockfix.blocks(before)[1] if lockfix.external(b)}
    return locked, names - {n for n, _ in locked}, absent


def versions(label, name):
    lower = name.lower()
    where = ['1', lower] if len(lower) == 1 else ['2', lower] if len(lower) == 2 else ['3', lower[0], lower] if len(lower) == 3 else [lower[:2], lower[2:4], lower]
    for path in glob.glob(os.path.join(HOMES, label, 'registry', 'index', '*', '.cache', *where)):
        return {v.decode() for v in entry(open(path, 'rb').read())[1]}
    return None


def missing():
    toml, kept = opened()
    tree = lockfix.Tree(kept.tree, toml)
    found = {}
    for workspace in left_out():
        locked, new, absent = needed(tree, os.path.normpath(os.path.join(kept.tree, workspace)), live_lock(workspace))
        row = {}
        for label in ('store', 'user', 'union'):
            row[label] = sorted([f'{n} {v}' for n, v in locked if v not in (versions(label, n) or ())] + [f'{n} (unlocked)' for n in new if versions(label, n) is None])
        row['not locked yet'] = sorted(new)
        row['absent manifests'] = absent
        found[workspace] = row
        print(workspace, {k: (len(v), v[:8]) for k, v in row.items() if v})
    json.dump(found, open(os.path.join(WORK, 'missing.json'), 'w'), ensure_ascii=False, indent=1)
    toml.close()


def judge():
    toml, kept = opened()
    tree = lockfix.Tree(kept.tree, toml)
    cargo = relock.Cargo(ROOT, STATE, kept.tree, None)
    found = json.load(open(FOUND)) if os.path.isfile(FOUND) else {}
    for workspace in left_out():
        if workspace in found:
            continue
        folder = os.path.normpath(os.path.join(kept.tree, workspace))
        before = live_lock(workspace)
        lock = os.path.join(kept.tree, relock.lock_path(workspace))
        focus = kept.data['pending'].get(workspace, ())
        line, full, problems = tree.propose(folder, before, focus)
        wide = tree.propose(folder, before, focus, True)
        options = [('one line', line)] if line not in (None, before) else []
        if full not in (before, line):
            options.append(('full proposal', full))
        if not wide[2] and wide[1] not in [before, *(p for _, p in options)]:
            options.append(('wide proposal', wide[1]))
        options = options or [('live lock', before)]
        if workspace in CUT:
            options.append(('without switched-off dependencies', cut(workspace, options[-1][1])))
        tried = []
        for kind, proposal in options:
            open(lock, 'w', encoding='utf8').write(proposal)
            started = time.time()
            verdict, detail = cargo.judge(workspace, os.path.join(HOMES, 'union'))
            tried.append([kind, verdict, detail, round(time.time() - started)])
            if verdict == 'fits':
                break
        open(lock, 'w', encoding='utf8').write(before)
        open(os.path.join(WORK, hashlib.sha256(workspace.encode()).hexdigest()[:16] + '.lock'), 'w', encoding='utf8').write(proposal)
        found[workspace] = {'base': hashlib.sha256(before.encode()).hexdigest(), 'tried': tried, 'problems': problems, 'chosen': kind, 'proposal': hashlib.sha256(workspace.encode()).hexdigest()[:16] + '.lock'}
        json.dump(found, open(FOUND, 'w'), ensure_ascii=False, indent=1)
        print(workspace, tried, problems[:3], flush=True)
    toml.close()


def outside(lock):
    return sorted(tuple(lockfix.field(b, k) for k in ('name', 'version', 'source', 'checksum')) for b in lockfix.blocks(lock)[1] if lockfix.external(b))


def stage():
    out = os.path.realpath(sys.argv[3])
    os.makedirs(out)
    bases, verdicts = {}, {}
    for workspace, row in sorted(json.load(open(FOUND)).items()):
        before, after = live_lock(workspace), text(os.path.join(WORK, row['proposal']))
        why = ('live lock moved' if hashlib.sha256(before.encode()).hexdigest() != row['base'] else 'nothing to change' if before == after
               else 'outside packages would change' if outside(before) != outside(after) else 'Cargo refuses' if row['tried'][-1][1] == 'outdated' else None)
        print('left out' if why else 'staged', why or row['tried'][-1][1], workspace)
        if why:
            continue
        sha = hashlib.sha256(before.encode()).hexdigest()
        bases[relock.lock_path(workspace)] = sha
        verdicts[relock.lock_path(workspace)] = {'fits': 'fits', 'outdated': 'refused', '?': 'unjudged'}[row['tried'][-1][1]]
        relock.write(os.path.join(out, 'tree', relock.lock_path(workspace)), after.encode())
        relock.write(os.path.join(out, 'base', sha), before.encode())
    relock.write(os.path.join(out, 'verdicts.json'), json.dumps(verdicts, ensure_ascii=False, indent=2).encode())
    relock.write(os.path.join(out, 'stage.json'), json.dumps({'version': 1, 'id': os.path.basename(out), 'lane': 'agent', 'title': f'CHECK ONLY: {len(bases)} Cargo.lock proposals for locks relock.py left out', 'after': [], 'bases': bases, 'deletes': []}, ensure_ascii=False, indent=2).encode())
    print(len(bases), 'files')


{'prepare': prepare, 'missing': missing, 'judge': judge, 'stage': stage}[command]()
