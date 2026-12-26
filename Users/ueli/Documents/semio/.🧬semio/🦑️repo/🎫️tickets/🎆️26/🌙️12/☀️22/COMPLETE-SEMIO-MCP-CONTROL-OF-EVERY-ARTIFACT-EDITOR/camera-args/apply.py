#!/usr/bin/env python3
"""🎥️ `setCamera` declares its camera in the thirteen editors whose handlers read the call by hand: python3 apply.py
[--root <tree>] [--check] (safe to run twice). Run `args-declare/apply.py` as well: it generates the shared declarations."""
import glob, os, re, sys

args = sys.argv[1:]
os.chdir(args[args.index('--root') + 1] if '--root' in args else '/Users/ueli/Documents/semio')
P = '✏️s/🔌️plugins/'
ARG = 'semio_plugin::ActionArgDef::shared("{}")'
# artifact folder -> shared declarations the handler reads
EDITORS = {
    '🧱️block/🗿️artifacts/🧊️3d': ['position.vector3', 'target.vector3', 'zoom.number'],
    '📐️cad/🗿️artifacts/📐️cad': ['camera.cadCamera'],
    '🌍️gis/🗿️artifacts/🗺️gismap': ['camera.any'],
    '💠️lowpoly/🗿️artifacts/💠️lowpoly': ['camera.perspective'],
    '🧩️puzzle/🗿️artifacts/◻️2d': ['camera.viewport2d'],
    '🧩️puzzle/🗿️artifacts/🧊️3d': ['camera.orbit'],
    '🧩️puzzle/🗿️artifacts/🖐️5d': ['camera.cameraPose'],
    '🏙️bim/🗿️artifacts/🏢️model': ['camera.cameraPose'],
    '🌍️gis/🗿️artifacts/🏔️gisterrain': ['camera.any'],
    '🗒️note/🗿️artifacts/🗒️note': ['camera.viewport2d'],
    '✒️writer/🗿️artifacts/✒️writer': ['camera.viewport2d'],
    '🖍️draw/🗿️artifacts/🖍️drawing': ['camera.viewport2d'],
    '📸️remodel/🗿️artifacts/📸️remodeling': ['camera.orbit'],
}
writes, problems = {}, []
for folder, keys in EDITORS.items():
    rows = ', '.join(ARG.format(key) for key in keys)
    files = [path for path in glob.glob(P + folder + '/**/✏️editor/**/🦀️.rs', recursive=True) if '🧪️' not in path]
    texts = {path: open(path, encoding='utf-8').read() for path in files}
    if any(re.search(r'(action_args\("setCamera"|"setCamera" => vec!\[semio_plugin)', text) for text in texts.values()):
        continue
    if 'bim' in folder:
        hits = [(path, m) for path, text in texts.items() for m in re.finditer(r'fn bim_action_args\(id: &str\)[^\n]*\n(?:.*\n)*?    match id \{\n', text)]
        build = lambda text, m: text[:m.end()] + f'        "setCamera" => vec![{rows}],\n' + text[m.end():]
    else:
        hits = [(path, m) for path, text in texts.items() for m in re.finditer(r'\n([ \t]*)\.action_interactive_job\(\s*"setCamera"', text)]
        build = lambda text, m: text[:m.start()] + f'\n{m.group(1)}.action_args("setCamera", vec![{rows}])' + text[m.start():]
        if not hits and 'gisterrain' in folder:
            hits = [(path, m) for path, text in texts.items() for m in re.finditer(r'\n([ \t]*)editor\n([ \t]*)\.keybinding\("mod\+z"', text)]
            build = lambda text, m: text[:m.start()] + f'\n{m.group(1)}editor\n{m.group(2)}.action_args("setCamera", vec![{rows}])\n{m.group(2)}.keybinding("mod+z"' + text[m.end():]
    if len(hits) < 1:
        problems.append(f'{folder}: no anchor')
        continue
    path, match = hits[0]
    writes[path] = build(texts[path], match)
# by hand: actions whose manifest has no anchor the general script knows, and arguments only their args bridge reads
BIM = P + '🏙️bim/🗿️artifacts/🏢️model/'
for path in glob.glob(BIM + '**/✏️editor/📋️manifest/🦀️.rs', recursive=True):
    text = writes.get(path) or open(path, encoding='utf-8').read()
    if '"exportScheduleCsv" => vec![semio_plugin' not in text:
        marker = '    match id {\n'
        start = text.index('fn bim_action_args(id: &str)')
        at = text.index(marker, start) + len(marker)
        writes[path] = text[:at] + '        "exportModel" | "exportSheets" => vec![semio_plugin::ActionArgDef::shared("format.text")],\n        "exportScheduleCsv" => vec![semio_plugin::ActionArgDef::shared("id.text")],\n' + text[at:]
ADD = 'semio_plugin::ActionArgDef::shared("machineId.text"), semio_plugin::ActionArgDef::shared("capabilityId.text"), '
for path in glob.glob(P + '🏭️process/🗿️artifacts/🧊️process3d/**/✏️editor/**/🦀️.rs', recursive=True):
    text = writes.get(path) or open(path, encoding='utf-8').read()
    match = re.search(r'\.action_args\(\s*"addStep"\s*,\s*vec!\[', text)
    if match and 'shared("machineId.text")' not in text:
        writes[path] = text[:match.end()] + ADD + text[match.end():]
if '--check' in args:
    sys.exit('not applied: ' + ', '.join(writes) if writes or problems else None)
for path, text in writes.items():
    open(path, 'w', encoding='utf-8').write(text)
print(len(writes), 'files written', problems)
