"""🔎 Check plus-key vectors independently with SQLite."""
import json,pathlib,sqlite3
rows=json.loads(pathlib.Path(__file__).with_name('pdf-plus-policy-cases.json').read_text())
with sqlite3.connect(':memory:') as db:
 for row in rows:
  parts=row['chord'].split('+'); key=parts[-1]
  matched,=db.execute('select ? = ? and ? = ? and ? = ? and ? = ? and ? = 0 and ? = 0', (
   row['key'].lower(), '+' if key=='plus' else key.lower(), int(row['shift']), int('shift' in parts),
   int(row['ctrl']), int('mod' in parts or 'ctrl' in parts), int(row['meta']), int('meta' in parts),int(row['alt']),int(row['editable']))).fetchone()
  assert bool(matched)==row['match'],row['id']
print(f'{len(rows)} independent SQLite plus-key vectors passed')
