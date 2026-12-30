from pathlib import Path
import re,sqlite3,sys
ledger,step,facade=[Path(p).read_text() for p in sys.argv[1:]]
db=sqlite3.connect(':memory:')
db.execute('create table exports(owner text,name text)')
for owner,source,source_crate in [('step',step,'semio_framework_trace'),('facade',facade,'semio_framework_job_context_step')]:
 match=re.search(r'pub use '+source_crate+r'::\{(.*?)\};',source,re.S)
 for name in re.findall(r'\bSUSTAINED_OVERRUN_[A-Z_]+\b',match.group(1)):
  db.execute('insert into exports values (?,?)',(owner,name))
canonical=re.search(r'pub const (SUSTAINED_OVERRUN_[A-Z_]+): u32 = ([0-9]+);',ledger)
assert canonical and int(canonical.group(2))>0
assert db.execute('select owner,name from exports order by owner').fetchall()==[(owner,canonical.group(1)) for owner in ('facade','step')]
assert re.search(r'if self\.consecutive < '+canonical.group(1),ledger)
print('canonical trace threshold exported through both context owners; ledger semantics unchanged')
