import json, pathlib, sqlite3
root=pathlib.Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/✍️authoring/')
cases=json.loads((root/'🧪️choice-values.json').read_text())['cases']
for case in cases:
    db=sqlite3.connect(':memory:');db.execute('create table option_value(v text)');db.executemany('insert into option_value values(?)',[(v,) for v in case['options']])
    multi=bool(case['flags'] & (1<<21));editable=bool(case['flags'] & (1<<17)) and bool(case['flags'] & (1<<18))
    raw=case['value'];selected=[p.strip() for p in raw.split(',') if p.strip()] if multi else ([raw] if raw else [])
    valid=editable or all(db.execute('select exists(select 1 from option_value where v=? collate binary)',(v,)).fetchone()[0] for v in selected)
    assert valid != case.get('error',False),case
    if valid: assert selected==case['expected'],case
    db.close()
print(f'{len(cases)} independent SQLite choice cases passed')
