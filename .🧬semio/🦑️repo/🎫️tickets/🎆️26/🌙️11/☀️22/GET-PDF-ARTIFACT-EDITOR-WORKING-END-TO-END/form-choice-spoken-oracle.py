import json,pathlib,sqlite3
a=json.loads(pathlib.Path(__file__).with_name('form-choice-spoken-vectors.json').read_text());db=sqlite3.connect(':memory:')
for c in a:
 expected=db.execute("select case when ?='radio' then case when ? then 'true' else 'false' end when ?='en' then case when ? then 'Selected' else 'Not selected' end else case when ? then 'Ausgewählt' else 'Nicht ausgewählt' end end",(c['mode'],c['selected'],c['locale'],c['selected'],c['selected'])).fetchone()[0]
 assert (c['value']==expected)==c['valid']
print('independent SQLite spoken-state cases:',len(a))
