#!/usr/bin/env python3
"""🚀️ Brings the held-back files of release-held-back.json into the replica's pending list again, by a new write of the same bytes: all 168
(133 without another machine's version, 24 that hold another machine's change together with ours, 11 whose newest published entry is only the
committed text), in one batch. Three editPast module files are already published and only checked, so the list has 171 entries.

Run only when the coordinator gives the signal, and only after both are true:
  1. the note of set 2 has opened a document,
  2. the gateway with editPast has been checked.

python3 release-held-back.py                                  dry run: says what would be written and names every changed file, writes nothing
python3 release-held-back.py --signal-given                   writes
    --include <part of a path>  (repeatable)                  takes a changed file into the batch with the bytes it holds now

Each file is written only while it still holds the listed bytes. A file changed or removed since the listing (a set 2 correction, say) is
skipped and listed under CHANGED SINCE THE LISTING with its time and hashes, for a decision; the exit status is then 2. The editPast files
(module, users, fixtures) go together: if one of them differs and is not included, none of them is written. Every copy is prepared under .cache/republish (not replicated,
same volume) and then renamed over its file, all renames in one pass, so no reader sees a half file. Nothing is written while the replica says
publishGround "unsealed", which would drop the batch again. Afterwards check with: python3 check-published.py --list ours ; a file the replica
could not merge with a newer foreign version has its copy in .cache/f/lost."""
import hashlib, json, os, shutil, sys, time
here = os.path.dirname(os.path.abspath(__file__))
os.chdir('/Users/ueli/Documents/semio')
arguments, write, includes = sys.argv[1:], False, []
while arguments:
    argument = arguments.pop(0)
    if argument == '--signal-given': write = True
    elif argument == '--include' and arguments: includes.append(arguments.pop(0))
    else: sys.exit(__doc__)
machine = json.load(open('.cache/f/machine.json'))
ground = json.load(open(f"{machine['storeRoot']}/v1/origins/{machine['originId']}/attest.json")).get('publishGround')
if ground != 'ok': sys.exit(f'publishGround is {ground!r}: nothing written')
files = json.load(open(f'{here}/release-held-back.json', encoding='utf8'))['files']

def state(path):
    try: return hashlib.sha256(open(path, 'rb').read()).hexdigest()
    except OSError: return None

included, changed = [], []
for f in files:
    now = state(f['path'])
    if now == f['sha256']: continue
    if now is not None and any(part in f['path'] for part in includes):
        included.append(f['path']); f['sha256'] = now
    else: changed.append((f, now))
broken = {f['group'] for f, _ in changed if f['group']}
held = {f['path'] for f, _ in changed}
batch = [f for f in files if f['path'] not in held and f['group'] not in broken and f['kind'] != 'already published, checked only']
for path in included: print('included with its present bytes:', path)
batch.sort(key=lambda f: f['group'] is None)
if write:
    os.makedirs(staging, exist_ok=True)
    ready = []
    for number, f in enumerate(batch):
        temporary = f'{staging}/{number}'
        shutil.copyfile(f['path'], temporary); shutil.copymode(f['path'], temporary)
        if state(temporary) == f['sha256']: ready.append((temporary, f))
    written = 0
    for temporary, f in ready:
        if state(f['path']) != f['sha256']: print('skipped, changed while preparing:', f['path']); continue
        os.replace(temporary, f['path']); written += 1
    shutil.rmtree(staging, ignore_errors=True)
    print(time.strftime('%H:%M:%S'), f'{written} files written again, {len(changed)} changed since the listing and skipped')
else:
    print(f'dry run: {len(batch)} would be written, {len(changed)} changed since the listing, {len(broken)} group(s) held back, {sum(f["kind"] == "already published, checked only" for f in files)} only checked')
if changed:
    print('\nCHANGED SINCE THE LISTING, NOT WRITTEN (decide: --include <part of the path>):')
    for f, now in changed:
        when = time.strftime('%d %H:%M:%S', time.localtime(os.path.getmtime(f['path']))) if now else '-'
        print(f"  {'removed' if now is None else 'changed ' + when}  listed {f['sha256'][:8]}  now {(now or '-')[:8]}  [{f['kind']}{', editPast: the whole group waits' if f['group'] else ''}]\n    {f['path']}")
    sys.exit(2)
