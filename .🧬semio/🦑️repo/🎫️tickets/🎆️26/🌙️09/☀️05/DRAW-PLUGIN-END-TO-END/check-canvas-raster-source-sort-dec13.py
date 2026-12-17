"""🧪 Verify bounded raster key ordering against SQLite's binary collation."""
from pathlib import Path
import json,sqlite3,subprocess,sys
ticket=Path(__file__).resolve().parent;out=ticket/'🗑️generated';cases=json.loads((ticket/'canvas-raster-source-sort-cases-dec13.json').read_text())
with sqlite3.connect(':memory:') as db:
    db.execute('create table keys(value text collate binary)')
    for row in cases:
        db.execute('delete from keys');db.executemany('insert into keys values (?)',[(v,) for v in row['keys']]);assert [r[0] for r in db.execute('select value from keys order by value collate binary')]==row['sorted'];assert (len(set(row['keys']))!=len(row['keys']))==row['duplicate']
print('SQLite',sqlite3.sqlite_version,'matched binary ordering',flush=True)
lit=lambda s:json.dumps(s,ensure_ascii=False)
rows=[]
for row in cases:rows.append('(&['+','.join(map(lit,row['keys']))+'],&['+','.join(map(lit,row['sorted']))+'],'+str(row['duplicate']).lower()+')')
source='mod canvas_raster_source_sort {\n'+(ticket/'canvas-raster-source-sort-dec13.rs').read_text()+'\n}\nconst CASES:&[(&[&str],&[&str],bool)]=&['+','.join(rows)+'];\n'+(ticket/'check-canvas-raster-source-sort-dec13.rs').read_text()
cache=Path('.cache/b/r/m/u/l/p43afb/debug/build').resolve();paths=[]
for d in sorted(cache.glob('*/*/out')):
    if d.is_dir():paths+=['-L','dependency='+str(d)]
for name,h in [('job','f407eafd877c74fe'),('value','c2fd20ac28986b25')]:
    crate='semio_framework_'+name
    for ext in ('.rmeta','.rlib'):paths+=['--extern',crate+'='+str(cache/('semio-framework-'+name)/h/'out'/('lib'+crate+'-'+h+ext))]
binary=out/('raster-sort.exe' if sys.platform=='win32' else 'raster-sort');rsp=out/'raster-sort.rsp'
try:
    rsp.write_text('\n'.join(paths)+'\n');subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-A','dead_code','@'+str(rsp),'-','-o',str(binary)],input=source,text=True,check=True);subprocess.run([str(binary.resolve()),'--nocapture'],check=True)
finally:binary.unlink(missing_ok=True);rsp.unlink(missing_ok=True)
