#!/usr/bin/env python3
"""🌳️ Audit the Draw panel source anchors and a separate SQLite visible-row law."""
import json
import sqlite3
from pathlib import Path
root=Path(__file__).parent
fixture=json.loads((root/'draw-visible-range-adapter-law.json').read_text())
base=Path('✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing')
panel=next(base.rglob('📌️panels/🗂️layers/🦀️.rs')).read_text()
adapter=(root/'draw-visible-range-adapter.DRAFT.rs').read_text()
assert 'let row_id = base.id.to_string()' in panel
assert '.granularity(ui_key(DRAWING_INTERACTION_GRANULARITY' in panel
assert 'tree_window_indexed_item(windows, item, &row_id, true, group.children.len()' in panel
assert 'tree_window_indexed_item(windows, item, &row_id, false, boolean.children.len()' in panel
start=panel.index('fn boolean_child_item(');end=panel.index('fn empty_row(',start)
assert '.granularity(' not in panel[start:end]
assert 'DrawingLayerNode::Group(_) => open(&self.ancestors, id, true)' in adapter
assert 'DrawingLayerNode::Boolean(_) => false' in adapter
assert 'section: "drawing-play-layers"' in adapter
con=sqlite3.connect(':memory:')
con.execute('CREATE TABLE nodes(path TEXT PRIMARY KEY, parent TEXT, ordinal INTEGER, kind TEXT)')
con.executemany('INSERT INTO nodes VALUES (:path,:parent,:ordinal,:kind)',fixture['rows'])
con.execute('CREATE TABLE disclosure(path TEXT PRIMARY KEY, opened INTEGER)')
sql="""WITH RECURSIVE visible(path,kind,ordering) AS (
 SELECT path,kind,printf('%06d',ordinal) FROM nodes WHERE parent IS NULL
 UNION ALL
 SELECT n.path,n.kind,v.ordering||'/'||printf('%06d',n.ordinal)
 FROM nodes n JOIN visible v ON n.parent=v.path
 LEFT JOIN disclosure d ON d.path=v.path
 WHERE v.kind='group' AND COALESCE(d.opened,1)=1
) SELECT path FROM visible WHERE kind!='operand' ORDER BY ordering"""
for case in fixture['cases']:
 con.execute('DELETE FROM disclosure')
 con.executemany('INSERT INTO disclosure VALUES (?,?)',[(key,int(value)) for key,value in case['open'].items()])
 actual=[row[0] for row in con.execute(sql)]
 assert actual==case['expected'],(case['name'],actual)
print(f"Draw source anchors and SQLite law: {len(fixture['cases'])} cases passed; Rust draft not executed")
