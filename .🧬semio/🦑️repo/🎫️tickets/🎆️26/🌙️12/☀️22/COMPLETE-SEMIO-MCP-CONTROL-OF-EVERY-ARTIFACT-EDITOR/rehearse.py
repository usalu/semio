"""🎭️ Rehearses the copy steps of set 2 on a scratch clone of the build copy, in several orders, without a build.

python3 rehearse.py — every script is run with the clone in place of `.cache/native-mcp/src`; reports what each step changed, files two
steps touch, orders that fail or end differently, changed Rust files that do not parse, missing `#[path]`/`include_str!` targets,
undeclared crate dependencies and new names nothing defines."""
import functools, hashlib, os, re, shutil, subprocess, sys

print = functools.partial(print, flush=True)

ticket = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(ticket, *[os.pardir] * 7))
copy, base = os.path.join(root, '.cache/native-mcp/src'), os.path.join(root, '.cache/native-mcp/rehearsal')
clone = os.path.join(base, 'src')
rustc = os.path.expanduser('~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc')
folders = ['🧰️framework', '✏️s/🔌️plugins/🗄️stdio/📇️registry']

STEPS = {
    'sync': ['sync-mcp.py'],
    'guard': ['runtime-guard/apply.py', 'copy'],
    'lifetime': ['runtime-lifetime/apply.py', 'copy'],
    'refusal': ['runtime-refusal/apply.py', 'copy'],
    'escrow': ['runtime-escrow/apply.py', 'copy'],
    'batch4': ['runtime-batch4/apply.py', 'copy'],
    'pin': ['pin-copy.py', clone],
    'folds': ['load-units-run.py'],
    'head': ['head-apply.py'],
    'storage': ['storage-apply.py'],
    'records': ['records-apply.py'],
    'load': ['load-loop-apply.py'],
    'handle': ['job-handle.py', clone],
    'targets': ['targets/apply.py', 'copy'],
    'address': ['action-address/apply.py'],
    'tree': ['tree-walk/apply.py'],
    'bytes': ['byte-payloads/apply.py'],
    'lines': ['history-lines-apply.py', clone],
}
ORDER = list(STEPS)


def reset(written=None):
    if written is None:
        shutil.rmtree(base, ignore_errors=True)
        os.makedirs(clone)
        for folder in folders:
            os.makedirs(os.path.dirname(os.path.join(clone, folder)), exist_ok=True)
            subprocess.run(['cp', '-cR', os.path.join(copy, folder), os.path.join(clone, folder)], check=True)
        for entry in os.listdir(copy):
            if os.path.isfile(os.path.join(copy, entry)):
                subprocess.run(['cp', '-c', os.path.join(copy, entry), os.path.join(clone, entry)], check=True)
        return
    for path in written:
        source, target = os.path.join(copy, path), os.path.join(clone, path)
        if os.path.exists(source):
            shutil.copy2(source, target)
        elif os.path.exists(target):
            os.remove(target)


def state():
    found = {}
    for folder in folders:
        for directory, names, files in os.walk(os.path.join(clone, folder)):
            names[:] = [name for name in names if name not in ('node_modules', 'target', '.cache', '.git')]
            for name in files:
                path = os.path.join(directory, name)
                if not os.path.islink(path):
                    stat = os.stat(path)
                    found[os.path.relpath(path, clone)] = (stat.st_mtime_ns, stat.st_size)
    return found


def digest(path):
    with open(os.path.join(clone, path), 'rb') as handle:
        return hashlib.sha256(handle.read()).hexdigest()


def run(step):
    script, *arguments = STEPS[step]
    path = os.path.join(ticket, script)
    if not os.path.exists(path):
        return 'missing script'
    code = ("import sys,runpy\nsource=open(%r,encoding='utf-8').read().replace('.cache/native-mcp/src','.cache/native-mcp/rehearsal/src')\n"
            "sys.argv=[%r]+%r\nsys.path.insert(0,%r)\nexec(compile(source,%r,'exec'),{'__name__':'__main__','__file__':%r})\n") % (path, path, arguments, os.path.dirname(path), path, path)
    done = subprocess.run([sys.executable, '-c', code], cwd=root, capture_output=True, text=True, env=dict(os.environ, INTEGRATION_SOURCE=os.path.join(root, '.cache/native-mcp/integration-src'), PYTHONPATH=os.path.join(ticket, 'frozen-source')) if '--freeze' in sys.argv else None)
    return None if done.returncode == 0 else (done.stderr or done.stdout).strip().splitlines()[-1][:400]


def rehearse(order, written=None):
    reset(written)
    changed, failed, before = {}, {}, state()
    for step in order:
        error = run(step)
        after = state()
        changed[step] = sorted(path for path, value in after.items() if before.get(path) != value)
        before = after
        if error:
            failed[step] = error
    return changed, failed, {path: digest(path) for paths in changed.values() for path in paths}


def parses(path):
    scratch = os.path.join(base, 'parse.rs')
    shutil.copyfile(os.path.join(clone, path), scratch)
    done = subprocess.run([rustc, '--edition', '2021', '-Zparse-crate-root-only', '--crate-type', 'lib', scratch], capture_output=True, text=True)
    return None if done.returncode == 0 else done.stderr.splitlines()[0][:300]


def manifests():
    found = []
    for directory, names, files in os.walk(os.path.join(clone, '🧰️framework')):
        names[:] = [name for name in names if name not in ('node_modules', 'target', '.cache')]
        if 'Cargo.toml' in files:
            text = open(os.path.join(directory, 'Cargo.toml'), encoding='utf-8').read()
            library = re.search(r'^\[lib\][^\[]*?^path\s*=\s*"([^"]+)"', text, re.M | re.S)
            source = os.path.dirname(os.path.normpath(os.path.join(directory, library.group(1)))) if library else directory
            found.append((source, text))
    return sorted(found, key=lambda entry: -len(entry[0]))


def added_lines(path):
    original = os.path.join(copy, path)
    old = set(open(original, encoding='utf-8').read().splitlines()) if os.path.exists(original) else set()
    return [line for line in open(os.path.join(clone, path), encoding='utf-8').read().splitlines() if line not in old and not line.lstrip().startswith('//')]


def names_and_files(paths):
    problems, words = [], set()
    sources = {}
    for directory, names, files in os.walk(os.path.join(copy, '🧰️framework')):
        names[:] = [name for name in names if name not in ('node_modules', 'target', '.cache')]
        for name in files:
            if name.endswith('.rs'):
                words.update(re.findall(r'[A-Za-z_]\w+', open(os.path.join(directory, name), encoding='utf-8', errors='replace').read()))
    defined = set()
    for directory, names, files in os.walk(os.path.join(clone, '🧰️framework')):
        names[:] = [name for name in names if name not in ('node_modules', 'target', '.cache')]
        for name in files:
            if name.endswith('.rs'):
                text = open(os.path.join(directory, name), encoding='utf-8', errors='replace').read()
                defined.update(re.findall(r'\b(?:fn|struct|enum|trait|type|const|static|mod|union)\s+([A-Za-z_]\w*)', text))
                defined.update(re.findall(r'^\s*(?:pub(?:\([^)]*\))?\s+)?([a-z_]\w*)\s*:', text, re.M))
                defined.update(re.findall(r'^\s*([A-Z]\w*)\s*[,({=]', text, re.M))
    crates = manifests()
    for path in paths:
        if not path.endswith('.rs'):
            continue
        full = os.path.join(clone, path)
        text = open(full, encoding='utf-8').read()
        original = os.path.join(copy, path)
        before = open(original, encoding='utf-8').read() if os.path.exists(original) else ''
        for target in re.findall(r'(?:#\[path\s*=\s*|include_str!\(|include_bytes!\()"([^"]+)"', text):
            resolved = os.path.normpath(os.path.join(os.path.dirname(full), target))
            if not resolved.startswith(os.path.join(clone, '🧰️framework') + os.sep):
                resolved = os.path.join(copy, os.path.relpath(resolved, clone))
            if target not in before and not os.path.exists(resolved):
                problems.append('%s: missing file %s' % (path, target))
        added = added_lines(path)
        owner = next((manifest for source, manifest in crates if full.startswith(source + os.sep)), None)
        for crate in sorted({name for line in added for name in re.findall(r'\b(semio_[a-z0-9_]+)::', line)}):
            if owner is not None and crate + '::' not in before and crate.replace('_', '-') not in owner and crate not in owner and not re.search(r'^name = "%s"' % crate.replace('_', '-'), owner, re.M):
                problems.append('%s: crate %s is not declared by its Cargo.toml' % (path, crate))
        for line in added:
            for name in re.findall(r'(?:\.|::)([A-Za-z_]\w+)\s*[(<{:,;)]', line.split('"')[0]):
                if name not in words and name not in defined:
                    problems.append('%s: new name %s is defined nowhere: %s' % (path, name, line.strip()[:160]))
    return sorted(set(problems))


def report(title, order, written=None):
    changed, failed, digests = rehearse(order, written)
    print('## %s: %s' % (title, ' -> '.join(order)))
    for step in order:
        print('  %-9s %s' % (step, 'FAILED ' + failed[step] if step in failed else '%d files' % len(changed[step])))
    return changed, failed, digests


ORDER = next((argument[8:].split(',') for argument in sys.argv if argument.startswith('--order=')), ORDER)
changed, failed, digests = report('planned order', ORDER)
touched = {}
for step, paths in changed.items():
    for path in paths:
        touched.setdefault(path, []).append(step)
print('## files two steps touch')
for path, steps in sorted(touched.items()):
    if len(steps) > 1:
        print('  %s  %s' % ('+'.join(steps), path))
print('## parse, files, dependencies, names')
for path in sorted(touched):
    if path.endswith('.rs') and os.path.exists(os.path.join(clone, path)):
        error = parses(path)
        if error:
            print('  %s: %s' % (path, error))
for problem in names_and_files(sorted(touched)):
    print('  ' + problem)
for title, order in () if '--quick' in sys.argv else (('reversed', ORDER[::-1]), ('sync last', ORDER[1:] + ORDER[:1])):
    _, _, other = report(title, order, sorted(set(digests)))
    for path in sorted(set(digests) | set(other)):
        if digests.get(path) != other.get(path):
            print('  differs from the planned order: %s' % path)
shutil.rmtree(base, ignore_errors=True)
