from pathlib import Path
import json, sqlite3, subprocess, tempfile
plugin = Path('✏️s/🔌️plugins/🪺️nest')
source = next(path for path in (plugin/'🗿️artifacts/🧊️3d').rglob('🦀️.rs') if path.parent.name == '🏃️job').read_text()
def item(marker):
    start = source.index(marker); opening = source.index('{',start); end = opening + 1; depth = 1
    while depth:
        depth += (source[end] == '{') - (source[end] == '}'); end += 1
    return source[start:end]
method = item('    fn materialize_target_rebind(')
preview = item('pub(super) fn target_preview(').replace('pub(super) fn', 'fn', 1)
run = item('    fn run(&mut self, cx:')
assert run.index('cx.fuel_exhausted() || cx.deadline_exceeded() || cx.is_cancelled()') < run.index('cx.consume_fuel(1)')
assert 'self.materialize_target_rebind' in run
fixture = json.loads((Path(__file__).parent/'spatial-target-budget.json').read_text())
driver = r'''
struct Session { calls: usize, target: i32 }
impl Session { fn rebind(&mut self, target: i32) { self.calls += 1; self.target = target; } }
fn target_preview(head: &i32, edits: &i32) -> i32 { head + edits }
struct Job { target_rebind: bool, head: i32, held_targets: i32, session: Session }
impl Job { METHOD }
fn main() {
 let a:Vec<_>=std::env::args().skip(1).map(|s|s.parse::<i32>().unwrap()).collect();
 let mut j=Job{target_rebind:a[0]!=0,head:100,held_targets:50,session:Session{calls:0,target:0}};
 let mut checks=0;
 let complete=j.materialize_target_rebind(&mut || {checks+=1; a[1]!=0});
 println!("{} {} {} {} {}", u8::from(complete), u8::from(j.target_rebind), j.session.calls, j.session.target, checks);
}
'''.replace('METHOD',method)
generated=Path(__file__).parent/'🗑️generated';generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as d, sqlite3.connect(':memory:') as db:
    d=Path(d); (d/'check.rs').write_text(driver)
    subprocess.run(['rustup','run','stable','rustc','--edition=2021',str(d/'check.rs'),'-o',str(d/'check')],check=True)
    for row in fixture:
        pending, yielding = int(row['pending']), int(row['yield'])
        expected = db.execute('select not (? and ?), ? and ?, ? and not ?, case when ? and not ? then 150 else 0 end, ?', (pending,yielding,pending,yielding,pending,yielding,pending,yielding,pending)).fetchone()
        actual=tuple(map(int,subprocess.check_output([str(d/'check'),str(pending),str(yielding)],text=True).split()))
        assert actual == expected and bool(actual[1]) == row['expectedPending'] and actual[2] == row['calls']

preview_driver = r'''
use std::{sync::Arc,collections::BTreeMap};
#[derive(Clone,PartialEq)] struct Shape(i32);
impl Shape { fn scale_mesh(&mut self, _: &str, _: i32, _: i32) {} }
#[derive(Clone)] struct Container { id:String, shape:Shape }
impl Container { fn accepts_mesh_scale(&self, _: &str, _:i32, _:i32)->bool {false} }
#[derive(Clone)] struct Nest3dSnapshot { containers:Vec<Container> }
struct Resize { id:String, expected:Shape, shape:Shape }
struct Scale { id:String, expected_source_id:String, expected_scale:i32, scale:i32 }
enum Nest3dMutation { ResizeContainer(Resize), ScaleMeshContainer(Scale) }
PREVIEW
fn main() { let head=Arc::new(Nest3dSnapshot{containers:vec![Container{id:"a".into(),shape:Shape(1)}]});
 let unchanged=target_preview(&head,&BTreeMap::new()); assert!(Arc::ptr_eq(&head,&unchanged));
 let mut edits=BTreeMap::new(); edits.insert("a".into(),Nest3dMutation::ResizeContainer(Resize{id:"a".into(),expected:Shape(1),shape:Shape(2)}));
 let changed=target_preview(&head,&edits); assert_eq!(changed.containers[0].shape.0,2); assert_eq!(head.containers[0].shape.0,1);
}
'''.replace('PREVIEW',preview)
with tempfile.TemporaryDirectory(dir=generated) as d:
    d=Path(d); (d/'preview.rs').write_text(preview_driver)
    subprocess.run(['rustup','run','stable','rustc','--edition=2021',str(d/'preview.rs'),'-o',str(d/'preview')],check=True)
    subprocess.run([str(d/'preview')],check=True)
print('Spatial target materialization preserves pending edits without fuel and executes once when admitted; SQLite agrees.')
