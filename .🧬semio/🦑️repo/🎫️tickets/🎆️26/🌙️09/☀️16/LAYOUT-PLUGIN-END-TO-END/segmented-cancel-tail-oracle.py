import base64, json, pathlib, sqlite3
p = pathlib.Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚪️host-io/📤️segmented-download/🧪️tests/cancel-tail.json')
f = json.loads(p.read_text())
assert list(base64.b64decode(f['encoded'], validate=True)) == f['decoded']
db = sqlite3.connect(':memory:')
rows = db.execute("select 'write' union all select case when ? then 'abort' else 'close' end", (1,)).fetchall()
assert [r[0] for r in rows] == f['calls']
print('Python base64 and SQLite cancellation oracle passed')
