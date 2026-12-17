"""🧪 Exercise borrowed Canvas spans through the actual strict grammar and original effect."""
from pathlib import Path
from hashlib import sha256
import json, sqlite3, subprocess, sys

ticket=Path(__file__).parent
generated=ticket/'🗑️generated'
cache=Path('.cache/b/r/m/u/l/p43afb/debug/build').resolve()
guards={ticket/'canvas-record-span-cursor-dec13.rs':'431ee79c018869f76994eff8f6c36fb07c24864d5a9d96a3cd0a573c11b86e8c',Path('🧰️framework/🔨️modules/🎒️pack/🔤️json/🧮️parser-and-grammar-cursor/🦀️.rs'):'126f9b60c5e52779afc4d8a786589fcb310d1a43d0965a6d1ebb78bd1a085e4d'}
for path,digest in guards.items(): assert sha256(path.read_bytes()).hexdigest()==digest,path
cases=[('{"id":"a","x":[1,true,null]}',True),('{"escaped":"\\u00e4"}',True),('{"a":1,"a":2}',False),('{"a":}',False),('{"a":01}',False),('{"a":"\\q"}',False)]
with sqlite3.connect(':memory:') as db:
    for source,valid in cases:
        if valid:
            assert db.execute('select json_valid(?)',(source,)).fetchone()[0]
            json.loads(source)
    print('Python and SQLite',sqlite3.sqlite_version,'accepted valid fixtures',flush=True)
source='mod canvas_record_cursor {\n'+(ticket/'canvas-record-span-cursor-dec13.rs').read_text()+'\n}\nmod bridge {\n'+(ticket/'canvas-borrowed-record-grammar-dec13.rs').read_text()+'\n}\n'+(ticket/'check-canvas-borrowed-grammar-dec13.rs').read_text()
paths=[]
for d in sorted(cache.glob('*/*/out')):
    if d.is_dir(): paths+=['-L','dependency='+str(d)]
for name,h in [('job','f407eafd877c74fe'),('value','c2fd20ac28986b25'),('value-native-owned','60f3ce116c20ef50'),('pack-json','e52503d150e39288')]:
    crate='semio_framework_'+name.replace('-','_')
    for suffix in ('.rmeta','.rlib'):
        f=cache/('semio-framework-'+name)/h/'out'/('lib'+crate+'-'+h+suffix)
        paths+=['--extern',crate+'='+str(f)]
binary=generated/('borrowed-grammar.exe' if sys.platform=='win32' else 'borrowed-grammar')
response=generated/'borrowed-grammar.rsp'
try:
    response.write_text('\n'.join(paths)+'\n')
    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-A','dead_code','@'+str(response),'-','-o',str(binary)],input=source,text=True,check=True)
    subprocess.run([str(binary.resolve()),'--nocapture'],check=True)
finally:
    binary.unlink(missing_ok=True)
    response.unlink(missing_ok=True)
