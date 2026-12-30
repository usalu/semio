import json, pathlib, sqlite3
r=json.loads(pathlib.Path(__file__).with_name('bim-dxf-block-retire.json').read_text())
db=sqlite3.connect(':memory:')
db.execute('create table blocks(id integer primary key, paths integer not null)')
db.executemany('insert into blocks values (?,?)',[(x['id'],x['paths']) for x in r['blocks']])
for remaining, done in zip(r['remaining'],r['done'],strict=True):
    block=db.execute('select id,paths from blocks order by id desc limit 1').fetchone()
    if block is None:
        actual_done=True
    elif block[1]>0:
        db.execute('update blocks set paths=paths-1 where id=?',(block[0],)); actual_done=False
    else:
        db.execute('delete from blocks where id=?',(block[0],)); actual_done=False
    assert db.execute('select coalesce(sum(paths),0) from blocks').fetchone()[0]==remaining
    assert actual_done is done
print('SQLite one-unit cleanup oracle passed')
