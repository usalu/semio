#!/usr/bin/env python3
"""📡️ Tells for every path of kept-files.txt and .cache/f/unpublished-edits.jsonl whether the fleet journal holds what is here. Reads only (the
journal index of journal-index.py is refreshed with the segments that grew). python3 check-published.py [--list <class>]
Classes: published; ours (ours is newer and not in the journal); theirs (another machine's newer version is there and ours differs, an
earlier published or committed text here included);
deleted (deleted elsewhere, still here); committed (no journal entry, the last commit's text)."""
import collections, fcntl, hashlib, json, os, subprocess, sys, time
here = os.path.dirname(os.path.abspath(__file__))
index = {'__name__': 'journal', '__file__': f'{here}/journal-index.py'}
args, sys.argv = sys.argv, [sys.argv[0]]
exec(open(f'{here}/journal-index.py', encoding='utf8').read(), index)
keep = open(f'{here}/keep-edits.py', encoding='utf8').read()
import glob, mmap, re
STORE = index['STORE']
exec(keep[keep.index('def histories'):keep.index('def origin')])
OWN = json.load(open('.cache/f/machine.json'))['originId']
BASE = 'f7277870b18d'
os.makedirs(os.path.dirname(index['CACHE']), exist_ok=True)
with open(index['CACHE'] + '.lock', 'w') as turn:
    fcntl.flock(turn, fcntl.LOCK_EX); entries, segments = index['index']()
paths, reasons = {}, {}
for line in open(f'{here}/kept-files.txt', encoding='utf8'):
    if line.strip(): paths[line.strip()] = 'kept'
for line in open('.cache/f/unpublished-edits.jsonl', encoding='utf8', errors='replace'):
    try: edit = json.loads(line)
    except ValueError: continue
    paths.setdefault(edit['path'], 'unpublished-edits'); reasons[edit['path']] = edit.get('reason')
paths = {p: s for p, s in paths.items() if '🎫️tickets' not in p and not p.startswith('.git/')}
newest = {p: max(entries[p]) for p in paths if p in entries}
older = histories({p for p in paths if p not in entries}) if any(p not in entries for p in paths) else {}
for path, found in older.items():
    if found: last = found[-1]; newest[path] = (last['hlc'], last['operation'], last.get('sha256'), last.get('base'))
def commit_texts(wanted):
    """🗃️ The sha256 of each path's text in the base commit, through one git process."""
    git = subprocess.run(['git', 'cat-file', '--batch'], input=''.join(f'{BASE}:{p}\n' for p in wanted).encode(), capture_output=True).stdout
    found, at = {}, 0
    for path in wanted:
        end = git.index(b'\n', at); head = git[at:end].split(); at = end + 1
        if head[-1] == b'missing': continue
        size = int(head[-1]); found[path] = hashlib.sha256(git[at:at + size]).hexdigest(); at += size + 1
    return found
committed = commit_texts(list(paths))
versions = {p: {s for v in entries.get(p, ()) for s in (v[2],)} | {e.get('sha256') for e in older.get(p, [])} for p in paths}
now, result = time.time(), collections.defaultdict(list)
for path in paths:
    live = index['sha'](path); changed = os.path.getmtime(path) if live else None
    if path not in newest:
        if live is None: result['published'].append((path, 0, '-'))
        elif live == committed.get(path): result['committed'].append((path, 0, '-'))
        else: result['ours'].append((path, now - changed, 'never published'))
        continue
    hlc, operation, digest, _ = newest[path]; origin = hlc.split('-', 2)[2]; at = int(hlc.split('-')[0]) / 1000
    if (operation == 'put' and live == digest) or (operation != 'put' and live is None): result['published'].append((path, 0, origin))
    elif operation != 'put' and changed <= at: result['deleted'].append((path, now - at, origin))
    elif live is None: result['theirs' if origin != OWN else 'ours'].append((path, now - at, origin))
    elif origin != OWN and (live in versions[path] or live == committed.get(path)): result['theirs'].append((path, now - at, origin))
    elif changed > at or origin == OWN: result['ours'].append((path, now - changed, origin))
    else: result['theirs'].append((path, now - at, origin))
pickle_cache = index['CACHE'] + '.hashes'
index['pickle'].dump(index['HASHES'], open(pickle_cache + '.new', 'wb')); os.replace(pickle_cache + '.new', pickle_cache)
ground = json.load(open(f'{STORE}/origins/{OWN}/attest.json')).get('publishGround')
critical = lambda p: p.startswith(('🧰️framework/', '🌎️hub/'))
print(time.strftime('%H:%M:%S'), f'{len(paths)} paths, {segments} segments read, publishGround {ground}')
for name in ('published', 'committed', 'ours', 'theirs', 'deleted'):
    rows = result[name]; print(f'{name:10} {len(rows):5}  (framework and hub: {sum(critical(p) for p, *_ in rows)})')
if '--list' in args:
    for path, age, origin in sorted(result[args[args.index('--list') + 1]], key=lambda r: (not critical(r[0]), r[1])):
        print(f'{int(age // 60):5} min  {origin:9} {reasons.get(path) or "-":12} {path}')
json.dump({name: [(p, round(a), o, reasons.get(p)) for p, a, o in rows] for name, rows in result.items() if name != 'published'}, open(f'{here}/🗑️generated/live-tree/check-published.json', 'w'), ensure_ascii=False)
