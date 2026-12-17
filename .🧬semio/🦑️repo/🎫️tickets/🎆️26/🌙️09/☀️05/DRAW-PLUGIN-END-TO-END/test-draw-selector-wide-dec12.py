"""🧪 Replay the funded selector and real preparation against an independent SQLite oracle."""

import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys

ticket, scene, stage = (Path(arg).resolve() for arg in sys.argv[1:4])
out = ticket / '🗑️generated' / 'selector-wide'
out.mkdir(exist_ok=True)

fixture = scene.parent.parent / '🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json'
inputs = {row['name']: row['document'] for row in json.loads(fixture.read_text())}
doc = inputs['actual traced geometry is a Boolean operand']
trace, cut, boolean = doc['layers']
image = inputs['affine image selection']['layers'][0]
doc['assets']['paint'] = doc['assets']['source']
doc['assets']['unused'] = doc['assets']['source']

def named(layer, name, **fields):
    """🏷️ Give a fixture layer a distinct authored identifier."""
    return {**layer, 'id': name, 'name': name, **fields}

def group(name, visible, children):
    """🪆 Place authored children in a group with the identity transform."""
    common = {key: trace[key] for key in ('locked', 'opacity', 'blendMode', 'transform', 'attributes')}
    return named(common, name, kind='group', visible=visible, isolation=False, children=children)

def fillers(prefix, count):
    """📚 Cross paged-list boundaries with names that share a long prefix."""
    return [named(trace, f'{prefix}-{index:03d}', visible=False) for index in range(count)]

inner = group('nested-hidden-source', True, [
    *fillers('inner-trace', 41), named(trace, 'selected-hidden-trace', visible=True),
    *fillers('inner-tail', 7),
])
outer = group('hidden-source', False, [
    *fillers('middle-trace', 35), inner, named(image, 'hidden-image', imageKey='unused', visible=True),
    *fillers('middle-tail', 6),
])
doc['layers'] = [
    *fillers('root-trace', 73), outer, *fillers('root-tail', 9),
    cut, named(image, 'visible-image', imageKey='paint', visible=True),
    {**boolean, 'children': ['selected-hidden-trace', cut['id']]},
]

sql = """
WITH RECURSIVE tree(path, node) AS (
    SELECT printf('%08d', key), value FROM json_each(:document, '$.layers')
    UNION ALL
    SELECT tree.path || '/' || printf('%08d', child.key), child.value
      FROM tree, json_each(tree.node, '$.children') AS child
     WHERE json_extract(tree.node, '$.kind') = 'group'
), ordered AS (
    SELECT path, node, row_number() OVER (ORDER BY path) - 1 AS ordinal FROM tree
)
SELECT ordinal + 1 + (SELECT count(*) FROM tree WHERE tree.path LIKE ordered.path || '/%'),
       json_extract(node, '$.id') = 'selected-hidden-trace'
  FROM ordered ORDER BY ordinal
"""
document = json.dumps(doc, ensure_ascii=False)
(out / 'document.json').write_text(document)
with sqlite3.connect(':memory:') as db:
    rows = db.execute(sql, {'document': document}).fetchall()
    assets = [key for (key,) in db.execute(
        "SELECT key FROM json_each(?, '$.assets') WHERE key IN ('source', 'paint') ORDER BY id",
        (document,),
    )]
assert len(rows) == 178, len(rows)
assert sum(keep for _, keep in rows) == 1
(out / 'expected.json').write_text(json.dumps(rows))
(out / 'assets.json').write_text(json.dumps(assets))

replay = (ticket / 'test-draw-funded-preorder-scene-dec12.py').read_text()
replay = replay.replace("out = generated/'preorder-joint'", f"out = Path({str(out)!r})")
marker = "subprocess.run([sys.executable, '-c', run], check=True)"
assert replay.count(marker) == 1
extra = (ticket / 'test-draw-selector-wide-dec12.rs').read_text().replace('ORACLE', str(out)).replace('FIXTURE', str(fixture))
if os.environ.get('DRAW_JOINT_SVG_STAGE'):
    close = '            funds.close_owned(plan);'
    assert extra.count(close) == 1
    extra = extra.replace(close, '            export_resolved_svg(plan, cap, &mut funds);')
    extra += (ticket / 'test-draw-selector-svg-dec12.rs').read_text().replace('SVG_OUTPUT', str(out))
extra_marker = "with (out/'selector.rs').open('a') as f: f.write(test)"
augment = f"test = test.rstrip()[:-1] + {extra!r} + '\\n}}\\n'\n{extra_marker}"
dependencies = "for key, pattern in ["
replay = replay.replace(
    marker,
    f"assert run.count({dependencies!r}) == 1\n"
    f"run = run.replace({dependencies!r}, {dependencies + repr(('semio_framework_pixels', 'semio-framework-pixels/*/out/*.rmeta')) + ','!r})\n"
    f"{marker}",
)
replay = replay.replace(marker, f"assert run.count({extra_marker!r}) == 1\nrun = run.replace({extra_marker!r}, {augment!r})\n{marker}")
result = subprocess.run(
    [sys.executable, '-c', replay, str(ticket), str(scene), str(stage)],
    env={**os.environ, 'RUST_MIN_STACK': os.environ.get('RUST_MIN_STACK', '8388608'),
         'PYTHONPATH': str(ticket), 'PYTHONDONTWRITEBYTECODE': '1'},
)
sys.exit(result.returncode)
