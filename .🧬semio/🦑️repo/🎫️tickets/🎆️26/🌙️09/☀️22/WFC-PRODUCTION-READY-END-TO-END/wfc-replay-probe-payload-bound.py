import re,sqlite3,sys
from pathlib import Path
r=Path(sys.argv[1])
os=r/'🧰️framework/🛍️products/💻️os/🔨️modules'
limits=(r/'🧰️framework/🔨️modules/📡️replication/🆔️ids/🦀️.rs').read_text()
wire=(r/'🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🦀️.rs').read_text()
spr=(os/'📡️spr/🦀️.rs').read_text()
name='DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES'
assert f'pub const {name}: usize = semio_framework_replication_ids::EDIT_MAXIMUM_BYTES;' in wire
assert re.search(r'pub use crate::io::binary::causal::\{[^}]+'+name+r'[^}]*\};',spr)
expr=re.search(r'pub const EDIT_MAXIMUM_BYTES: usize = ([0-9 *]+);',limits)[1]
db=sqlite3.connect(':memory:')
assert db.execute('select '+expr).fetchone()==(67108864,)
p=os/'🏪️store/⚙️engine'
owners=['🔭️derived-replay/🔏️replay-probe/🦀️.rs','📥️lifted/🏪️store/🔏️replay-probe/🦀️.rs']
for owner in owners:
 d=(p/owner).read_text()
 assert d.count('semio_os_spr::'+name)==2,owner
 assert 'semio_os_spr::ids::EDIT_MAXIMUM_BYTES' not in d
print('Both replay probe owners use the public 64 MiB per-operation payload ceiling.')
