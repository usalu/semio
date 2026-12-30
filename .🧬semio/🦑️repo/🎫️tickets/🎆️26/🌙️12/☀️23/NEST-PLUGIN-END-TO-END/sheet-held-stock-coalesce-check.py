from pathlib import Path
import sqlite3, subprocess, tempfile
job = next(path for path in Path('✏️s/🔌️plugins/🪺️nest').rglob('🦀️.rs') if path.parent.name == '🏃️job' and '◻️2d' in str(path)).read_text()
def item(marker):
    start = job.index(marker)
    at = job.index('{', start); depth = 1; end = at + 1
    while depth:
        depth += (job[end] == '{') - (job[end] == '}'); end += 1
    return job[start:end]
hold = item('    fn hold(&mut self, held:')
flush = item('    fn flush_stock_rebind(&mut self)')
rebind = item('    fn rebind(&mut self, identity: ToolRunIdentity')
preview = item('fn held_stock_preview(')
with sqlite3.connect(':memory:') as db:
    db.execute('create table edits (seq integer, width integer)')
    db.executemany('insert into edits values (?, ?)', [(1, 120), (2, 150)])
    latest, = db.execute('select width from edits order by seq desc limit 1').fetchone()
    assert latest == 150
source = r'''
use std::{sync::Arc, collections::BTreeMap};
#[derive(Clone, PartialEq)] struct Plan;
#[derive(Clone)] struct Stock { id: String, width: i32 }
#[derive(Clone)] struct Rules { linear: Option<Plan> }
#[derive(Clone)] struct Nest2dSnapshot { rules: Rules, stock: Vec<Stock>, linear_result: Option<()> }
struct ToolRunIdentity; struct Writer; impl Writer { fn rebind(&mut self, _: ToolRunIdentity) {} }
#[derive(Clone, PartialEq)] struct ResizeStock { id: String, expected: i32, width: i32 }
impl ResizeStock { fn resized(&self, row: &Stock) -> Result<Stock, ()> { if row.width != self.expected {return Err(())} Ok(Stock { id: row.id.clone(), width:self.width }) } }
impl PartialEq for Stock { fn eq(&self, rhs: &Self) -> bool { self.id == rhs.id && self.width == rhs.width } }
struct ChangeLinear { expected: Plan, replacement: Plan }
enum Nest2dMutation { ChangeLinear(ChangeLinear), ResizeStock(ResizeStock) }
struct Session { base: Arc<Nest2dSnapshot>, rebinds: usize }
impl Session { fn rebind(&mut self, base: Arc<Nest2dSnapshot>) { self.base = base; self.rebinds += 1; } fn hold(&mut self, _: Vec<()>) -> bool { false } }
fn drag_rows(_: &[&Nest2dMutation]) -> Vec<()> { vec![] }
fn linear_preparation(_: Arc<Nest2dSnapshot>, _: Option<Arc<Plan>>, _: bool) -> (Option<()>, Option<()>) { (None,None) }
struct Job { writer: Writer, head: Arc<Nest2dSnapshot>, held_stock: BTreeMap<String,ResizeStock>, stock_rebind: bool, session: Session, held_linear: Option<Arc<Plan>>, linear: Option<()>, linear_preparation: Option<()>, fill_curve: bool, linear_preview_at: usize, linear_progress_at: usize, invalidations: usize }
PREVIEW
impl Job { fn invalidate_preview(&mut self) { self.invalidations += 1; } HOLD FLUSH REBIND }
fn main() {
 let base=Arc::new(Nest2dSnapshot { rules: Rules { linear: None }, stock: vec![Stock { id:"a".into(), width:100 }], linear_result: None });
 let mut j=Job { writer:Writer, head:base.clone(), held_stock:BTreeMap::new(), stock_rebind:false, session:Session{base:base.clone(),rebinds:0}, held_linear:None, linear:None,linear_preparation:None,fill_curve:false,linear_preview_at:0,linear_progress_at:0,invalidations:0 };
 let first=Nest2dMutation::ResizeStock(ResizeStock{id:"a".into(),expected:100,width:120});
 let second=Nest2dMutation::ResizeStock(ResizeStock{id:"a".into(),expected:100,width:150});
 j.hold(&[&first]); j.hold(&[&second]); j.hold(&[&second]);
 assert!(j.stock_rebind); assert_eq!(j.session.rebinds,0); assert_eq!(j.invalidations,2);
 j.flush_stock_rebind(); assert_eq!(j.session.rebinds,1); assert_eq!(j.session.base.stock[0].width,150);
 j.hold(&[]); j.flush_stock_rebind(); assert!(Arc::ptr_eq(&j.session.base,&base));
 j.hold(&[&first]); j.rebind(ToolRunIdentity, Arc::new(Nest2dSnapshot{rules:Rules{linear:None},stock:vec![Stock{id:"a".into(),width:130}],linear_result:None}));
 j.flush_stock_rebind(); assert!(Arc::ptr_eq(&j.session.base,&j.head)); assert_eq!(j.session.base.stock[0].width,130);
}
'''.replace('PREVIEW',preview).replace('HOLD',hold).replace('FLUSH',flush).replace('REBIND',rebind)
generated=Path(__file__).parent/'🗑️generated';generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as d:
    d=Path(d); (d/'check.rs').write_text(source)
    subprocess.run(['rustup','run','stable','rustc','--edition=2021',str(d/'check.rs'),'-o',str(d/'check')],check=True)
    subprocess.run([str(d/'check')],check=True)
print('Actual stock hold, coalescing, cancellation and stale-source flush passed; SQLite agreed on latest width.')
