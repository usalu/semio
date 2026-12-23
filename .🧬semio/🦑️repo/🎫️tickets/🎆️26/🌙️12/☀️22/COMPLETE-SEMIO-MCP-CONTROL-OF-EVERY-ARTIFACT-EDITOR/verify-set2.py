"""🔎️ Whether every step's hunks are really in the build copy. `--record` (right after the applies) writes what each step added to
🗑️generated/integration/expected.json; `--check` (before building, and at the end) requires those lines and the markers of the steps
that changed nothing because the copy already held their work. A step that changed nothing and has no marker is itself a finding."""
import json, os, subprocess, sys

ticket = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(ticket, *[os.pardir] * 7))
copy = os.path.join(root, '.cache/native-mcp/src')
backups = os.path.join(root, '.cache/native-mcp/integration/backup')
expected = os.path.join(ticket, '🗑️generated/integration/expected.json')
M = '🧰️framework/🛍️products/💻️os/🔨️modules/'
STEPS = ['sync', 'guard', 'lifetime', 'refusal', 'escrow', 'batch4', 'pin', 'folds', 'head', 'storage', 'records', 'load', 'handle', 'targets', 'address', 'tree', 'bytes', 'lines']
ALREADY = {
    'guard': [('🏪️store/🔄️sync', 'document.history-shortened')],
    'lifetime': [('🔌️plugin/🖥️host', 'fn renew_command_currencies')],
    'refusal': [('🧰️framework/🔨️modules/🧵️job/👷️worker', 'fn checked_out_refusal')],
    'batch4': [('🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-7', 'struct RetiredBuiltPages')],
}


def read(path):
    try:
        return open(path, encoding='utf-8').read()
    except (OSError, UnicodeDecodeError):
        return ''


def found(folder, marker):
    return any(marker in read(os.path.join(directory, name)) for directory, _, files in os.walk(os.path.join(copy, folder if folder.startswith('🧰️') else M + folder)) for name in files)


def locks():
    """🔒️ Gaps of the lock files a `--locked` build would trip over (lock-check.mjs, which needs Bun's TOML reader)."""
    bun = os.path.expanduser('~/.local/share/semio/launcher/bin/bun')
    done = subprocess.run([bun, os.path.join(ticket, 'lock-check.mjs'), copy], capture_output=True, text=True)
    return done.stdout.splitlines() or ([done.stderr.strip() or 'lock check failed'] if done.returncode else [])


def record():
    touched = {}
    for step in STEPS:
        path = os.path.join(backups, step, 'record.json')
        for name in json.load(open(path, encoding='utf-8')) if os.path.exists(path) else {}:
            touched.setdefault(name, []).append(step)
    added = {step: {} for step in STEPS}
    for name, steps in touched.items():
        versions = [read(os.path.join(backups, step, 'files', name)) for step in steps] + [read(os.path.join(copy, name))]
        for index, step in enumerate(steps):
            old = set(versions[index].splitlines())
            added[step][name] = [line for line in versions[index + 1].splitlines() if line.strip() and line not in old]
    json.dump(added, open(expected, 'w', encoding='utf-8'), ensure_ascii=False)
    for step in STEPS:
        print('%-9s %d files changed%s' % (step, len(added[step]), '' if added[step] else (' (already in the copy, checked by marker)' if step in ALREADY else ' NOTHING AND NO MARKER')))


def check():
    added, problems, notes = json.load(open(expected, encoding='utf-8')), [], []
    for step in STEPS:
        for name, lines in added.get(step, {}).items():
            have = set(read(os.path.join(copy, name)).splitlines())
            later = set()
            for other in STEPS[STEPS.index(step) + 1:]:
                later |= set([name] if name in added.get(other, {}) else [])
            missing = [line for line in lines if line not in have]
            if missing:
                (notes if later else problems).append('%s: %d of %d added lines are not in %s%s, first: %s' % (step, len(missing), len(lines), name, ' (rewritten by a later step)' if later else '', missing[0].strip()[:160]))
        for folder, marker in ALREADY.get(step, []):
            if not found(folder, marker):
                problems.append('%s: `%s` is nowhere under %s' % (step, marker, folder))
        if not added.get(step) and step not in ALREADY:
            problems.append('%s: changed nothing and nothing proves its work is in the copy' % step)
    problems += locks()
    print('\n'.join('note: ' + note for note in notes))
    print('\n'.join(problems) or 'every step is in the copy')
    sys.exit(1 if problems else 0)


record() if sys.argv[1:] == ['--record'] else check()
