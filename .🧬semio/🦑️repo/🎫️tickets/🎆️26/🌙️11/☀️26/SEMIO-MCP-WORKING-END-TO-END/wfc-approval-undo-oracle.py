import base64, json, sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
fixture = json.loads((root / '✏️s/🧑‍💻dev/🤝️mcp-client-e2e/🧫️initial-artifact.json').read_text())
descriptor = json.loads((root / '🌎️hub/🧩️compositions/🀄️wfc/🧩️component/🔣️.json').read_text())
service = [x for x in descriptor['contributions']['inferenceServices'] if x['inferenceSchema'] == 's.wfc.bitmap.solve']
assert len(service) == 1
assert (service[0]['owner'], service[0]['artifactKind'], service[0]['inferenceSchemaVersion'], service[0]['payload']['commit']['action']) == ('wfc', 's.wfc.bitmap', 1, 'pin-solution')
db = sqlite3.connect(':memory:')
db.execute('create table solved(x integer, y integer, color integer)')
problem = fixture['solve']; result = fixture['result']
indices = base64.b64decode(result['pixels'], validate=True)
width = problem['output']['width']; height = problem['output']['height']
assert len(indices) == width * height and not result['contradiction'] and problem['pinned'] == []
db.executemany('insert into solved values (?,?,?)', [(i % width, i // width, color) for i, color in enumerate(indices)])
assert db.execute('select x,y,color from solved order by y,x').fetchall() == [(0, 0, 0)]
assert all(color < len(problem['input']['palette']) for color in indices)
print('SQLite: declared WFC commit and the 1x1 fixture pin passed')
