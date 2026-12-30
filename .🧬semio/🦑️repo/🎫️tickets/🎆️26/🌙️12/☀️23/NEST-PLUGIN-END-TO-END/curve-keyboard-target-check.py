from pathlib import Path
import json, sqlite3, subprocess, tempfile
plugin=Path('✏️s/🔌️plugins/🪺️nest')
source=next(path for path in (plugin/'🗿️artifacts/◻️2d').rglob('🦀️.rs') if path.parent.name=='🧭️dispatch').read_text()
fixture=json.loads(next((plugin/'🗿️artifacts/◻️2d').rglob('linear-keyboard-target.json')).read_text())
linear_source=next(path for path in (plugin/'🗿️artifacts/◻️2d').rglob('🦀️.rs') if path.parent.name=='📏️linear' and path.parent.parent.name=='🧮️operations').read_text()
def item(source,marker):
    start=source.index(marker); opening=source.index('{',start); end=opening+1; depth=1
    while depth:
        depth += (source[end]=='{')-(source[end]=='}'); end+=1
    return source[start:end]
translate=item(linear_source,'pub fn translate_target('); move=item(source,'fn move_linear(')
with sqlite3.connect(':memory:') as db:
    db.execute('create table points (i integer, x real, y real)')
    db.executemany('insert into points values (?, ?, ?)',[(i,*v) for i,v in enumerate(fixture['curve'])])
    rows=db.execute('select x+?, y+? from points order by i',fixture['delta']).fetchall()
    assert [list(row) for row in rows] == fixture['expected']
vec=lambda rows:'vec!['+','.join('['+','.join(str(float(v)) for v in row)+']' for row in rows)+']'
driver=r'''
use std::collections::BTreeMap;
#[derive(Clone, Debug, PartialEq)] struct Nest2dLinearSnapshot { curve:Vec<[f64;2]> }
struct Rules { linear: Option<Nest2dLinearSnapshot> }
struct Nest2dSnapshot { rules: Rules }
struct Session<'a> { document:&'a Nest2dSnapshot, linear:Option<&'a Frame> }
struct Frame; enum Nest2dMutation { ChangeLinear(Nest2dLinearSnapshot) }
mod schema { pub mod snapshot { pub fn validate_linear(plan:&crate::Nest2dLinearSnapshot)->Result<(),()> { if plan.curve.iter().flatten().all(|n| n.is_finite()) {Ok(())} else {Err(())} } } }
mod operations { pub mod linear { use crate::{schema::snapshot::validate_linear, Nest2dLinearSnapshot}; TRANSLATE } pub fn change_linear(_: &crate::Nest2dSnapshot, next: Option<crate::Nest2dLinearSnapshot>)->Vec<crate::Nest2dMutation>{next.map(crate::Nest2dMutation::ChangeLinear).into_iter().collect()} }
fn linear_frame<'a>(_: &'a Nest2dSnapshot, frame: Option<&'a Frame>) -> Option<std::borrow::Cow<'a, Frame>> { frame.map(std::borrow::Cow::Borrowed) }
impl Clone for Frame { fn clone(&self)->Self{Self} }
fn linear_distance_index(_: &Frame)->BTreeMap<(&str,u32),f64>{BTreeMap::new()}
fn linear_key(_: &str)->Option<(&str,u32)>{None}
fn linear_drag(_: &Nest2dLinearSnapshot,_:&[String],_:&[f64],_:[f64;2],_:[f64;2])->Option<Nest2dLinearSnapshot>{None}
MOVE
fn main(){
 let document=Nest2dSnapshot{rules:Rules{linear:Some(Nest2dLinearSnapshot{curve:CURVE})}};
 let session=Session{document:&document,linear:None}; let keys=vec!["linear:target".into()];
 let result=move_linear(&session,&keys,DELTA); let [Nest2dMutation::ChangeLinear(plan)]=result.as_slice() else {panic!("target did not move")};
 assert_eq!(plan.curve,EXPECTED); assert_eq!(document.rules.linear.as_ref().unwrap().curve,CURVE);
 assert!(move_linear(&session,&keys,[f64::INFINITY,0.]).is_empty());
 assert!(move_linear(&session,&["linear:target".into(),"linear:copy:p#0".into()],[1.,0.]).is_empty());
}
'''.replace('TRANSLATE',translate).replace('MOVE',move).replace('CURVE',vec(fixture['curve'])).replace('DELTA','['+','.join(str(float(v)) for v in fixture['delta'])+']').replace('EXPECTED',vec(fixture['expected']))
generated=Path(__file__).parent/'🗑️generated';generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as d:
 d=Path(d); (d/'check.rs').write_text(driver)
 subprocess.run(['rustup','run','stable','rustc','--edition=2021',str(d/'check.rs'),'-o',str(d/'check')],check=True)
 subprocess.run([str(d/'check')],check=True)
print('Actual keyboard target routing and translation match shared fixture and SQLite.')
