from pathlib import Path
import re,sqlite3,sys
root=Path(sys.argv[1])
os=root/'🧰️framework/🛍️products/💻️os/🔨️modules'
framework=root/'🧰️framework/🔨️modules/📡️replication'
port=(framework/'⚙️codec/🛬️retained/🦀️.rs').read_text()
assert re.search(r'pub struct OriginalWireSourceIdentity\b',port)
assert re.search(r'fn original_source_identity\s*\(&self\)\s*->\s*OriginalWireSourceIdentity',port)
db=sqlite3.connect(':memory:')
db.execute('create table bindings (owner text primary key, scope text not null)')
spr=(os/'📡️spr/🦀️.rs').read_text()
imports=re.search(r'pub use protocol::\{(.*?)\};',spr,re.S)
matches=re.findall(r'pub use protocol::\{([^}]*RetainedWireByteSource[^}]*)\};',spr,re.S)
assert len(matches)==1
db.execute('insert into bindings values (?, ?)',('spr','root' if 'OriginalWireSourceIdentity' in matches[0] else 'missing'))
for name in ('replay-large-source','replay-source'):
 source=(os/'🏪️store/🔗️backbone'/f'{name}.rs').read_text()
 m=re.search(r'use semio_os_spr::\{([^}]*OriginalWireSourceIdentity[^}]*)\};',source).group(1)
 db.execute('insert into bindings values (?, ?)',(name,'io::binary' if 'io::binary::' in m else 'root'))
assert db.execute("select owner,scope from bindings where scope!='root'").fetchall()==[]
print('Both replay owners use the same public identity as the retained byte-source trait.')
