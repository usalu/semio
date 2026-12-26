#!/usr/bin/env python3
"""🗂️ The six file-picking commands name their import command (`ActionArgDef::file_pick`): python3 apply.py [--root <tree>]
[--check] (safe to run twice). After `file-argument/apply.py`, which declares the constructor."""
import glob, os, re, sys

args = sys.argv[1:]
os.chdir(args[args.index('--root') + 1] if '--root' in args else '/Users/ueli/Documents/semio')
P = '✏️s/🔌️plugins/'
MIB16 = 16_777_216
# artifact folder, picker, import command, accept, byte limit, read as text
PICKERS = [
    ('🖍️draw/🗿️artifacts/🖍️drawing', 'importSvg', 'importSvg', ['image/svg+xml', '.svg'], MIB16, True),
    ('🖍️draw/🗿️artifacts/🖍️drawing', 'importImage', 'importImage', ['image/png', 'image/jpeg', '.png', '.jpg', '.jpeg'], MIB16, False),
    ('🖨️raster/🗿️artifacts/🖨️raster', 'importPng', 'importPngFile', ['image/png', '.png'], 3 * 1024 * 1024 - 1024, False),
    ('🪐️space/🗿️artifacts/🏠️home', 'importSpace', 'importSpace', ['.os'], MIB16, True),
    ('📸️remodel/🗿️artifacts/📸️remodeling', 'importFrames', 'importFramePayload', ['image/png', 'image/jpeg', 'video/mp4', 'video/quicktime', 'video/webm', 'video/x-msvideo', '.png', '.jpg', '.jpeg', '.mp4', '.mov', '.webm', '.avi'], 89_478_512, False),
    ('🌀️procedural/🗿️artifacts/🧊️generation3d', 'importDocumentRequest', 'importDocument', ['application/json', '.json'], MIB16, False),
]
writes, problems = {}, []
for folder, picker, command, accept, maximum, text_read in PICKERS:
    files = [path for path in glob.glob(P + folder + '/**/*.rs', recursive=True) if '🧪️' not in path]
    texts = {path: writes.get(path) or open(path, encoding='utf-8').read() for path in files}
    if any(re.search(r'"%s",\s*semio_plugin::ActionArgDef::file_pick' % picker, body) for body in texts.values()):
        continue
    if not any('"%s"' % picker in body for body in texts.values()):
        continue
    hits = [(path, m) for path, body in texts.items() for m in re.finditer(r'\n([ \t]*)\.action_interactive_job\(\s*"%s"' % picker, body)]
    if not hits:
        problems.append(f'{folder} {picker}: no anchor')
        continue
    path, match = hits[0]
    listed = ', '.join('"%s"' % entry for entry in accept)
    line = f'\n{match.group(1)}.command_args("{picker}", semio_plugin::ActionArgDef::file_pick("{command}", &[{listed}], {maximum}, {"true" if text_read else "false"}))'
    writes[path] = texts[path][:match.start()] + line + texts[path][match.start():]
if '--check' in args:
    sys.exit('not applied: ' + ', '.join(writes) if writes or problems else None)
for path, body in writes.items():
    open(path, 'w', encoding='utf-8').write(body)
print(len(writes), 'files written', problems)
