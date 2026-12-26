#!/usr/bin/env python3
"""🔎️ `combineBoolean` names an id the drawing does not hold (`drawing.layer.unknown`, answered NOT_FOUND) before it counts
the selection: python3 apply.py --root <tree> [--check] (safe to run twice; live and build copy)."""
import os, sys

args = sys.argv[1:]
os.chdir(args[args.index('--root') + 1] if '--root' in args else '/Users/ueli/Documents/semio')
A = '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/'
COMMAND = A + '✏️editor/🎮️commands/🔀️combine-boolean/🦀️.rs'
NOTICES = A + '🧬️schema/📢️fault-notices/🦀️.rs'
ANCHOR = '    if ids.len()<2 || unique.len()!=ids.len() {'
CHECK = '    if let Some(id)=ids.iter().find(|id|find_drawing_layer(document,id).is_none()) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("drawing.layer.unknown"),format!("The drawing holds no layer `{id}`. / Die Zeichnung enthält keine Ebene `{id}`.")));}\n'
ROW_ANCHOR = '            ("drawing.layer.rename-one", '
ROW = '            ("drawing.layer.unknown", LocalizedLabel::native("The drawing holds no such layer.", "Die Zeichnung enthält keine solche Ebene.")),\n'
writes = {}
text = open(COMMAND, encoding='utf-8').read()
if 'drawing.layer.unknown' not in text:
    if text.count(ANCHOR) != 1:
        sys.exit(f'{COMMAND}: {text.count(ANCHOR)} anchors')
    writes[COMMAND] = text.replace(ANCHOR, CHECK + ANCHOR)
notices = open(NOTICES, encoding='utf-8').read() if os.path.exists(NOTICES) else ''
if ROW_ANCHOR in notices and '("drawing.layer.unknown"' not in notices:
    writes[NOTICES] = notices.replace(ROW_ANCHOR, ROW + ROW_ANCHOR, 1)
if '--check' in args:
    sys.exit('not applied: ' + ', '.join(writes) if writes else None)
for path, value in writes.items():
    open(path, 'w', encoding='utf-8').write(value)
    print('wrote', path)
print(len(writes), 'files written')
