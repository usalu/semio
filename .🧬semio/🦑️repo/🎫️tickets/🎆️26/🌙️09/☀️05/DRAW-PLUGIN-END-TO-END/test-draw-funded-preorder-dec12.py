"""🧪️ Compare the native funded preorder against a recursive SQLite tree traversal."""
from pathlib import Path
import json
import os
import sqlite3
import subprocess
import sys
import zipfile

ticket, scene, stage = map(Path, sys.argv[1:4])
generated = ticket / '🗑️generated'
output = generated / 'preorder-proof'
output.mkdir(exist_ok=True)
recipe = json.loads((ticket / 'draw-funded-preorder-dec12.json').read_text())
fixture = next(row['document'] for row in json.loads(
    (scene.parent.parent / '🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json').read_text()
) if row['name'] == 'actual traced geometry is a Boolean operand')
leaf = fixture['layers'][1]
rows = []
def layer_list(parent, level):
    layers = []
    for sibling in range(recipe['widths'][level]):
        key = f'{level}-{sibling}'
        group = level < len(recipe['groupPositions']) and sibling == recipe['groupPositions'][level]
        visible = level != recipe['hiddenLevel'] or not group
        rows.append((key, parent, sibling, int(visible), int(group)))
        layer = {**leaf, 'id':key, 'name':key, 'visible':visible}
        if group:
            layer.update(kind='group', isolation=False, children=layer_list(key, level+1))
        layers.append(layer)
    return layers

fixture['layers'] = layer_list('', 0)
fixture['assets'] = {}
with sqlite3.connect(':memory:') as oracle:
    oracle.execute('create table layers (id text, parent text, sibling integer, visible integer, grouped integer)')
    oracle.executemany('insert into layers values (?, ?, ?, ?, ?)', rows)
    expected = list(oracle.execute("""
      with recursive tree(id, path, visible, parent, sibling, depth, grouped) as (
        select id, printf('%08d', sibling), visible, parent, sibling, 1, grouped
        from layers where parent=''
        union all
        select layers.id, tree.path || '/' || printf('%08d', layers.sibling),
          tree.visible and layers.visible, layers.parent, layers.sibling, tree.depth + 1, layers.grouped
        from layers join tree on layers.parent = tree.id
      )
      select id, parent, sibling, depth, visible, grouped,
        (select count(*) from tree child where child.path like tree.path || '/%')
      from tree order by path
    """))
(output / 'tree.json').write_text(json.dumps(fixture))
(output / 'expected.json').write_text(json.dumps(expected))
with zipfile.ZipFile(stage) as input_zip:
    entry, = [name for name in input_zip.namelist() if name.endswith('preorder.rs')]
    (output / 'walk.rs').write_bytes(input_zip.read(entry))
source = (ticket / 'test-draw-funded-preorder-dec12.rs').read_text().replace('PROOF_DIR', str(output.resolve()))
response = generated / 'trace-selector-check/funded-deps.rsp'
rustc = Path('.cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc')
scene_artifact, = Path('.cache/b/r/m/u/l/p43afb/debug/build/semio-s-artifact-draw-drawing-scene').glob('*/out/*.rlib')
scene_link = [value for part in (scene_artifact.with_suffix('.rmeta'), scene_artifact) for value in ('--extern', 'semio_s_artifact_draw_drawing_scene=' + str(part.resolve()))]
binary = output / 'preorder-test'
subprocess.run([str(rustc), '--test', '--edition=2024', '-A', 'warnings', '-C', 'debuginfo=0',
    '-o', str(binary), '@'+str(response), *scene_link, '-'], text=True, input=source, check=True,
    env={**os.environ,'TMPDIR':str(output.resolve())})
subprocess.run([str(binary), '--nocapture'], check=True)
