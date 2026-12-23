"""Resolves the known conflicts of the rebase and removes the conflicts folder; anything else fails. Usage: resolve.py <stage> <rebase log>"""
import hashlib, json, os, re, shutil, sys

S, LOG = sys.argv[1:3]
CLIPBOARD = '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📋️clipboard/🦀️.rs'

def clipboard(mine, base, live):
    assert '.with_ui_locale(' in mine and 'document.children=request.children.clone();' in live
    return mine.replace('let document=', 'let mut document=', 1) + '\n'.join(l for l in live.split('\n') if 'document.children=' in l) + '\n'

KNOWN = {CLIPBOARD: clipboard}
open_ = [l.split(None, 2)[2] for l in open(LOG, encoding='utf-8').read().splitlines() if l.startswith('CONFLICT')]
record = json.load(open(S + '/stage.json', encoding='utf-8'))
for path in open_:
    if path not in KNOWN:
        sys.exit(f'open conflict: {path} (see {S}/conflicts)')
    text = open(f'{S}/conflicts/{path}', encoding='utf-8', newline='').read()
    hunk = re.compile(r'(?ms)^<<<<<<< [^\n]*\n(.*?)^\|\|\|\|\|\|\| [^\n]*\n(.*?)^=======\r?\n(.*?)^>>>>>>> [^\n]*\n')
    merged, count = hunk.subn(lambda m: KNOWN[path](*m.groups()), text)
    assert count == 1, (path, count)
    open(f'{S}/tree/{path}', 'w', encoding='utf-8', newline='').write(merged)
    live = open(path, 'rb').read()
    open(f'{S}/base/{path}', 'wb').write(live)
    record['bases'][path] = hashlib.sha256(live).hexdigest()
    print('resolved', path)
shutil.rmtree(S + '/conflicts', ignore_errors=True)
json.dump(record, open(S + '/stage.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
