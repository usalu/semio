#!/usr/bin/env python3
"""🔒️ Brings the outdated Cargo.lock files of all workspaces in line with the manifests and hands over a stage; the live tree is only read.
Run `python3 -I relock.py --language=en|de`. Exit codes: 0 stage made or nothing to do, 3 some locks left out, 1 error or cancelled, 4 already running.
A manifest younger than --quiet-seconds is not used: the locks that depend on it wait. A workspace whose member list became shorter only goes into the removes stage.
A kept list knows nothing about what was outdated before it was built, so the first run without --manifest judges every lock, as --all does,
and so does every later one until such a sweep has finished. A lock stays pending until the live one is judged to fit, or another machine renewed it and no change is proposed (`done`).
What Cargo has proven lands: a manifest that moves during a run does not take its locks out of the stage; they are only judged again (`again`)
if the proposal made from the new manifest differs. Every verdict is remembered with its inputs, so nothing is judged twice (--all judges anew).
Cargo judges the one-line change first, then the full proposal, then the one with newly switched-on optional dependencies, each only when the one before is refused, with the index of the first --registry that knows every package."""
import argparse, concurrent.futures, hashlib, json, os, platform, queue, re, shutil, signal, subprocess, sys, threading, time

sys.path.insert(0, os.path.dirname(os.path.realpath(__file__)))
import lockfix

MISSING = re.compile(r'no matching package named `([^`]+)`|failed to select a version for (?:the requirement )?`([^`]+)`')

PAIR, MERGED = {'semio-ui-retained-tree-canvas-content', 'semio-ui-retained-tree-paint-content'}, 'semio-ui-retained-tree-content'
SKIPPED = ('node_modules', 'target')
SIGNATURE = ('dependencies', 'build-dependencies', 'dev-dependencies', 'target', 'features', 'workspace', 'patch', 'replace')
VERSION = 2
TEXT = {
    'en': {'list': 'reading the kept list', 'discover': 'looking for manifests (the first time also those git does not know yet; minutes)', 'renew': 'renewed {0} manifests and locks', 'clone': 'cloning the index of {0}', 'select': '{0} locks to judge', 'propose': 'proposing {0} locks', 'judge': 'judged {0}/{1} {2} {3}', 'proof': 'proof: the root lock fits and an old lock is refused', 'verify': 'reading the live bases again', 'write': 'writing stage {0}', 'none': 'nothing to do', 'waiting': '{0} locks already wait in an existing stage', 'shorter': '{0} goes to the removes stage, its member list lost: {1}', 'again': 'manifests moved during the run; {0} to judge again next time: {1}'},
    'de': {'list': 'lese die gemerkte Liste', 'discover': 'suche Manifeste (beim ersten Mal auch die git noch unbekannten; Minuten)', 'renew': '{0} Manifeste und Locks erneuert', 'clone': 'klone den Index von {0}', 'select': '{0} Locks zu beurteilen', 'propose': 'schlage {0} Locks vor', 'judge': 'beurteilt {0}/{1} {2} {3}', 'proof': 'Selbstprobe: das Wurzel-Lock passt und ein altes Lock wird abgelehnt', 'verify': 'lese die Live-Stände erneut', 'write': 'schreibe Stage {0}', 'none': 'nichts zu tun', 'waiting': '{0} Locks warten schon in einer vorhandenen Stage', 'shorter': '{0} kommt in die Entfern-Stage, der Mitgliederliste fehlen: {1}', 'again': 'Manifeste haben sich während des Laufs geändert; {0} beim nächsten Mal erneut zu beurteilen: {1}'},
}


class Failure(Exception):
    """💥️ Ends the run with exit code 1 and no stage."""


class Cancelled(BaseException):
    """🛑️ SIGINT or SIGTERM."""


digest = lambda data: hashlib.sha256(data).hexdigest()


def read(path):
    with open(path, 'rb') as file:
        return file.read()


def write(path, data):
    """💾️ Atomic replace."""
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path + '.part', 'wb') as file:
        file.write(data)
    os.replace(path + '.part', path)


def stamp(path):
    try:
        status = os.stat(path)
    except OSError:
        return None
    return [status.st_size, status.st_mtime_ns]


def manifest_path(folder):
    return 'Cargo.toml' if folder in ('', '.') else folder + '/Cargo.toml'


def lock_path(workspace):
    return 'Cargo.lock' if workspace == '.' else workspace + '/Cargo.lock'


def relative(path, root):
    return os.path.relpath(path, root).replace(os.sep, '/')


def wanted(path):
    return os.path.basename(path) in ('Cargo.toml', 'Cargo.lock') and not any(part.startswith('.') or part in SKIPPED for part in path.split('/'))


class Toml:
    """🥟️ TOML through bun, one long-lived process, parsed tables cached per path."""

    def __init__(self):
        home = os.path.expanduser('~')
        cached = os.path.join(home, 'Library/Caches/semio/runtimes/bun')
        runtimes = sorted((os.path.join(cached, d, 'bun') for d in (os.listdir(cached) if os.path.isdir(cached) else [])), key=lambda p: stamp(p) or [0, 0], reverse=True)
        found = [*runtimes, shutil.which('bun'), os.path.join(home, '.local/bin/bun')]
        bun = next((p for p in found if p and os.path.isfile(p)), None)
        if not bun:
            raise Failure('bun not found')
        program = 'for await(const p of console){try{console.log(JSON.stringify(Bun.TOML.parse(await Bun.file(p).text())))}catch(e){console.log(JSON.stringify({__error:String(e)}))}}'
        self.process = subprocess.Popen([bun, '-e', program], stdin=subprocess.PIPE, stdout=subprocess.PIPE, start_new_session=True)
        self.cache = {}

    def prime(self, paths):
        """🚰️ Parses many files in one go; one round trip per file is slow on a loaded machine."""
        paths = [p for p in paths if p not in self.cache]
        if not paths:
            return
        feeder = threading.Thread(target=lambda: (self.process.stdin.write(''.join(p + '\n' for p in paths).encode()), self.process.stdin.flush()), daemon=True)
        feeder.start()
        for path in paths:
            line = self.process.stdout.readline()
            if not line:
                raise Failure('the TOML reader stopped')
            self.cache[path] = json.loads(line)
        feeder.join()

    def __call__(self, path):
        self.prime([path])
        table = self.cache[path]
        if '__error' in table:
            raise ValueError(f'{path}: {table["__error"]}')
        return table

    def close(self):
        self.process.stdin.close()
        self.process.wait()


class Kept:
    """🗂️ The kept list `index.json` and the skeleton tree that mirrors it byte for byte.
    Vanished files are noticed by stat. New ones: tracked by `git ls-files`; named by a changed manifest (members, path dependencies);
    or under a watched folder (every folder above a known manifest) whose mtime changed. Without `.git` the tree is walked."""

    def __init__(self, root, state, toml):
        self.root, self.toml = root, toml
        self.index_path, self.tree = os.path.join(state, 'index.json'), os.path.join(state, 'tree')
        self.first = True
        self.data = {'version': VERSION, 'root': root, 'manifests': {}, 'locks': {}, 'folders': {}, 'pending': {}, 'staged': {}, 'shorter': {}, 'dirty': [], 'swept': False}
        if os.path.isfile(self.index_path) and os.path.isdir(self.tree):
            data = json.loads(read(self.index_path))
            if data.get('version') == VERSION and data.get('root') == root:
                self.data, self.first = data, False
        self.baseline = self.first
        if self.first and os.path.isdir(self.tree):
            shutil.rmtree(self.tree)
        os.makedirs(self.tree, exist_ok=True)
        for workspace in self.data['dirty']:
            if workspace in self.data['locks']:
                self.data['locks'][workspace]['s'] = None

    def save(self):
        write(self.index_path, json.dumps(self.data, ensure_ascii=False, separators=(',', ':')).encode())

    def git(self, *extra):
        result = subprocess.run(['git', '-C', self.root, 'ls-files', '-z', *extra, '--', '*Cargo.toml', '*Cargo.lock'], stdout=subprocess.PIPE, env={**os.environ, 'GIT_OPTIONAL_LOCKS': '0'}, start_new_session=True)
        if result.returncode:
            raise Failure('git ls-files failed')
        return [p for p in result.stdout.decode().split('\0') if p]

    def walk(self, folder):
        """🚶️ Manifests and locks below a folder; every folder passed becomes watched."""
        found = []
        for current, folders, files in os.walk(os.path.join(self.root, folder)):
            folders[:] = [f for f in folders if not f.startswith('.') and f not in SKIPPED]
            name = relative(current, self.root)
            self.data['folders'][name] = [os.stat(current).st_mtime_ns, sorted(folders)]
            found += [f if name == '.' else f'{name}/{f}' for f in files if f in ('Cargo.toml', 'Cargo.lock')]
        return found

    def watch(self):
        found = []
        for folder, (seen, children) in list(self.data['folders'].items()):
            path = os.path.join(self.root, folder)
            try:
                now = os.stat(path).st_mtime_ns
                if now == seen:
                    continue
                entries = list(os.scandir(path))
            except OSError:
                del self.data['folders'][folder]
                continue
            folders = sorted(e.name for e in entries if e.is_dir(follow_symlinks=False) and not e.name.startswith('.') and e.name not in SKIPPED)
            self.data['folders'][folder] = [now, folders]
            prefix = '' if folder == '.' else folder + '/'
            found += [prefix + e.name for e in entries if e.name in ('Cargo.toml', 'Cargo.lock')]
            for child in set(folders) - set(children):
                found += self.walk(prefix + child)
        return found

    def listing(self):
        if not os.path.exists(os.path.join(self.root, '.git')):
            return self.walk('.')
        tracked = self.git() + self.watch()
        return tracked + self.git('--others', '--exclude-standard') if self.first else tracked

    def cover(self):
        """🔭️ Starts watching the folders above every known manifest."""
        folders = self.data['folders']
        for path in self.data['manifests']:
            folder = os.path.dirname(path)
            while True:
                name = folder or '.'
                if name in folders:
                    break
                try:
                    full = os.path.join(self.root, name)
                    now = os.stat(full).st_mtime_ns
                    folders[name] = [now, sorted(e.name for e in os.scandir(full) if e.is_dir(follow_symlinks=False) and not e.name.startswith('.') and e.name not in SKIPPED)]
                except OSError:
                    pass
                if not folder:
                    break
                folder = os.path.dirname(folder)

    def record(self, path, data):
        """🧾️ What the list keeps about one manifest, and the folders it names."""
        folder = os.path.dirname(os.path.join(self.tree, path))
        table = self.toml(os.path.join(self.tree, path))
        package, workspace = table.get('package', {}), table.get('workspace')
        signature = {k: table[k] for k in SIGNATURE if k in table}
        signature['package'] = [package.get('name'), package.get('version'), package.get('workspace')]
        scopes = [table, *table.get('target', {}).values()]
        values = [v for s in scopes for k in lockfix.SECTIONS for v in s.get(k, {}).values() if isinstance(v, dict)]
        named = [v['path'] for v in [*values, *(workspace or {}).get('dependencies', {}).values()] if isinstance(v, dict) and 'path' in v]
        refs = {os.path.normpath(os.path.join(folder, p)) for p in named} | lockfix.members(folder, table)
        shared = digest(json.dumps([workspace.get('dependencies'), workspace.get('package')], sort_keys=True, default=str).encode()) if workspace is not None else None
        return {
            'name': package.get('name'),
            'sig': digest(json.dumps(signature, sort_keys=True, default=str).encode()),
            'ws': workspace is not None,
            'members': sorted(relative(m, self.tree) for m in lockfix.members(folder, table)) if workspace is not None else None,
            'shared': shared,
            'inherit': bool(package) and (any(v.get('workspace') for v in values) or isinstance(package.get('version'), dict)),
            'home': relative(os.path.normpath(os.path.join(folder, package['workspace'])), self.tree) if package.get('workspace') else None,
        }, [relative(r, self.tree) for r in refs if r == self.tree or r.startswith(self.tree + os.sep)]

    def refresh(self):
        """♻️ Renews list and skeleton where size, mtime or sha changed. Returns {path: (old record, new record)} of manifests and the locks whose bytes changed."""
        manifests, locks = self.data['manifests'], self.data['locks']
        queue = [p for p in self.listing() if wanted(p)]
        queue += [*manifests, *map(lock_path, locks), *(lock_path(os.path.dirname(m) or '.') for m in manifests)]
        seen, changed, moved, fresh = set(), {}, set(), []
        while queue or fresh:
            while queue:
                path = queue.pop()
                if path in seen or not wanted(path):
                    continue
                seen.add(path)
                is_lock = path.endswith('Cargo.lock')
                key = (os.path.dirname(path) or '.') if is_lock else path
                store = locks if is_lock else manifests
                old = store.get(key)
                live = os.path.join(self.root, path)
                now = stamp(live)
                copy = os.path.join(self.tree, path)
                if now is None:
                    if old:
                        del store[key]
                        if os.path.isfile(copy):
                            os.remove(copy)
                        if not is_lock:
                            changed[path] = (old, None)
                    continue
                if old and old['s'] == now:
                    continue
                data = read(live)
                sha = digest(data)
                self.toml.cache.pop(copy, None)
                write(copy, data)
                if old and old['sha'] == sha and old['s'] is not None:
                    old['s'] = now
                    continue
                if is_lock:
                    store[key] = {'s': now, 'sha': sha, 'own': sorted({n for n, _ in lockfix.own(data.decode())})}
                    if not old or old['sha'] != sha:
                        moved.add(key)
                    if manifest_path(key) not in manifests:
                        queue.append(manifest_path(key))
                else:
                    fresh.append((path, old, now, sha))
            batch, fresh = fresh, []
            self.toml.prime([os.path.join(self.tree, p) for p, *_ in batch])
            for path, old, now, sha in batch:
                try:
                    record, refs = self.record(path, None)
                except ValueError as error:
                    record, refs = {'name': old and old['name'], 'sig': sha, 'ws': bool(old and old['ws']), 'shared': None, 'inherit': False, 'home': None, 'members': old and old.get('members'), 'broken': str(error)[:200]}, []
                manifests[path] = {'s': now, 'sha': sha, **record}
                self.shortened(os.path.dirname(path) or '.', old, record)
                if not old or old['sig'] != record['sig']:
                    changed[path] = (old, manifests[path])
                for folder in refs:
                    name = '' if folder == '.' else folder
                    if manifest_path(name) not in manifests:
                        queue += [manifest_path(name), lock_path(folder)]
                queue.append(lock_path(os.path.dirname(path) or '.'))
        for workspace in [w for w in locks if manifest_path(w) not in manifests]:
            del locks[workspace]
        self.data['dirty'] = []
        self.cover()
        self.first = False
        return changed, moved

    def shortened(self, workspace, old, new):
        """🩳️ Remembers the members a workspace has lost since the kept list, until they return or its lock is judged to fit."""
        if new.get('broken'):
            return
        before = set((old or {}).get('members') or []) | set(self.data['shorter'].get(workspace, []))
        missing = sorted(before - set(new.get('members') or []))
        if missing:
            self.data['shorter'][workspace] = missing
        else:
            self.data['shorter'].pop(workspace, None)

    def home(self, path):
        record = self.data['manifests'][path]
        if record['home'] is not None:
            return record['home']
        folder = os.path.dirname(path)
        while True:
            if self.data['manifests'].get(manifest_path(folder), {}).get('ws'):
                return folder or '.'
            if not folder:
                return None
            folder = os.path.dirname(folder)

    def workspaces(self):
        """🗃️ The locks Cargo reads: beside a `[workspace]`, or beside a package that no workspace above it lists."""
        manifests, found = self.data['manifests'], set()
        for workspace in self.data['locks']:
            path = manifest_path('' if workspace == '.' else workspace)
            home = None if manifests[path]['ws'] else self.home(path)
            if home is None or workspace not in (manifests.get(manifest_path('' if home == '.' else home), {}).get('members') or []):
                found.add(workspace)
        return found

    def affected(self, changed):
        """🎯️ Workspaces whose lock may be outdated by these manifest changes."""
        names, own = set(), set()
        for path, (old, new) in changed.items():
            names |= {r['name'] for r in (old, new) if r and r['name']}
            folder = os.path.dirname(path) or '.'
            if (old and old['ws']) or (new and new['ws']):
                own.add(folder)
                if (old and old['shared']) != (new and new['shared']) or old is new:
                    names |= {r['name'] for p, r in self.data['manifests'].items() if r['inherit'] and r['name'] and self.home(p) == folder}
            if new and not old:
                own.add(self.home(path))
        return {w for w in self.workspaces() if w in own or names.intersection(self.data['locks'][w]['own'])}


class Cargo:
    """⚖️ Cargo's verdict over the skeleton: `metadata --locked --offline` compares the lock and then stops only at a missing package file."""

    def __init__(self, root, state, tree, cargo):
        self.tree, self.homes, self.running, self.guard, self.stopped = tree, [], set(), threading.Lock(), False
        toolchain = None
        for name in ('rust-toolchain.toml', 'rust-toolchain'):
            path = os.path.join(root, name)
            if os.path.isfile(path):
                match = re.search(r'channel\s*=\s*"([^"]+)"', read(path).decode())
                toolchain = match and match[1]
        toolchains = os.path.join(os.path.expanduser('~'), '.rustup/toolchains')
        machine = {'arm64': 'aarch64', 'AMD64': 'x86_64'}.get(platform.machine(), platform.machine())
        installed = sorted(d for d in os.listdir(toolchains) if d.startswith((toolchain or 'stable') + '-' + machine)) if os.path.isdir(toolchains) else []
        suffix = '.exe' if os.name == 'nt' else ''
        binaries = os.path.join(toolchains, installed[0], 'bin') if installed else None
        self.cargo = cargo or (os.path.join(binaries, 'cargo' + suffix) if binaries else shutil.which('cargo'))
        self.rustc = os.path.join(binaries, 'rustc' + suffix) if binaries else shutil.which('rustc')
        if not self.cargo or not self.rustc:
            raise Failure('cargo or rustc not found')

    def verdict(self, workspace):
        """(fits | outdated | ?, detail, registry); the next registry is asked only when the index of one lacks a package."""
        lacking = []
        for label, homes in self.homes:
            home = homes.get()
            try:
                verdict, detail = self.judge(workspace, home)
            finally:
                homes.put(home)
            missing = verdict == '?' and MISSING.search(detail)
            if not missing:
                return verdict, detail, label
            lacking.append(f'{missing[1] or missing[2]} ({label})')
        return '?', 'missing in every index: ' + ', '.join(lacking), None

    def judge(self, workspace, home):
        environment = {'HOME': home, 'CARGO_HOME': home, 'PATH': os.pathsep.join(['/usr/bin', '/bin']), 'RUSTC': self.rustc}
        if os.name == 'nt':
            environment.update({k: os.environ[k] for k in ('SystemRoot', 'PATH', 'USERPROFILE') if k in os.environ})
        command = [*(['nice'] if shutil.which('nice') else []), self.cargo, 'metadata', '--locked', '--offline', '--format-version', '1', '--manifest-path', manifest_path('' if workspace == '.' else workspace)]
        with self.guard:
            if self.stopped:
                return '?', 'cancelled'
            process = subprocess.Popen(command, cwd=self.tree, env=environment, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, start_new_session=True)
            self.running.add(process)
        error = process.communicate()[1].decode(errors='replace')
        with self.guard:
            self.running.discard(process)
        if 'cannot update the lock file' in error or 'needs to be updated' in error:
            return 'outdated', ''
        if process.returncode == 0 or re.search(r'^error: failed to download `', error, re.M):
            return 'fits', ''
        return '?', ' | '.join(x.strip() for x in error.split('\n') if x.strip() and not x.startswith('warning') and 'Blocking waiting' not in x)[:260]

    def stop(self):
        with self.guard:
            self.stopped = True
            for process in self.running:
                try:
                    os.killpg(process.pid, signal.SIGKILL) if hasattr(os, 'killpg') else process.kill()
                except OSError:
                    pass


def counterexample(changes):
    """🧨️ A lock Cargo must refuse. `--locked` accepts a lock that only has something too many, so the old form counts only where
    the change adds something; otherwise a needed dependency line is taken out of the proposal."""
    edges = lambda text: {(lockfix.field(b, 'name'), r) for b in lockfix.blocks(text)[1] for r in lockfix.rows(b)}
    for workspace, (before, after) in sorted(changes.items()):
        if edges(after) - edges(before):
            return workspace, before, 'the old lock'
    for workspace, (before, after) in sorted(changes.items()):
        line = re.search(r'^ "[^"]+",\n', after, re.M)
        if line:
            return workspace, after[:line.start()] + after[line.end():], 'a lock without a needed line'
    workspace, (before, _) = sorted(changes.items())[0]
    return workspace, before, 'the old lock'


def single(state):
    """🚧️ Holds the lock file for the life of the process; None if another run holds it."""
    handle = open(os.path.join(state, 'lock'), 'a+')
    try:
        if os.name == 'nt':
            import msvcrt
            msvcrt.locking(handle.fileno(), msvcrt.LK_NBLCK, 1)
        else:
            import fcntl
            fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError:
        return None
    return handle


class Memory:
    """🧠️ One verdict per workspace in `proven/`, good while the live lock, every manifest read and the indexes are what they were; beside it the proven lock."""

    def __init__(self, state, signature):
        self.folder, self.signature, self.written = os.path.join(state, 'proven'), signature, []

    def path(self, workspace, kind):
        return os.path.join(self.folder, digest(workspace.encode())[:16] + kind)

    def get(self, workspace, base, manifests):
        try:
            entry = json.loads(read(self.path(workspace, '.json')))
            if entry['signature'] != self.signature or entry['base'] != base or any(manifests.get(p, {}).get('sha') != sha for p, sha in entry['inputs'].items()):
                return None
            if entry['reason'] is None:
                entry['after'] = read(self.path(workspace, '.lock')).decode()
            return entry
        except (OSError, ValueError, KeyError):
            return None

    def put(self, workspace, base, inputs, reason, after=None):
        if after is not None:
            write(self.path(workspace, '.lock'), after.encode())
        write(self.path(workspace, '.json'), json.dumps({'workspace': workspace, 'signature': self.signature, 'base': base, 'inputs': inputs, 'reason': reason}, ensure_ascii=False).encode())
        self.written.append(workspace)

    def forget(self):
        for workspace in self.written:
            if os.path.isfile(self.path(workspace, '.json')):
                os.remove(self.path(workspace, '.json'))


class Run:
    def __init__(self, options):
        self.options, self.root, self.state = options, os.path.realpath(options.root), os.path.realpath(options.state)
        self.seconds, self.clock, self.left, self.started = {}, time.monotonic(), {}, time.time()
        self.report = {'judged': 0, 'fits': 0, 'outdated': 0, 'unknown': 0, 'done': 0, 'registries': {}, 'left_out': self.left, 'stages': [], 'waiting': 0, 'remembered': 0, 'again': [], 'shorter': {}, 'seconds': self.seconds}

    def say(self, key, *values):
        print(TEXT[self.options.language][key].format(*values), flush=True)

    def phase(self, name):
        now = time.monotonic()
        self.seconds[name] = round(now - self.clock, 2)
        self.clock = now

    def space(self):
        if shutil.disk_usage(self.state).free < self.options.min_free * 1e9:
            raise Failure(f'less than {self.options.min_free} GB free')

    def registries(self):
        """📚️ [(label, homes)] with a clone of each index, which alone decides a verdict; renewed only when the source index changed.
        One CARGO_HOME per job, all linked to that clone: jobs that share a home wait for each other's package cache lock."""
        homes, marks = [], []
        defaults = [os.path.join(self.root, '.cache/b/r/m/cargo/home'), os.path.expanduser('~/.cargo')]
        for number, source in enumerate(self.options.registry or defaults):
            index = os.path.join(os.path.realpath(source), 'registry', 'index')
            if not os.path.isdir(index):
                continue
            seen = hashlib.sha256()
            for folder, folders, files in os.walk(index):
                folders.sort()
                for name in sorted(files):
                    seen.update(f'{folder}/{name} {stamp(os.path.join(folder, name))}\n'.encode())
            label = relative(os.path.realpath(source), self.root) if os.path.realpath(source).startswith(self.root + os.sep) else source.replace(os.path.expanduser('~'), '~', 1)
            home = os.path.join(self.state, 'registry', str(number))
            target, mark = os.path.join(home, 'registry', 'index'), os.path.join(home, 'index.sha')
            if not (os.path.isdir(target) and os.path.isfile(mark) and read(mark).decode() == seen.hexdigest()):
                self.say('clone', label)
                self.space()
                shutil.rmtree(home, ignore_errors=True)
                os.makedirs(os.path.dirname(target))
                if platform.system() == 'Darwin':
                    subprocess.run(['cp', '-c', '-R', index, target], check=True, start_new_session=True)
                else:
                    shutil.copytree(index, target, symlinks=True)
                write(mark, seen.hexdigest().encode())
            jobs = queue.Queue()
            for job in range(self.options.jobs):
                link = os.path.join(home, f'job{job}', 'registry', 'index')
                if not os.path.isdir(link):
                    os.makedirs(os.path.dirname(link), exist_ok=True)
                    try:
                        os.symlink(target, link, target_is_directory=True)
                    except OSError:
                        shutil.copytree(target, link)
                jobs.put(os.path.join(home, f'job{job}'))
            homes.append((label, jobs))
            marks.append([label, seen.hexdigest()])
        if not homes:
            raise Failure('no registry index found: give --registry=<a CARGO_HOME with an index>')
        code = digest(read(lockfix.__file__))
        return homes, digest(json.dumps([marks, code]).encode())

    def select(self, kept, changed, moved):
        data, named = kept.data, {}
        for path in self.options.manifest:
            path = relative(os.path.join(self.root, path), self.root)
            if path not in data['manifests']:
                raise Failure('unknown manifest ' + path)
            named[path] = (data['manifests'][path], data['manifests'][path])
        pending = {w: set(names) for w, names in data['pending'].items()}
        for path, change in [*([] if kept.baseline else changed.items()), *named.items()]:
            names = {r['name'] for r in change if r and r['name']}
            for workspace in kept.affected({path: change}):
                pending.setdefault(workspace, set()).update(names)
        self.renewed = set() if kept.baseline else moved
        for workspace in [*self.renewed, *data['staged']]:
            pending.setdefault(workspace, set())
        self.all = self.options.all or not data.get('swept') and not self.options.manifest
        workspaces = kept.workspaces()
        data['pending'] = {w: sorted(pending[w]) for w in sorted(pending) if w in workspaces}
        return sorted(workspaces) if self.all else list(data['pending'])

    def young(self, kept, reads):
        """🐣️ {workspace: reason} for those that depend on a manifest that was younger than the quiet time when the run started."""
        found = {}
        for workspace, paths in reads.items():
            newest = max(((kept.data['manifests'][p]['s'][1] / 1e9, p) for p in paths), default=None)
            if newest and self.options.quiet_seconds and self.started - newest[0] < self.options.quiet_seconds:
                ready = time.strftime('%Y-%m-%dT%H:%M:%S%z', time.localtime(newest[0] + self.options.quiet_seconds + 1))
                found[workspace] = f'waits until {ready}: {newest[1]} changed less than {self.options.quiet_seconds} s ago'
        return found

    def moved(self, kept, paths):
        """🏃️ Those manifests whose live bytes are no longer those of the kept list, each read once."""
        live = {p: os.path.join(self.root, p) for p in paths}
        return {p for p, full in live.items() if not os.path.isfile(full) or digest(read(full)) != kept.data['manifests'][p]['sha']}

    def waits(self, kept, workspace, after):
        """⏳️ True when exactly this lock already lies in a stage that is still there."""
        staged = kept.data['staged'].get(workspace)
        return bool(staged) and staged[0] == digest(after.encode()) and os.path.isdir(os.path.join(os.path.realpath(self.options.out), staged[1]))

    def judge(self, kept, cargo, memory, todo):
        """🧑‍⚖️ Remembered and new verdicts and the two proofs. Returns {workspace: (before, after)} of fitting changes that are not staged yet, and the settled workspaces.
        Without --all a lock that another machine renewed, and for which nothing is proposed, is done without Cargo."""
        if '.' not in kept.data['locks']:
            raise Failure('the root has no lock to prove the run with')
        manifests = kept.data['manifests']
        text = lambda w: read(os.path.join(kept.tree, lock_path(w))).decode()
        changes, settled, self.reads, recalled = {}, [], {}, {}
        for workspace in [] if self.options.all else todo:
            entry = memory.get(workspace, kept.data['locks'][workspace]['sha'], manifests)
            if entry:
                recalled[workspace] = entry
        young = self.young(kept, {w: e['inputs'] for w, e in recalled.items()})
        for workspace, entry in recalled.items():
            before = text(workspace)
            if workspace in young:
                self.left[workspace] = young[workspace]
                continue
            self.report['remembered'] += 1
            self.reads[workspace] = set(entry['inputs'])
            if entry['reason']:
                self.left[workspace] = entry['reason']
            elif entry['after'] == before:
                settled.append(workspace)
            else:
                changes[workspace] = (before, entry['after'])
        todo = [w for w in todo if w not in recalled]
        tree = lockfix.Tree(kept.tree, kept.toml)
        texts, candidates, problems = {}, {}, {}

        def propose(workspaces):
            names = {n for w in workspaces for n in kept.data['locks'][w]['own']}
            kept.toml.prime([os.path.join(kept.tree, p) for p, r in manifests.items() if r['ws'] or r['name'] in names])
            for workspace in workspaces:
                before = text(workspace)
                tree.reads = set()
                try:
                    line, full, found = tree.propose(os.path.normpath(os.path.join(kept.tree, workspace)), before, kept.data['pending'].get(workspace, ()))
                except (ValueError, KeyError, OSError) as error:
                    line, full, found = None, before, [f'{type(error).__name__}: {error}'[:200]]
                texts[workspace] = before
                self.reads[workspace] = {p for p in (relative(r, kept.tree) for r in tree.reads) if p in manifests}
                options = [('one line', line)] if line not in (None, before) else []
                if not found and full != before and full != line:
                    options.append(('full proposal', full))
                candidates[workspace] = options or ([] if found else [('live lock', before)])
                if found:
                    problems[workspace] = '; '.join(dict.fromkeys(found))[:300]

        def remember(workspace, reason, after=None):
            memory.put(workspace, digest(texts[workspace].encode()), {p: manifests[p]['sha'] for p in self.reads[workspace]}, reason, after)

        if todo:
            self.say('propose', len(todo))
            propose(todo)
        self.phase('propose')
        young = self.young(kept, {w: self.reads[w] for w in todo})
        for workspace in todo:
            if workspace in young:
                self.left[workspace] = young[workspace]
            elif not candidates[workspace]:
                self.left[workspace] = problems[workspace]
                remember(workspace, problems[workspace])
        todo = [w for w in todo if w not in young and candidates[w]]
        done = [w for w in todo if w in self.renewed and candidates[w][0][0] == 'live lock' and not self.all]
        self.report['done'] = len(done)
        settled += done
        todo = [w for w in todo if w not in done]

        def drop_waiting():
            for workspace in [w for w, (_, after) in changes.items() if self.waits(kept, w, after)]:
                del changes[workspace]
                self.report['waiting'] += 1

        drop_waiting()
        if not todo and not changes:
            return changes, settled
        if '.' not in texts:
            propose(['.'])
        judged = sorted({*todo, '.'})
        candidates['.'] = candidates['.'] or [('live lock', texts['.'])]

        reader = threading.Lock()

        def widened(workspace):
            with reader:
                tree.reads = set()
                try:
                    _, full, found = tree.propose(os.path.normpath(os.path.join(kept.tree, workspace)), texts[workspace], (), True)
                except (ValueError, KeyError, OSError):
                    return []
                self.reads[workspace] |= {p for p in (relative(r, kept.tree) for r in tree.reads) if p in manifests}
            return [] if found or full in [texts[workspace], *(p for _, p in candidates[workspace])] else [('proposal with switched-on optional dependencies', full)]

        def ask(workspace):
            def judge(options):
                for kind, proposal in options:
                    write(os.path.join(kept.tree, lock_path(workspace)), proposal.encode())
                    verdict, detail, registry = cargo.verdict(workspace)
                    if verdict != 'outdated':
                        break
                return verdict, detail, registry, kind, proposal

            answer = judge(candidates[workspace])
            more = widened(workspace) if answer[0] == 'outdated' and workspace not in problems else []
            return judge(more) if more else answer

        def conclude(workspace, verdict, detail, registry, kind, proposal):
            self.report['judged'] += 1
            self.report[{'fits': 'fits', 'outdated': 'outdated', '?': 'unknown'}[verdict]] += 1
            if registry:
                self.report['registries'][registry] = self.report['registries'].get(registry, 0) + 1
            fits = verdict == 'fits' and not (workspace in problems and proposal == texts[workspace])
            if fits:
                remember(workspace, None, proposal)
                if proposal == texts[workspace]:
                    settled.append(workspace)
                else:
                    changes[workspace] = (texts[workspace], proposal)
                return
            if workspace in problems:
                reason = problems[workspace]
            elif verdict == 'outdated':
                reason = 'Cargo refuses the ' + ('live lock, and there is no proposal' if kind == 'live lock' else kind)
            else:
                reason = 'Cargo cannot judge: ' + detail
            self.left[workspace] = reason
            remember(workspace, reason)

        written = sorted({*judged, *changes})
        kept.data['dirty'] = written
        kept.save()
        originals = {w: text(w) for w in written}
        try:
            verdicts = {}
            pool = concurrent.futures.ThreadPoolExecutor(self.options.jobs)
            try:
                futures = {pool.submit(ask, w): w for w in judged}
                waiting = set(futures)
                while waiting:
                    finished, waiting = concurrent.futures.wait(waiting, timeout=0.2, return_when=concurrent.futures.FIRST_COMPLETED)
                    for future in finished:
                        workspace = futures[future]
                        verdicts[workspace] = future.result()
                        verdict, _, registry, kind, _ = verdicts[workspace]
                        self.say('judge', len(verdicts), len(judged), f'{verdict} [{kind}; {registry or "-"}]', workspace)
                        if workspace in todo:
                            conclude(workspace, *verdicts[workspace])
            except BaseException:
                cargo.stop()
                for future in futures:
                    future.cancel()
                raise
            finally:
                pool.shutdown()
            self.phase('judge')
            drop_waiting()
            self.say('proof')
            try:
                if verdicts['.'][0] != 'fits':
                    raise Failure(f'proof failed: the root lock is judged {verdicts["."][0]} {verdicts["."][1]}')
                if changes:
                    probe, counter, kind = counterexample(changes)
                    write(os.path.join(kept.tree, lock_path(probe)), counter.encode())
                    old = cargo.verdict(probe)
                    if old[0] != 'outdated':
                        raise Failure(f'proof failed: {kind} of {probe} is not refused ({old[0]} {old[1]})')
            except Failure:
                memory.forget()
                raise
        finally:
            for workspace, original in originals.items():
                write(os.path.join(kept.tree, lock_path(workspace)), original.encode())
            kept.data['dirty'] = []
        self.phase('proof')
        return changes, settled

    def shrunk(self, kept, workspace):
        """🩳️ Whether the live member list now lacks a member the kept list has."""
        path = manifest_path('' if workspace == '.' else workspace)
        live = os.path.join(self.root, path)
        try:
            found = {relative(m, self.root) for m in lockfix.members(os.path.dirname(live), kept.toml(live))}
        except (ValueError, OSError):
            return True
        return bool(set(kept.data['manifests'][path]['members'] or []) - found)

    def again(self, kept, memory, results, gone):
        """🔁️ Takes the manifests that moved into the kept list. A staged lock is judged again only if the proposal made from them, on top of it, differs."""
        changed, moved = kept.refresh()
        names = {r['name'] for change in changed.values() for r in change if r and r['name']}
        affected = (kept.affected(changed) | moved) & kept.workspaces()
        tree = lockfix.Tree(kept.tree, kept.toml)
        for workspace in sorted(affected | {w for w in results if self.reads[w] & gone}):
            if workspace in results and workspace not in moved:
                after = results[workspace]
                tree.reads = set()
                try:
                    line, full, found = tree.propose(os.path.normpath(os.path.join(kept.tree, workspace)), after, names)
                except (ValueError, KeyError, OSError):
                    line, full, found = None, None, True
                if not found and full == after and line in (None, after):
                    reads = {p for p in (relative(r, kept.tree) for r in tree.reads) if p in kept.data['manifests']}
                    memory.put(workspace, kept.data['locks'][workspace]['sha'], {p: kept.data['manifests'][p]['sha'] for p in reads}, None, after)
                    continue
            kept.data['pending'][workspace] = sorted(names | set(kept.data['pending'].get(workspace, [])))
            kept.data['staged'].pop(workspace, None)
            self.report['again'].append(workspace)
        if self.report['again']:
            self.say('again', len(self.report['again']), ', '.join(self.report['again']))

    def stage(self, kept, changes):
        """🎁️ Writes the stages aside and renames them into place. Left out: a live lock that moved, a member list that became shorter meanwhile.
        Returns {workspace: staged text} and the manifests that moved."""
        data, out, parts = kept.data, os.path.realpath(self.options.out), {'': [], '-removes': []}
        self.say('verify')
        gone = self.moved(kept, set().union(*self.reads.values()) if changes else set())
        results = {}
        for workspace, (before, after) in sorted(changes.items()):
            live = os.path.join(self.root, lock_path(workspace))
            if not os.path.isfile(live) or read(live) != before.encode():
                self.left[workspace] = 'live lock moved during the run'
            elif manifest_path('' if workspace == '.' else workspace) in gone and self.shrunk(kept, workspace):
                self.left[workspace] = 'the member list became shorter during the run'
            else:
                results[workspace] = after
                lost = {n for n, _ in lockfix.own(before)} - {n for n, _ in lockfix.own(after)}
                if PAIR <= lost and MERGED in {n for n, _ in lockfix.own(after)}:
                    lost -= PAIR
                if workspace in data['shorter']:
                    self.report['shorter'][workspace] = data['shorter'][workspace]
                    self.say('shorter', workspace, ', '.join(data['shorter'][workspace]))
                parts['-removes' if lost or workspace in data['shorter'] else ''].append((workspace, before, after))
        if not any(parts.values()):
            return results, gone
        self.space()
        now, partial = time.strftime('%Y%m%d-%H%M%S'), os.path.join(self.state, 'partial')
        built = []
        for kind, locks in parts.items():
            if not locks:
                continue
            name = f'{self.options.name}-{now}{kind}-stage'
            folder, bases = os.path.join(partial, name), {}
            if os.path.exists(os.path.join(out, name)):
                raise Failure('stage exists: ' + name)
            self.say('write', name)
            for workspace, before, after in locks:
                sha = digest(before.encode())
                write(os.path.join(folder, 'tree', lock_path(workspace)), after.encode())
                write(os.path.join(folder, 'base', sha), before.encode())
                bases[lock_path(workspace)] = sha
            shorter = {w: data['shorter'][w] for w, _, _ in locks if w in data['shorter']}
            title = f'{len(bases)} Cargo.lock files ' + ('that lose packages or members: read before landing' if kind else 'that lose no package of our own') + '; judged by Cargo --locked --offline'
            if shorter:
                write(os.path.join(folder, 'missing-members.json'), json.dumps(shorter, ensure_ascii=False, indent=2).encode())
                title += '; members missing: ' + ', '.join(m for members in shorter.values() for m in members)
            write(os.path.join(folder, 'stage.json'), json.dumps({'version': 1, 'id': name, 'lane': 'agent', 'title': title[:200], 'after': [], 'bases': bases, 'deletes': []}, ensure_ascii=False, indent=2).encode())
            built.append((name, folder, locks))
        os.makedirs(out, exist_ok=True)
        held = {s: signal.signal(s, signal.SIG_IGN) for s in (signal.SIGINT, signal.SIGTERM)}
        for name, folder, locks in built:
            os.rename(folder, os.path.join(out, name))
            self.report['stages'].append(name)
            if self.options.name == 'relock':
                data['staged'].update({w: [digest(after.encode()), name] for w, _, after in locks})
        kept.save()
        for number, handler in held.items():
            signal.signal(number, handler)
        return results, gone

    def __call__(self):
        shutil.rmtree(os.path.join(self.state, 'partial'), ignore_errors=True)
        self.space()
        toml = Toml()
        try:
            self.say('list')
            kept = Kept(self.root, self.state, toml)
            self.phase('load')
            self.say('discover')
            changed, moved = kept.refresh()
            self.say('renew', len(changed) + len(moved))
            todo = self.select(kept, changed, moved)
            kept.save()
            self.phase('refresh')
            self.say('select', len(todo))
            if todo:
                cargo = Cargo(self.root, self.state, kept.tree, self.options.cargo)
                cargo.homes, signature = self.registries()
                memory = Memory(self.state, digest(f'{signature} {cargo.rustc}'.encode()))
                changes, settled = self.judge(kept, cargo, memory, todo)
                results, gone = self.stage(kept, changes) if changes else ({}, set())
                if self.report['waiting']:
                    self.say('waiting', self.report['waiting'])
                held = kept.data['pending']
                kept.data['pending'] = {w: held.get(w, []) for w in sorted(set(held) - set(settled) | set(self.left)) if w in kept.data['locks']}
                for workspace in settled:
                    kept.data['staged'].pop(workspace, None)
                    kept.data['shorter'].pop(workspace, None)
                kept.data['swept'] = kept.data.get('swept', False) or self.all
                if gone:
                    self.again(kept, memory, results, gone)
                kept.save()
                self.phase('stage')
            if not self.report['stages'] and not self.left:
                self.say('none')
        finally:
            toml.close()
            shutil.rmtree(os.path.join(self.state, 'partial'), ignore_errors=True)


def main():
    repository = os.path.dirname(os.path.realpath(__file__))
    while not os.path.exists(os.path.join(repository, '.git')) and os.path.dirname(repository) != repository:
        repository = os.path.dirname(repository)
    shared = os.path.join(os.path.expanduser('~'), '.local', 'share', 'semio')
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.error = lambda message: (print(message, file=sys.stderr), sys.exit(1))
    parser.add_argument('--language', required=True, choices=sorted(TEXT))
    parser.add_argument('--all', action='store_true', help='judge every lock')
    parser.add_argument('--manifest', action='append', default=[], help='also judge the locks this manifest (relative to the root) affects')
    parser.add_argument('--name', default='relock', help='prefix of the stage names; only the default remembers locks as staged')
    parser.add_argument('--jobs', type=int, default=3)
    parser.add_argument('--quiet-seconds', type=int, default=300, help='a manifest younger than this on live is not used')
    parser.add_argument('--registry', action='append', help='CARGO_HOME whose index judges; repeatable, asked in order (default: the build store, then ~/.cargo)')
    parser.add_argument('--root', default=repository)
    parser.add_argument('--state', default=os.path.join(shared, 'relock'))
    parser.add_argument('--out', default=shared)
    parser.add_argument('--cargo')
    parser.add_argument('--min-free', type=float, default=30.3, help='GB')
    options = parser.parse_args()
    os.makedirs(options.state, exist_ok=True)
    held = single(options.state)
    if not held:
        print(json.dumps({'error': 'already running'}))
        return 4

    def cancel(*_):
        for number in (signal.SIGINT, signal.SIGTERM):
            signal.signal(number, signal.SIG_IGN)
        raise Cancelled

    signal.signal(signal.SIGINT, cancel)
    signal.signal(signal.SIGTERM, cancel)
    run, code = Run(options), 0
    try:
        run()
        code = 3 if run.left else 0
    except Cancelled:
        run.report['error'], code = 'cancelled', 1
    except Exception as error:
        run.report['error'], code = str(error) if isinstance(error, Failure) else f'{type(error).__name__}: {error}', 1
    print(json.dumps(run.report, ensure_ascii=False), flush=True)
    return code


if __name__ == '__main__':
    sys.exit(main())
