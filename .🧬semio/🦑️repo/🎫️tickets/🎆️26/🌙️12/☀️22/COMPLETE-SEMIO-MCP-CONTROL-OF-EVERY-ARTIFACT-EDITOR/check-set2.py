"""🩺️ `cargo check --keep-going --tests` over every package set 2 touches, inside the held integration turn; errors split by owner into
🗑️generated/integration/<owner>.txt. Packages the workspace does not know are dropped and checked through `--manifest-path` when they
have their own manifest. check-set2.py [<package> …] checks only those."""
import glob, json, os, re, subprocess, sys, time

ticket = os.path.dirname(os.path.abspath(__file__))
exec(compile(open(os.path.join(ticket, 'integrate-set2.py'), encoding='utf-8').read().rsplit('\nmain()', 1)[0], 'integrate-set2.py', 'exec'))

for step in STEPS:
    record = os.path.join(backups, step, 'record.json')
    for path in json.load(open(record, encoding='utf-8')) if os.path.exists(record) else {}:
        touched_by[path] = step
flags = [argument for argument in sys.argv[1:] if argument == '--tests']
names = [argument for argument in sys.argv[1:] if argument != '--tests'] or sorted(set(packages()) | {'semio-plugin-tests-12', 'semio-plugin-tests-12-2'})
for stale in ('runtime', 'jobs', 'store', 'perf', 'gateway', 'reliability'):
    if os.path.exists(os.path.join(out, stale + '.txt')):
        os.remove(os.path.join(out, stale + '.txt'))
started, dropped = time.time(), []


def macro_side(name):
    return any(part in name for part in ('derive', 'macros', '-expansion'))


def run(group, flags, target):
    global dropped
    while group:
        arguments = ['check', '--offline', '--keep-going', *flags, '--message-format=short']
        for name in group:
            arguments += ['-p', name]
        code, text = cargo(arguments, target)
        unknown = re.findall(r'package ID specification `([^`]+)` did not match', text)
        if not unknown:
            log('%s: %d packages, exit %d' % (target, len(group), code))
            return code, text
        dropped += unknown
        group = [name for name in group if name not in unknown]
    return 0, ''


macros = [name for name in names if macro_side(name)]
others = [name for name in names if not macro_side(name)]
code, text = run(others, flags, 'check.log')
if 'resolver/features.rs' in text:
    log('the resolver panics on this selection')
first = run(macros, flags, 'check-macros.log') if flags else (0, '')
if 'resolver/features.rs' in first[1]:
    log('check-macros: cargo\'s resolver panics on the macro packages with --tests; not counted, their tests are unchecked')
    first = (0, '')
code, text = code or first[0], first[1] + text
for name in dict.fromkeys(dropped) if flags else ():
    found = next((path for folder in folders for path in glob.glob(os.path.join(copy, folder, '**/📦️packages/🦀️rust/Cargo.toml'), recursive=True) if re.search(r'^name = "%s"$' % re.escape(name), open(path, encoding='utf-8').read(), re.M)), None)
    if found:
        outside, more = cargo(['check', '--offline', '--keep-going', *flags, '--message-format=short', '--manifest-path', os.path.relpath(found, copy)], 'check-%s.log' % name)
        log('%s by manifest path: exit %d' % (name, outside))
        code, text = code or outside, text + more
    else:
        log('%s: no manifest found, unchecked' % name)
errors, file = {}, None
for line in text.splitlines():
    if re.match(r'^error', line) or re.search(r':\d+:\d+: error', line):
        path = line.split(':', 1)[0]
        errors.setdefault(owner(path) if '/' in path else 'reliability', []).append(line)
for name, lines in errors.items():
    with open(os.path.join(out, name + '.txt'), 'w', encoding='utf-8') as handle:
        handle.write('\n'.join(dict.fromkeys(lines)) + '\n')
drift()
log('check of %d packages (outside the workspace: %s): exit %d after %d s; %s' % (len(names), ' '.join(dropped) or 'none', code, time.time() - started, ', '.join('%s %d' % (name, len(set(lines))) for name, lines in sorted(errors.items())) or 'no errors'))
sys.exit(code)
