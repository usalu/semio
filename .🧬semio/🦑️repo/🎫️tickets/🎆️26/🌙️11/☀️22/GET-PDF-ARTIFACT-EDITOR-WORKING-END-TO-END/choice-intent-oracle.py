import json,sqlite3,pathlib
cases=json.loads(pathlib.Path(__file__).with_name('choice-intent-vectors.json').read_text())['cases']
for c in cases:
    db=sqlite3.connect(':memory:');db.executescript('create table option_value(v text);create table current_value(ordinal integer,v text);insert into current_value values(0,"old");create table journal(action text,value text);');db.executemany('insert into option_value values(?)',[(v,) for v in c['options']]);db.commit()
    action='set-form-choice';event={'action':action,'object':'place','values':[c['value']] if c['intent']=='select' else []}
    wire=json.loads(json.dumps(event,ensure_ascii=False));assert wire==event
    v=wire['values'][0] if wire['values'] else None;valid=not c.get('readonly') and (c['intent']=='clear' or c.get('editable') or db.execute('select exists(select 1 from option_value where v=? collate binary)',(v,)).fetchone()[0])
    if valid:
        with db:
            db.execute('delete from current_value')
            if c['intent']=='select':db.execute('insert into current_value values(0,?)',(v,))
            db.execute('insert into journal values(?,?)',(action,v))
        got=[r[0] for r in db.execute('select v from current_value order by ordinal')];assert got==c['expected'],c
    else:
        assert c.get('refuse') and db.execute('select v from current_value').fetchone()==('old',) and db.execute('select count(*) from journal').fetchone()[0]==0,c
    db.close()
print(f'{len(cases)} independent SQLite intent and atomic refusal cases passed')
