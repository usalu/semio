#!/usr/bin/env python3
"""🩻️ Shows for each correction script what it would still change in a tree: python3 half-overwritten.py <tree> [script …]. Runs the script in dry form: every write is kept in memory and compared with the file, nothing reaches the disk, programs cannot be started, and a script with a fixed root or a place name is pointed to the tree.
Per script: `whole` (it would change nothing), `CHANGES n` with the files, or `STOPS` with the reason, which means an anchor is gone."""
import builtins, contextlib, io, os, pathlib, re, shutil, subprocess, sys
T = os.path.dirname(os.path.realpath(__file__)); tree = os.path.abspath(sys.argv[1]); REPO = '/Users/ueli/Documents/semio'
NAMES = sys.argv[2:] or '''runtime-ledger/apply runtime-fold/apply displaced-batch/apply host-awake/apply runtime-stall/apply runtime-batch/apply runtime-succession/apply runtime-succession/host replay-batch/apply
head-reload-fix head-on-load-apply head-on-load-laws load-line head-alternative/apply history-listed codec-deadline combine-ids/apply file-argument/apply media-refusal draw-vector-export shared-faults/apply gateway-test-fix/apply fem-draw-solid/apply'''.split()
real_open, kept = builtins.open, {}
def refuse(*a, **k): raise PermissionError('a dry run starts nothing and writes nothing')
class Memory(io.BytesIO):
    def __init__(self, path, before=b''): super().__init__(); self.path = path; self.write(before)
    def close(self):
        if not self.closed: kept[self.path] = self.getvalue()
        super().close()
def opened(file, mode='r', buffering=-1, encoding=None, errors=None, newline=None, *a, **k):
    if isinstance(file, int): return real_open(file, mode, buffering, encoding, errors, newline, *a, **k)
    path = os.path.abspath(os.fspath(file))
    if not set(mode) & set('wax+'):
        if path not in kept: return real_open(file, mode, buffering, encoding, errors, newline, *a, **k)
        raw = io.BytesIO(kept[path])
    else:
        if '+' in mode: refuse()
        raw = Memory(path, kept.get(path, real_open(path, 'rb').read() if os.path.exists(path) else b'') if 'a' in mode else b'')
    return raw if 'b' in mode else io.TextIOWrapper(raw, encoding=encoding or 'utf8', newline=newline)
def moved(a, b, **k): kept[os.path.abspath(os.fspath(b))] = kept.pop(os.path.abspath(os.fspath(a)))
def copied(a, b, **k): kept[os.path.abspath(os.fspath(b))] = opened(a, 'rb').read(); return b
builtins.open = io.open = opened; os.replace = os.rename = moved; shutil.copyfile = shutil.copy = shutil.copy2 = copied
for owner, names in ((os, 'remove unlink rmdir symlink link truncate system execv popen'), (shutil, 'rmtree move copytree'), (subprocess, 'run Popen call check_call check_output')):
    for n in names.split(): setattr(owner, n, refuse)
os.makedirs = os.mkdir = lambda *a, **k: None; pathlib.Path.mkdir = pathlib.Path.chmod = os.chmod = lambda *a, **k: None
pathlib.Path.open = lambda self, *a, **k: opened(self, *a, **k); pathlib.Path.read_text = lambda self, encoding=None, errors=None: opened(self, encoding=encoding, errors=errors).read(); pathlib.Path.read_bytes = lambda self: opened(self, 'rb').read()
def write_text(self, data, *a, **k): kept[os.path.abspath(self)] = data.encode('utf8'); return len(data)
def write_bytes(self, data): kept[os.path.abspath(self)] = bytes(data); return len(data)
pathlib.Path.write_text, pathlib.Path.write_bytes = write_text, write_bytes; pathlib.Path.replace = pathlib.Path.rename = moved; pathlib.Path.unlink = pathlib.Path.touch = refuse
for name in NAMES:
    f = f'{T}/{name}.py'; kept.clear()
    if not os.path.exists(f): print('NO FILE', name, sep='\t'); continue
    source = real_open(f, encoding='utf8').read(); text = re.sub(re.escape(REPO) + r'(?!/\.🧬semio|/\.cache)', lambda m: tree, source); out = io.StringIO(); code = 0
    place = ['live'] if re.search(r'usage: \w+\.py live\|', source) else [tree] if name in ('media-refusal', 'draw-vector-export', 'fem-draw-solid/apply') else ['--root', tree] if '--root' in source else []
    sys.argv = [f] + place; sys.path.insert(0, os.path.dirname(f)); os.chdir(tree)
    try:
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out): exec(compile(text, f, 'exec'), {'__name__': '__main__', '__file__': f})
    except SystemExit as e: code = e.code or 0
    except BaseException as e: code = f'{type(e).__name__} {str(e)[:260]}'
    sys.path.pop(0)
    changes = [p for p, d in kept.items() if not os.path.exists(p) or real_open(p, 'rb').read() != d]; strange = [p for p in kept if not p.startswith(tree + '/')]
    print('STOPS' if code else f'CHANGES {len(changes)}' if changes else 'whole', name, f'{len(kept)} files looked at', str(code)[:300] if code else '', ' | '.join(p.replace(tree + '/', '')[-90:] for p in changes[:8]), 'OUTSIDE ' + strange[0] if strange else '', sep='\t')
