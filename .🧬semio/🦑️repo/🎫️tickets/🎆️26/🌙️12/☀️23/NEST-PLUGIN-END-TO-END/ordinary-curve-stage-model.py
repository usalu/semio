from pathlib import Path
import json, sqlite3
root=Path('🧰️framework')
life=next(root.rglob('🚦️lifecycle/🦀️.rs')).read_text()
panel=next(root.rglob('🪧️panel-groups/🦀️.rs')).read_text()
progress=next(root.rglob('🧮️step-progress/🦀️.rs')).read_text()
native=next(path for path in root.rglob('🦀️.rs') if path.parent.name=='🛬️native' and 'tool-run' in str(path) and 'original tick differs from the current complete run identity' in path.read_text()).read_text()
assert '(S::Running | S::Paused, K::JobComplete) => (Some(S::Complete), F::HoldResult, false)' in life
assert '(S::Running | S::Paused | S::Complete, K::BaseChanged) => (Some(current.state), F::Refold, true)' in life
assert 'let stage_count = entry.definition.stages.len();' in panel
assert 'pub stage: u16' in progress and 'tick.identity!=identity' in native
fixture=json.loads((Path(__file__).parent/'ordinary-curve-stage-model.json').read_text())
with sqlite3.connect(':memory:') as db:
 db.execute('create table stages(profile text, idx integer, id text, label text, primary key(profile,idx))')
 for profile,rows in fixture['profiles'].items(): db.executemany('insert into stages values(?,?,?,?)',[(profile,i,*row) for i,row in enumerate(rows)])
 for row in fixture['cases']:
  actual=db.execute('select label, idx+1, (select count(*) from stages where profile=?) from stages where profile=? and idx=?',(row['mode'],row['mode'],row['stage'])).fetchone()
  assert actual==(row['label'],row['position'],row['total'])
 sheet=fixture['profiles']['sheet'][2][1]; curve=fixture['profiles']['curve'][3][1]
 assert sheet != curve
 db.execute('create table active(run integer,generation integer,revision text)');db.execute('insert into active values (17,5,?)',('new',))
 for run,generation,revision,expected in [(17,5,'new',1),(17,4,'old',0),(18,5,'new',0),(17,5,'old',0)]:
  accepted,=db.execute('select count(*) from active where run=? and generation=? and revision=?',(run,generation,revision)).fetchone();assert accepted==expected
print('Current lifecycle and fixed-stage constraints confirmed; ticket profile model passes SQLite mode and stale-identity cases.')
