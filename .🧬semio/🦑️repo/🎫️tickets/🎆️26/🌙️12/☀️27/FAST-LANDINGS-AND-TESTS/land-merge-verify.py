"""One queued verification: builds the overlay with and without land-merge-stage, runs each file under a whole-file limit, then repeats every red test by name on the base."""
import json, os, re, shutil, signal, subprocess, sys, time

home = os.path.expanduser('~/.local/share/semio')
live = '/Users/ueli/Documents/semio'
here = '/private/tmp/claude-501/s/543783218155/scratchpad/lmg/'
B = '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/'
LAND, OPS = B + '🚉️land/🧪️tests/', B + '⚙️operations/🧪️tests/'
FILES = [('gates', LAND + '⏳️beside-gates/🟦️.ts'), ('drift', LAND + '🌊️drift/🟦️.ts'), ('main', LAND + '🟦️.ts'), ('runtime', OPS + '🗜️runtime/🟦️.ts'), ('help-runtime', OPS + '📖️help-runtime/🟦️.ts'), ('help', OPS + '🟦️.ts')]
TYPE_ERROR = 'a type error in the overlay refuses the landing'
SPEC = re.compile(r'''(?:from\s*|import\s*\(\s*|import\s+|new URL\(\s*|require\(\s*)["'](\.{1,2}/[^"'\n]+)["']''')


def say(*words):
    print(*words, flush=True)


def under(root):
    return [os.path.relpath(os.path.join(folder, name), root) for folder, _, names in os.walk(root) for name in names]


def overlay(out, staged):
    layers = [home + '/' + stage for stage in ['5a8-1-stage', 'round-record-5a8-stage', 'b7-2-source-stage'] + (['land-merge-stage'] if staged else [])]
    files, deleted = {}, set()
    for layer in layers:
        manifest = json.load(open(layer + '/stage.json'))
        for path in manifest.get('deletes', []):
            files.pop(path, None)
            deleted.add(path)
        for path in under(layer + '/tree'):
            files[path] = layer + '/tree/' + path
            deleted.discard(path)

    def source(path):
        if path in files:
            return files[path]
        return live + '/' + path if path not in deleted and os.path.isfile(live + '/' + path) else None

    queue = [path for _, path in FILES] + list(files)
    for folder in [LAND, OPS]:
        queue += [folder + name for name in under(live + '/' + folder)]
    stage_tests = home + '/land-merge-stage/tree/'
    seen = set()
    while queue:
        path = os.path.normpath(queue.pop())
        if path in seen or path.split('/')[0] in ('..', 'node_modules', '.cache'):
            continue
        seen.add(path)
        found = source(path)
        if found is None and not staged and path.startswith(LAND) and os.path.isfile(stage_tests + path):
            found = stage_tests + path
        if found is None:
            continue
        os.makedirs(os.path.dirname(out + path), exist_ok=True)
        shutil.copyfile(found, out + path)
        if path.endswith(('.ts', '.mjs', '.js', '.tsx', '.mts', '.cjs')):
            text = open(found, encoding='utf-8', errors='replace').read()
            queue += [os.path.join(os.path.dirname(path), match.group(1)) for match in SPEC.finditer(text)]
    if not staged:
        for name in under(stage_tests + LAND):
            if not os.path.isfile(out + LAND + name):
                queue.append(LAND + name)
                os.makedirs(os.path.dirname(out + LAND + name), exist_ok=True)
                shutil.copyfile(stage_tests + LAND + name, out + LAND + name)
    for name in ['MODULE.bazel', 'package.json', 'tsconfig.json', 'bunfig.toml']:
        if os.path.isfile(live + '/' + name) and not os.path.isfile(out + name):
            shutil.copyfile(live + '/' + name, out + name)
    for name in ['node_modules', '.cache']:
        if os.path.isdir(out + name) and not os.path.islink(out + name):
            shutil.rmtree(out + name)
        os.symlink(live + '/' + name, out + name)


def run(label, file, pattern=None):
    log = here + label + '.log'
    command = ['nice', '-n', '15', os.path.expanduser('~/.bun/bin/bun'), 'test', file, '--timeout', '300000'] + (['-t', pattern] if pattern else [])
    environment = {key: value for key, value in os.environ.items() if key not in ('CLAUDECODE', 'CLAUDE_CODE', 'AGENT', 'REPL_ID')}
    environment['NO_COLOR'] = '1'
    environment['SEMIO_REPO_SELF_REINSTALL'] = 'off'
    started, limit = time.time(), 1800 if label.startswith('main') else 600
    with open(log, 'wb') as handle:
        child = subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=handle, stderr=handle, env=environment, start_new_session=True, cwd=os.path.dirname(file))
        try:
            code = child.wait(limit)
        except subprocess.TimeoutExpired:
            os.killpg(child.pid, signal.SIGKILL)
            child.wait()
            code = f'killed after {limit} s'
    text = open(log, errors='replace').read()
    rows = {state: [re.sub(r' \[[0-9.]+m?s\]$', '', name) for name in re.findall(r'^\(' + state + r'\) (.*)$', text, re.M)] for state in ['pass', 'fail']}
    total = re.findall(r'^Ran .*$', text, re.M)
    counted = re.findall(r'^ *(\d+) pass$', text, re.M)
    say(f'{label}: exit {code}, {counted[-1] if counted else len(set(rows["pass"]))} pass, {len(set(rows["fail"]))} fail, {int(time.time() - started)} s', total[-1] if total else '(no summary)')
    for name in dict.fromkeys(rows['fail']):
        say('  red:', name)
    if not rows['pass'] and not rows['fail']:
        say('  ' + '\n  '.join(text.strip().splitlines()[-8:]))
    return code, rows, bool(total)


WITHOUT = '^(?!.*' + TYPE_ERROR + ')'
green, base = here + 'v-green/', here + 'v-base/'
for out, staged in [(green, True), (base, False)]:
    shutil.rmtree(out, ignore_errors=True)
    os.makedirs(out)
    overlay(out, staged)
say('overlays built')
reds = {}
for label, path in FILES:
    code, rows, _ = run(label, green + path, WITHOUT if label == 'main' else None)
    if rows['fail'] or code != 0:
        reds[label] = (path, list(dict.fromkeys(rows['fail'])))
for label, (path, names) in reds.items():
    pattern = '(' + '|'.join(re.sub(r'([.*+?^${}()|\[\]\\])', r'\\\1', name.split(' > ')[-1]) for name in names) + ')$' if names else WITHOUT if label == 'main' else None
    code, rows, finished = run(label + '-base', base + path, pattern)
    sources = ''.join(open(os.path.join(os.path.dirname(base + path), name), errors='replace').read() for name in ['🟦️.ts', '🔣️.json'] if os.path.isfile(os.path.join(os.path.dirname(base + path), name)))
    for name in names:
        say(f'{label}: {"red on both" if name in rows["fail"] else "red with the stage only" if name in rows["pass"] or (finished and name.split(" > ")[-1] in sources) else "not on the base (no result there)"}: {name}')
say('not run: the type error test (8.8 GB)')
say('done')
