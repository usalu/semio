#!/usr/bin/env python3
"""🛡️ Backs up the files this ticket changed and reports when lines of ours vanish from them, because another machine saved a version made from an older base.
Also reports every new row of .cache/f/conflicts.json that this machine lost (loserOrigin of .cache/f/machine.json), once per row.
Usage: our-work-guard.py save | check | list | accept <path>... (a deliberate rewrite of ours)      (from the repo root; backup in ~/.cache/semio-cad-ours, newest copy per file plus the one before)"""
import difflib, hashlib, json, os, shutil, subprocess, sys, time
ROOTS = ['✏️s/🔌️plugins/📐️cad', '✏️s/🔨️modules/🌐️spatial-kernel', '✏️s/🧑‍💻dev/📐️cad', '🧰️framework/🔨️modules/🧊️3d/📐️brep', '🧰️framework/🔨️modules/🖱️ui/🔨️modules/⌨️engagement-keys', '🧰️framework/🔨️modules/🖱️ui/📜️declaration/📐️layout', '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost']
WORDS = ('engagementKey', 'routeEngagementKey', 'handle_engagement_key', 'worldToolPick', 'world_tool_pick', 'pointer-axis', 'world3d_axis_pointer', 'preview_revision', 'shortcut: row.shortcut', 'isTextControlIcon', 'revealActiveSearchInput', 'tool-line')
AREAS = ['🧰️framework/🔨️modules/🖱️ui', '🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world', '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer']
STORE = os.path.expanduser('~/.cache/semio-cad-ours')
START = 'a654c062bcc5d4f84310518539c4eae3cd8358d7'
def git(*a): return subprocess.run(['git', '-c', 'core.quotepath=false', '--no-optional-locks', *a], capture_output=True).stdout.decode(errors='replace')
def lines(text): return {x.strip() for x in text.split('\n') if len(x.strip()) > 14}
def ours():
    found = {p for p in git('diff', '--no-renames', '--name-only', 'HEAD', '--', *ROOTS).split('\n') if p}
    found |= {p for p in git('ls-files', '--others', '--exclude-standard', '--', *ROOTS).split('\n') if p}
    for word in WORDS: found |= set(subprocess.run(['grep', '-rlF', '--include=*.rs', '--include=*.ts', '--include=*.tsx', word, *AREAS], capture_output=True, text=True).stdout.split('\n')) - {''}
    index = os.path.join(STORE, 'index.json')
    if os.path.exists(index): found |= set(json.load(open(index)))
    return sorted(p for p in found if '/target/' not in p and 'node_modules' not in p)
def copy_of(path): return os.path.join(STORE, 'files', path)
def older(paths):
    found = {}
    for commit in git('rev-list', '-12', 'HEAD').split()[1:]:
        for row in git('ls-tree', '-r', commit, '--', *paths).split('\n'):
            if '\t' in row: found.setdefault(row.split('\t', 1)[1], set()).add(row.split()[2])
    for row in git('ls-tree', '-r', 'HEAD', '--', *paths).split('\n'):
        if '\t' in row: found.get(row.split('\t', 1)[1], set()).discard(row.split()[2])
    return found
def blob(data): return hashlib.sha1(b'blob %d\0' % len(data) + data).hexdigest()
def lost():
    index = os.path.join(STORE, 'index.json')
    if not os.path.exists(index): return
    paths = json.load(open(index)); before = older(paths)
    for path in paths:
        kept = copy_of(path)
        if not os.path.exists(path): yield path, -1, 0; continue
        old, new = open(kept, 'rb').read(), open(path, 'rb').read()
        if old == new: continue
        if blob(new) in before.get(path, ()): yield path, len(lines(old.decode(errors='replace')) - lines(new.decode(errors='replace'))), len(lines(old.decode(errors='replace'))); continue
        base = lines(git('show', START + ':' + path)); mine = lines(old.decode(errors='replace')) - base; gone = mine - lines(new.decode(errors='replace'))
        if len(mine) >= 3 and len(gone) >= max(3, .4 * len(mine)): yield path, len(gone), len(mine)
def save():
    bad = {p for p, *_ in lost()}; paths = ours(); count = 0
    for path in paths:
        if path in bad or not os.path.isfile(path): continue
        kept = copy_of(path); os.makedirs(os.path.dirname(kept), exist_ok=True)
        if os.path.exists(kept):
            if open(kept, 'rb').read() == open(path, 'rb').read(): continue
            os.replace(kept, kept + '.before')
        shutil.copy2(path, kept); count += 1
    json.dump([p for p in paths if os.path.exists(copy_of(p))], open(os.path.join(STORE, 'index.json'), 'w'), ensure_ascii=False)
    print(time.strftime('%H:%M:%S'), 'saved', count, 'of', len(paths)); return bad
def clashes():
    try: rows, origin = json.load(open('.cache/f/conflicts.json'))['conflicts'], json.load(open('.cache/f/machine.json'))['originId']
    except (OSError, ValueError, KeyError): print('CLASH ledger unreadable'); return
    mine = {f"{r['atMs']} {r['loserSha256']} {r['path']}": r for r in rows if r.get('loserOrigin') == origin}
    memo = os.path.join(STORE, 'seen-conflicts.json'); seen = set(json.load(open(memo))) if os.path.exists(memo) else None
    for key, row in sorted(mine.items()):
        if seen is not None and key not in seen: print('CLASH', time.strftime('%H:%M:%S', time.localtime(row['atMs'] / 1000)), row.get('reason'), 'won by', row.get('winnerOrigin'), row['loserSha256'][:8], row['path'])
    json.dump(sorted(mine.keys() | (seen or set())), open(memo, 'w'), ensure_ascii=False)
if __name__ == '__main__':
    os.makedirs(STORE, exist_ok=True); mode = sys.argv[1] if len(sys.argv) > 1 else 'check'
    if mode == 'list': print('\n'.join(ours()))
    elif mode == 'accept':
        for path in sys.argv[2:]: os.replace(copy_of(path), copy_of(path) + '.before'); shutil.copy2(path, copy_of(path)); print('accepted', path)
    else:
        if mode == 'save': save()
        clashes()
        for path, gone, mine in lost(): print('LOST', 'file missing' if gone < 0 else f'{gone} of {mine} lines', time.strftime('%H:%M', time.localtime(os.path.getmtime(path))) if gone >= 0 else '', path)
