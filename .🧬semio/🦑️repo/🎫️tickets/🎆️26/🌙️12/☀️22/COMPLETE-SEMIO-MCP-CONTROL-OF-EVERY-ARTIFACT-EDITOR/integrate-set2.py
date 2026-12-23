"""🧩️ The one integration turn of set 2: saves the build copy, applies every step, checks all touched packages, and then takes
commands while it keeps the build slot.

Runs inside a held native-cargo.sh turn (integrate-set2.sh). Commands are files `🗑️generated/integration/commands/*.cmd`, taken in name
order, one line each: `check` | `apply <step> …` | `redo <step>` | `drop <step>` | `take <path> …` (live file into the copy) |
`run <shell command>` | `quit`. Everything is written to `🗑️generated/integration/log.txt`; the errors of the last check, by owner,
to `🗑️generated/integration/<owner>.txt`."""
import glob, hashlib, json, os, re, shutil, subprocess, sys, time

ticket = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(ticket, *[os.pardir] * 7))
copy = os.path.join(root, '.cache/native-mcp/src')
base = os.path.join(root, '.cache/native-mcp/integration')
original, shadow, backups = os.path.join(base, 'original'), os.path.join(base, 'shadow'), os.path.join(base, 'backup')
out = os.path.join(ticket, '🗑️generated/integration')
commands = os.path.join(out, 'commands')
frozen = os.path.join(root, '.cache/native-mcp/integration-src')
FROZEN = dict(os.environ, INTEGRATION_SOURCE=frozen, PYTHONPATH=os.path.join(ticket, 'frozen-source'))
folders = ['🧰️framework', '🌎️hub', '✏️s/🔌️plugins/🗄️stdio/📇️registry']
M = '🧰️framework/🛍️products/💻️os/🔨️modules/'

UI = M + '🌉️mcp/🖥️ui/🧪️tests/'
DEFERRED = [UI + '🧫️fixtures/⏳️deferred-call/🔣️.json', UI + '⏳️deferred-call.test.ts']
TAKE = 'import os,shutil,sys\nfor p in %r:\n os.makedirs(os.path.dirname(os.path.join(%r,p)),exist_ok=True); shutil.copyfile(os.path.join(%r,p),os.path.join(%r,p))\n'


def script(*parts):
    return [sys.executable, os.path.join(ticket, parts[0]), *parts[1:]]


STEPS = {
    'sync': ('reliability', [script('sync-mcp.py')]),
    'guard': ('runtime', [script('runtime-guard/apply.py', 'copy')]),
    'lifetime': ('runtime', [script('runtime-lifetime/apply.py', 'copy')]),
    'refusal': ('runtime', [script('runtime-refusal/apply.py', 'copy')]),
    'escrow': ('runtime', [script('runtime-escrow/apply.py', 'copy')]),
    'batch4': ('runtime', [script('runtime-batch4/apply.py', 'copy')]),
    'pin': ('jobs', [script('pin-copy.py', copy)]),
    'folds': ('store', [script('load-units-run.py')]),
    'head': ('store', [script('head-apply.py')]),
    'storage': ('perf', [script('storage-apply.py')]),
    'records': ('perf', [script('records-apply.py')]),
    'load': ('perf', [script('load-loop-apply.py')]),
    'handle': ('jobs', [script('job-handle.py', copy), [sys.executable, '-c', TAKE % (DEFERRED, copy, root, copy)]]),
    'targets': ('gateway', [script('targets/apply.py', 'copy')]),
    'address': ('gateway', [script('action-address/apply.py')]),
    'tree': ('gateway', [script('tree-walk/apply.py')]),
    'bytes': ('gateway', [script('byte-payloads/apply.py')]),
    'lines': ('store', [script('history-lines-apply.py')]),
    'bump': ('perf', [script('apply-channel-bump.py')]),
}
PATHS = [('🏪️store', 'store'), ('📡️spr', 'store'), ('🌿️vcs', 'store'), ('👷️job', 'jobs'), ('🌉️mcp/🏠️workspace/📨️plugin-artifact-channel', 'runtime'), ('🔌️plugin/🖥️host', 'runtime'),
         ('🌉️mcp/🎥️view', 'gateway'), ('🌉️mcp/🧬️schema', 'gateway'), ('🌉️mcp/🗿️artifact', 'gateway'), ('🌱️value', 'gateway'), ('📇️head-schedule', 'perf'), ('🌉️mcp', 'reliability'), ('🔌️plugin', 'perf')]
ALWAYS = ['semio-os-mcp', 'semio-plugin', 'semio-os-history', 'semio-os-store-sync-tests-2', 'semio-os-store-engine', 'semio-os-store-codec-factory', 'semio-plugin-tests-16', 'semio-plugin-document-media', 'semio-os-mcp-plugin-runtime', 'semio-plugin-host', 'semio-os-mcp-routing', 'semio-plugin-reactor-turn', 'semio-os-store-durable-group', 'semio-os-store-tests-01', 'semio-os-store-tests-02', 'semio-os-store-tests-03', 'semio-os-store-tests-04', 'semio-os-store-tests-05', 'semio-os-store-tests-08', 'semio-os-mcp-tools-gateway', 'semio-framework-kernel', 'semio-framework-kernel-json', 'semio-framework-value-intrinsic', 'semio-plugin-guest-contract', 'semio-plugin-host-poll-events', 'semio-plugin-actor-input', 'semio-renderer-wgpu-program-bridge', 'semio-plugin-interaction', 'semio-plugin-window-kits', 'semio-plugin-instance-render', 'semio-s-artifact-stdio-contract-editing-artifact-tree-view', 'semio-os-mcp-schema']
touched_by = {}


def log(text):
    line = '[%s] %s' % (time.strftime('%H:%M:%S'), text)
    print(line, flush=True)
    with open(os.path.join(out, 'log.txt'), 'a', encoding='utf-8') as handle:
        handle.write(line + '\n')


def clone(source, target):
    os.makedirs(target)
    for folder in folders:
        os.makedirs(os.path.dirname(os.path.join(target, folder)), exist_ok=True)
        subprocess.run(['cp', '-cR', os.path.join(source, folder), os.path.join(target, folder)], check=True)
    for entry in os.listdir(source):
        if os.path.isfile(os.path.join(source, entry)):
            subprocess.run(['cp', '-c', os.path.join(source, entry), os.path.join(target, entry)], check=True)


def state():
    found = {}
    for folder in folders:
        for directory, names, files in os.walk(os.path.join(copy, folder)):
            names[:] = [name for name in names if name not in ('node_modules', 'target', '.cache', '.git')]
            for name in files:
                path = os.path.join(directory, name)
                if not os.path.islink(path):
                    stat = os.stat(path)
                    found[os.path.relpath(path, copy)] = (stat.st_mtime_ns, stat.st_size)
    for name in os.listdir(copy):
        path = os.path.join(copy, name)
        if os.path.isfile(path):
            stat = os.stat(path)
            found[name] = (stat.st_mtime_ns, stat.st_size)
    return found


def digest(path):
    if not os.path.exists(path):
        return None
    with open(path, 'rb') as handle:
        return hashlib.sha256(handle.read()).hexdigest()


def place(source, target):
    if os.path.exists(source):
        os.makedirs(os.path.dirname(target), exist_ok=True)
        shutil.copyfile(source, target)
    elif os.path.exists(target):
        os.remove(target)


def remember(step, before):
    after = state()
    changed = sorted(path for path in set(before) | set(after) if before.get(path) != after.get(path) and digest(os.path.join(copy, path)) != digest(os.path.join(shadow, path)))
    folder = os.path.join(backups, step)
    record = os.path.join(folder, 'record.json')
    known = json.load(open(record, encoding='utf-8')) if os.path.exists(record) else {}
    for path in changed:
        if path not in known and os.path.exists(os.path.join(shadow, path)):
            place(os.path.join(shadow, path), os.path.join(folder, 'files', path))
        known[path] = digest(os.path.join(copy, path))
        place(os.path.join(copy, path), os.path.join(shadow, path))
        touched_by[path] = step
    os.makedirs(folder, exist_ok=True)
    json.dump(known, open(record, 'w', encoding='utf-8'), ensure_ascii=False)
    return changed


def apply(step):
    before = state()
    failed = None
    for command in STEPS[step][1]:
        done = subprocess.run(command, cwd=root, capture_output=True, text=True, env=dict(os.environ) if step == 'bump' else FROZEN)
        if done.returncode:
            failed = (done.stderr or done.stdout).strip()[-1500:]
            break
    changed = remember(step, before)
    log('step %s: %s' % (step, 'FAILED: ' + failed if failed else '%d files' % len(changed)))
    if failed:
        with open(os.path.join(out, '%s.txt' % STEPS[step][0]), 'a', encoding='utf-8') as handle:
            handle.write('the apply step `%s` failed:\n%s\n' % (step, failed))
    return not failed


def drop(step):
    folder = os.path.join(backups, step)
    record = os.path.join(folder, 'record.json')
    if not os.path.exists(record):
        return log('drop %s: nothing recorded' % step)
    later = []
    for path, after in json.load(open(record, encoding='utf-8')).items():
        if digest(os.path.join(copy, path)) != after:
            later.append(path)
            continue
        place(os.path.join(folder, 'files', path), os.path.join(copy, path))
        place(os.path.join(copy, path), os.path.join(shadow, path))
    shutil.rmtree(folder)
    log('drop %s: restored%s' % (step, '; changed again since, left as they are: ' + ' '.join(later) if later else ''))


def package(path):
    directory = os.path.dirname(os.path.join(copy, path))
    while directory.startswith(copy + os.sep):
        manifest = os.path.join(directory, '📦️packages/🦀️rust/Cargo.toml')
        if os.path.exists(manifest):
            found = re.search(r'^name = "([^"]+)"', open(manifest, encoding='utf-8').read(), re.M)
            return found.group(1) if found else None
        directory = os.path.dirname(directory)


def packages():
    names = set(ALWAYS)
    for path in touched_by:
        if path.endswith(('.rs', 'Cargo.toml', '.wit')):
            name = package(path)
            if name:
                names.add(name)
    for manifest in glob.glob(os.path.join(copy, M, '🌉️mcp', '**', 'Cargo.toml'), recursive=True):
        found = re.search(r'^name = "(semio-os-mcp[^"]*)"', open(manifest, encoding='utf-8').read(), re.M)
        if found:
            names.add(found.group(1))
    return sorted(names)


def owner(path):
    if path in touched_by and touched_by[path] not in ('sync', 'bump'):
        return STEPS[touched_by[path]][0]
    return next((name for part, name in PATHS if part in path), 'reliability')


def cargo(arguments, name):
    target = os.path.join(out, name)
    with open(target, 'w', encoding='utf-8') as handle:
        done = subprocess.run(['sh', os.path.join(ticket, 'native-cargo.sh'), *arguments], cwd=root, stdout=handle, stderr=subprocess.STDOUT, env=dict(os.environ, NATIVE_FIRST='1'))
    return done.returncode, open(target, encoding='utf-8', errors='replace').read()


def check():
    names = packages()
    for stale in ('runtime', 'jobs', 'store', 'perf', 'gateway', 'reliability'):
        if os.path.exists(os.path.join(out, stale + '.txt')):
            os.remove(os.path.join(out, stale + '.txt'))
    log('check of %d packages: %s' % (len(names), ' '.join(names)))
    started = time.time()
    arguments = ['check', '--offline', '--keep-going', '--tests', '--message-format=short']
    for name in names:
        arguments += ['-p', name]
    code, text = cargo(arguments, 'check.log')
    errors = {}
    for line in text.splitlines():
        if re.match(r'^error', line) or re.search(r':\d+:\d+: error', line):
            path = line.split(':', 1)[0]
            errors.setdefault(owner(path) if '/' in path else 'reliability', []).append(line)
    for name, lines in errors.items():
        with open(os.path.join(out, name + '.txt'), 'w', encoding='utf-8') as handle:
            handle.write('\n'.join(dict.fromkeys(lines)) + '\n')
    drift()
    log('check: exit %d after %d s; %s' % (code, time.time() - started, ', '.join('%s %d' % (name, len(set(lines))) for name, lines in sorted(errors.items())) or 'no errors'))
    return code == 0


def drift():
    """🌊️ The frozen files whose live file changed since it was taken: reported, never taken by itself."""
    changed = []
    for directory, _, files in os.walk(frozen):
        for name in files:
            path = os.path.relpath(os.path.join(directory, name), frozen)
            if name != 'sha256.txt' and digest(os.path.join(frozen, path)) != digest(os.path.join(root, path)):
                changed.append(path)
    log('live changed since freezing (%d): %s' % (len(changed), ' '.join(sorted(changed)) or 'nothing'))


def command(line):
    verb, _, rest = line.strip().partition(' ')
    if verb == 'check':
        check()
    elif verb == 'apply':
        for step in rest.split():
            apply(step)
    elif verb == 'redo':
        drop(rest)
        apply(rest)
    elif verb == 'drop':
        drop(rest)
    elif verb == 'take':
        for path in rest.split():
            place(os.path.join(root, path), os.path.join(frozen, path))
            log('take %s into the frozen source (%s)' % (path, digest(os.path.join(frozen, path))))
    elif verb == 'drift':
        drift()
    elif verb == 'run':
        before = time.time()
        with open(os.path.join(out, 'run.log'), 'a', encoding='utf-8') as handle:
            handle.write('\n$ %s\n' % rest)
            handle.flush()
            done = subprocess.run(rest, shell=True, cwd=root, stdout=handle, stderr=subprocess.STDOUT, env=dict(os.environ, NATIVE_FIRST='1'))
        log('run exit %d after %d s: %s' % (done.returncode, time.time() - before, rest[:200]))
    elif verb != 'quit':
        log('unknown command: %s' % line)


def main():
    os.makedirs(commands, exist_ok=True)
    if os.path.exists(base):
        sys.exit('error: %s exists; the copy was saved by an earlier turn, remove it only after set 2 is taken' % base)
    log('saving the copy')
    clone(copy, original)
    clone(copy, shadow)
    log('saved; applying')
    for step in STEPS:
        apply(step)
    check()
    log('waiting for commands in %s' % commands)
    while True:
        waiting = sorted(glob.glob(os.path.join(glob.escape(commands), '*.cmd')))
        if not waiting:
            time.sleep(3)
            continue
        line = open(waiting[0], encoding='utf-8').read().strip()
        os.rename(waiting[0], waiting[0] + '.done')
        log('command: %s' % line[:300])
        if line == 'quit':
            return
        try:
            command(line)
        except Exception as error:
            log('command failed: %r' % error)
        log('done: %s' % line[:80])


main()
