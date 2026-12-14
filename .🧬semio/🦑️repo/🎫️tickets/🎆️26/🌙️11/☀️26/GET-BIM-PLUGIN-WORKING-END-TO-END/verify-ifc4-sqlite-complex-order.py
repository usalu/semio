import sqlite3
db=sqlite3.connect(':memory:')
db.executescript('create table component(id integer primary key, entity integer, ordinal integer, class text);create table argument(id integer primary key, entity integer, component integer, ordinal integer, value text);')
db.executemany('insert into component values(?,?,?,?)',[(42,10,1,'IFCB'),(41,10,0,'IFCA'),(43,11,0,'IFCC')])
db.executemany('insert into argument values(?,?,?,?,?)',[(51,None,41,0,'A0'),(52,None,42,0,'B0'),(53,None,42,1,'B1')])
rows=db.execute('select id,ordinal,class from component where entity=10 order by ordinal').fetchall()
assert rows==[(41,0,'IFCA'),(42,1,'IFCB')]
assert [r[0] for r in db.execute('select value from argument where component=42 and entity is null order by ordinal')]==['B0','B1']
assert db.execute('select count(*) from argument where entity=10 and component is null').fetchone()==(0,)
print('PASS: SQLite ordered complex components and distinct component-owned argument relation')

db.execute('create table value_cells(id integer primary key, kind text, value text)')
db.executemany('insert into value_cells values(?,?,?)',[(1,'string','Alpha'),(2,'unset',None),(3,'integer','17')])
observed=db.execute('select kind,value from value_cells order by id').fetchall()
assert observed==[('string','Alpha'),('unset',None),('integer','17')]
print('PASS: complex value sequence retains string, unset, integer kinds')

db.execute('create table entity_ids(rowid integer primary key, ifc_id integer)')
db.executemany('insert into entity_ids values(?,?)',[(8,100),(9,101)])
def resolved(word,related):
 rows=db.execute('select rowid from entity_ids where ifc_id=?',(word,)).fetchall()
 return len(rows)==1 and rows[0][0]==related if related is not None else len(rows)==0
assert resolved(100,8) and resolved(999,None) and not resolved(100,None) and not resolved(999,8)
db.execute('insert into entity_ids values(10,100)')
assert not resolved(100,8)
print('PASS: complex reference resolution, unresolved and duplicate guards')

db.execute('create table primary_component(entity integer primary key, class text)')
db.execute('insert into primary_component values(10,\'IFCPRIMARY\')')
merged=db.execute('select class from (select -1 as ordinal,class from primary_component where entity=10 union all select ordinal,class from component where entity=10) order by ordinal').fetchall()
assert merged==[('IFCPRIMARY',),('IFCA',),('IFCB',)]
print('PASS: primary precedes all ordered complex components')

db.execute('create table indexed_rows(ordinal integer primary key, ifc_id integer unique, kind text)')
db.executemany('insert into indexed_rows values(?,?,?)',[(0,100,'simple'),(1,101,'complex')])
assert db.execute('select ifc_id,kind from indexed_rows order by ordinal').fetchall()==[(100,'simple'),(101,'complex')]
try:
 db.execute('insert into indexed_rows values(2,100,\'complex\')')
 raise AssertionError('duplicate accepted')
except sqlite3.IntegrityError:
 pass
print('PASS: indexed mixed row order and cross-kind duplicate rejection')

db.execute('create table proposed_index(ifc_id integer primary key, ordinal integer unique)')
db.executemany('insert into proposed_index values(?,?)',[(100,0),(101,1)])
def certified():
 count=db.execute('select count(*) from indexed_rows').fetchone()[0]
 matched=db.execute('select count(*) from indexed_rows r join proposed_index i on r.ifc_id=i.ifc_id and r.ordinal=i.ordinal').fetchone()[0]
 return count==matched==db.execute('select count(*) from proposed_index').fetchone()[0]
assert certified()
db.execute('delete from proposed_index')
db.executemany('insert into proposed_index values(?,?)',[(100,1),(101,0)])
assert not certified()
print('PASS: model index certification rejects equal-size swapped mappings')
