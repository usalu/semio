"""🔎 Test the nine reduced scalar laws using SQLite constraints and transactions."""
import json, sqlite3
from pathlib import Path
fixture=json.loads((Path(__file__).parent/'optics-pv-scalar.fixture.json').read_text())
def connection(op):
    db=sqlite3.connect(':memory:')
    if op['collection']=='glazing_materials': constraint="typeof(value) in ('real','integer') and value>=0 and value<=1"
    elif op['field']=='faiman_heat_loss_constant_w_m2k': constraint="typeof(value) in ('real','integer') and value>0"
    elif op['field']=='faiman_heat_loss_wind_w_s_m3k': constraint="typeof(value) in ('real','integer') and value>=0"
    elif op['field']=='temperature_coefficient': constraint="typeof(value) in ('real','integer')"
    elif op['field']=='mounting': constraint="value in ('OpenRack','CloseRoof','InsulatedBack')"
    else: raise AssertionError('unrecognized field')
    db.execute(f'create table target(id integer primary key,value not null check({constraint}),other text not null)')
    db.execute('insert into target values (7,?,?)',(op['before'],'retained'))
    db.execute('insert into target values (8,?,?)',(op['before'],'other row'))
    db.commit()
    return db

def apply(db, target, value):
    before=db.execute('select id,value,other from target order by id').fetchall()
    row=db.execute('select value from target where id=?',(target,)).fetchone()
    if row is None: return 'mutation.target-missing',before,[]
    if row[0]==value: return 'mutation.no-op',before,[]
    try:
        db.execute('update target set value=? where id=?',(value,target))
        after=db.execute('select id,value,other from target order by id').fetchall()
        db.rollback()
        return 'applied',after,[(target,value)]
    except sqlite3.IntegrityError:
        db.rollback()
        return 'mutation.invariant',before,[]

count=0
for op in fixture['operations']:
    db=connection(op)
    code,after,diff=apply(db,7,op['changed'])
    assert code=='applied' and after==[(7,op['changed'],'retained'),(8,op['before'],'other row')] and diff==[(7,op['changed'])]
    code,after,diff=apply(db,7,op['before'])
    assert code=='mutation.no-op' and after==[(7,op['before'],'retained'),(8,op['before'],'other row')] and not diff
    code,after,diff=apply(db,999,op['changed'])
    assert code=='mutation.target-missing' and after==[(7,op['before'],'retained'),(8,op['before'],'other row')] and not diff
    count+=3
    if op['invalid'] is not None and op['field']!='mounting':
        code,after,diff=apply(db,7,op['invalid'])
        assert code=='mutation.invariant' and after==[(7,op['before'],'retained'),(8,op['before'],'other row')] and not diff
        count+=1
    db.close()
print(f'PASS {len(fixture["operations"])} fields and {count} independent SQLite scalar laws')
