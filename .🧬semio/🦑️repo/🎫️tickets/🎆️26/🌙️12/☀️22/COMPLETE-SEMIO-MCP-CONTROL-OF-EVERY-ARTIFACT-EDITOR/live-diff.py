"""🪞️ What this integration turn put into the build copy and the live tree does not hold yet: every line a file of the copy gained over
the copy as the turn found it (integration/original) and that the live file lacks, grouped by the owner of the file, plus the lines the
turn took out that live still has. Files live changed since the turn froze its source are marked: those are merged, never overwritten.
Read only. python3 live-diff.py [--lines N]"""
import collections, glob, json, os, sys

ticket = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(ticket, *[os.pardir] * 7))
copy, original, frozen = (os.path.join(root, '.cache/native-mcp', name) for name in ('src', 'integration/original', 'integration-src'))
shown = int(sys.argv[sys.argv.index('--lines') + 1]) if '--lines' in sys.argv else 2
touched = {}
for record in glob.glob(os.path.join(root, '.cache/native-mcp/integration/backup/*/record.json')):
    for name in json.load(open(record, encoding='utf-8')):
        touched.setdefault(name, []).append(os.path.basename(os.path.dirname(record)))


def read(path):
    try:
        return open(path, encoding='utf-8').read()
    except (OSError, UnicodeDecodeError):
        return None


def changed():
    started = os.stat(os.path.join(root, '.cache/native-mcp/integration/original/AGENTS.md')).st_mtime
    for entry in ['🧰️framework', '🌎️hub', '✏️s/🔌️plugins/🗄️stdio/📇️registry', 'Cargo.toml']:
        top = os.path.join(copy, entry)
        walk = [(copy, [], [entry])] if os.path.isfile(top) else os.walk(top)
        for directory, names, files in walk:
            names[:] = [name for name in names if name not in ('node_modules', 'target', '.cache', '.git')]
            for name in files:
                path = os.path.join(directory, name)
                if os.path.islink(path) or name == 'Cargo.lock':
                    continue
                relative = os.path.relpath(path, copy)
                before = os.path.join(original, relative)
                if not os.path.exists(before) or os.stat(before).st_size != os.stat(path).st_size or open(before, 'rb').read() != open(path, 'rb').read():
                    yield relative


total = 0
for name in changed():
    now, before, live, held = (read(os.path.join(base, name)) for base in (copy, original, root, frozen))
    if now is None:
        continue
    now_rows, before_rows = now.splitlines(), (before or '').splitlines()
    live_rows = set((live or '').splitlines())
    old, new = set(before_rows), set(now_rows)
    missing = [row for row in now_rows if row.strip() and row not in old and row not in live_rows]
    stale = [row for row in before_rows if len(row.strip()) > 12 and row not in new and row in live_rows]
    if not missing and not stale:
        continue
    total += 1
    marks = ('NO LIVE FILE ' if live is None else '') + ('LIVE CHANGED SINCE FREEZE ' if held is not None and live is not None and held != live else '')
    print('%s | +%d missing, %d removed still live | %s| steps %s' % (name, len(missing), len(stale), marks, ','.join(sorted(touched.get(name, ['-'])))))
    for row in missing[:shown]:
        print('    + ' + row.strip()[:150])
    for row in stale[:shown]:
        print('    - ' + row.strip()[:150])
print('%d files of the turn differ from live' % total)
