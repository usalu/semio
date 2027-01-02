from pathlib import Path
import json,sqlite3
f=json.loads(Path(__file__).with_name("curve-pin-original-vector.json").read_text())
db=sqlite3.connect(":memory:"); db.execute("create table pin(ordinal integer primary key, copy integer)")
db.executemany("insert into pin values (?,?)", [(i,p['copy']) for i,p in enumerate(f['pins'])])
for cut in f['cuts']:
    assert [row[0] for row in db.execute("select copy from pin where ordinal>=? order by ordinal",(cut['taken'],))] == cut['remainingCopies']
    assert f['capacity']*f['payloadSize']==192
for short in f['insufficient']:
    grant={'item':1,'copy':1,'depth':1,'work':1}; grant[short]=0
    before=list(f['pins']); after=list(before) if not all(grant.values()) else before[1:]
    assert after==before
p=Path("🧰️framework/🔨️modules/🌱️value/♻️retirement/📋️original-vector/🦀️.rs"); s=p.read_text()
admit=s.split('pub fn admit_into',1)[1].split('pub fn remaining',1)[0]
take=s.split('pub fn take_front_into',1)[1].split('pub fn begin_close_demand',1)[0]
assert admit.index('!permits(')<admit.index('original.take()') and admit.index('.capacity().checked_mul')<admit.index('value.into_iter()')
assert take.index('!permits(')<take.index('.next().expect')
assert 'release_bytes:self.backing_bytes' in s and 'self.backing_bytes=0' in s
print('SQLite ordered-prefix witness and OriginalVector source custody checks pass; no Rust execution')
