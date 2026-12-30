from pathlib import Path
import json
import subprocess

ticket = Path(__file__).parent
root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any")
source = (root / "🧬️schema/🧬️mutations/🧷️change-copy-states/🦀️.rs").read_text()
methods = source[source.index("    fn inverse_leaf("):source.index("\n}\n\nimpl<Op> MutationKind")]
validation = (root / "🧬️schema/📸️snapshot/🧾️validation/🦀️.rs").read_text()
validation = validation[validation.index("pub fn validate_waiting_reservations("):validation.index("pub fn validate_snapshot(")]
diff_source = (root / "🧬️schema/🔺️diff/🦀️.rs").read_text()
guard = diff_source[diff_source.index("        let parts = if self.parts.is_empty()"):diff_source.index("        if let Some(value) = &self.rules")]
fixture = json.loads(Path("✏️s/🔌️plugins/🪺️nest/🧪️tests/🧫️fixtures/waiting-reservations.json").read_text())
def lit(s): return json.dumps(s)
def state(value, index):
    if value == "waiting": return "CopyState2d::Waiting"
    if value == "reserved": return "CopyState2d::Reserved"
    return 'CopyState2d::Placed { placement: row(' + str(index) + ', ' + lit(value[7:]) + ') }'
checks = []
for case in fixture["cases"]:
    lines = ['let mut doc = make_doc(' + str(len(case['initial'])) + ');']
    for i, initial in enumerate(case['initial']):
        if initial == 'reserved': lines.append('doc.waiting_reservations.push(key(' + str(i) + '));')
        elif initial.startswith('placed:'): lines.append('doc.placements.push(row(' + str(i) + ', ' + lit(initial[7:]) + '));')
    for batch, accepted in zip(case['batches'], case['accepted']):
        changes = []
        for item in batch:
            i = item['key']['copy']
            changes.append('CopyStateChange { key:key(' + str(i) + '), expected:' + state(item['expected'],i) + ', replacement:' + state(item['next'],i) + ' }')
        lines.append('let op=ChangeCopyStates { changes:vec![' + ','.join(changes) + '], part_sources:None, stock_sources:None };')
        lines.append('let before=doc.clone(); let result=op.admit::<DummyOp>(&doc); assert_eq!(result.is_ok(),' + str(accepted).lower() + ', ' + lit(case['name']) + ');')
        if accepted:
            lines.append('if let Some((keys,inverse))=result.unwrap() { let next=op.diff_for(&doc,&keys).apply(&doc); let (inverse_keys,_)=inverse.admit::<DummyOp>(&next).unwrap().unwrap(); let restored=inverse.diff_for(&next,&inverse_keys).apply(&next); assert_eq!(restored,before); doc=next; }')
    for i, final in enumerate(case['final']):
        lines.append('assert_eq!(observed(&doc,' + str(i) + '),' + state(final,i) + ', ' + lit(case['name']) + ');')
    checks.append('{ ' + ' '.join(lines) + ' }')
prefix = r'''use std::collections::{BTreeMap,BTreeSet};
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)] struct Nest2dInstanceKey{part_id:String,copy:u32}
#[derive(Clone,Debug,PartialEq)] struct Nest2dPlacement{part_id:String,copy:u32,stock_id:String,token:String}
impl Nest2dPlacement{fn key(&self)->Nest2dInstanceKey{Nest2dInstanceKey{part_id:self.part_id.clone(),copy:self.copy}}}
#[derive(Clone,Debug,PartialEq)] struct Item{id:String,quantity:u32}
type Nest2dPart = Item;
#[derive(Clone,Debug,PartialEq)] struct Nest2dSnapshot{parts:Vec<Item>,stock:Vec<Item>,placements:Vec<Nest2dPlacement>,waiting_reservations:Vec<Nest2dInstanceKey>}
#[derive(Clone,Debug,PartialEq)] enum CopyState2d{Waiting,Reserved,Placed{placement:Nest2dPlacement}}
#[derive(Clone,Debug,PartialEq)] struct CopyStateChange{key:Nest2dInstanceKey,expected:CopyState2d,replacement:CopyState2d}
#[derive(Clone,Debug,PartialEq)] struct ChangeCopyStates{changes:Vec<CopyStateChange>,part_sources:Option<Vec<String>>,stock_sources:Option<Vec<String>>}
#[derive(Debug)] struct Nest2dRefusal;
impl Nest2dRefusal{fn new<A,B,C,D>(_:A,_:B,_:C,_:D)->Self{Self}}
struct Nest2dDiff{placements:Vec<Nest2dPlacement>,waiting_reservations:Vec<Nest2dInstanceKey>}
impl Nest2dDiff{fn copy_states_between(_: &Nest2dSnapshot,p:&[Nest2dPlacement],r:&[Nest2dInstanceKey])->Self{Self{placements:p.to_vec(),waiting_reservations:r.to_vec()}} fn apply(self,base:&Nest2dSnapshot)->Nest2dSnapshot{let mut next=base.clone();next.placements=self.placements;next.waiting_reservations=self.waiting_reservations;next}}
struct DummyOp; impl From<ChangeCopyStates> for DummyOp {fn from(_:ChangeCopyStates)->Self{Self}}
mod protocol{pub trait Mutation<T>{type Diff;} pub trait OpBinary{} #[derive(Debug)] pub struct MutationApplyError; impl MutationApplyError {pub fn new<A,B>(_:A,_:B)->Self{Self} pub fn under<T>(self,_:T)->Self{self}}} impl protocol::Mutation<Nest2dSnapshot> for DummyOp {type Diff=Nest2dDiff;} impl protocol::OpBinary for DummyOp{}
mod semio_os_store_one_item{pub struct ArtifactStoreOneItemFootprint;impl ArtifactStoreOneItemFootprint{pub fn for_gesture_iter<'a,T:'a,U:'a>(_:impl Iterator<Item=&'a U>)->Result<(),String>{Ok(())}}}
fn part<'a>(s:&'a Nest2dSnapshot,id:&str)->Option<&'a Item>{s.parts.iter().find(|p|p.id==id)} fn stock<'a>(s:&'a Nest2dSnapshot,id:&str)->Option<&'a Item>{s.stock.iter().find(|p|p.id==id)} fn inventory_row_source(p:&Item)->String{format!("{}:{}",p.id,p.quantity)} fn validate_placement(s:&Nest2dSnapshot,p:&Nest2dPlacement)->Result<(),Nest2dRefusal>{if part(s,&p.part_id).is_some_and(|x|p.copy<x.quantity)&&stock(s,&p.stock_id).is_some(){Ok(())}else{Err(Nest2dRefusal)}}
fn key(n:u32)->Nest2dInstanceKey{Nest2dInstanceKey{part_id:"beam".into(),copy:n}} fn row(n:u32,t:&str)->Nest2dPlacement{Nest2dPlacement{part_id:"beam".into(),copy:n,stock_id:"board".into(),token:t.into()}}
fn make_doc(n:usize)->Nest2dSnapshot{Nest2dSnapshot{parts:vec![Item{id:"beam".into(),quantity:n as u32}],stock:vec![Item{id:"board".into(),quantity:1}],placements:vec![],waiting_reservations:vec![]}}
fn observed(d:&Nest2dSnapshot,n:u32)->CopyState2d{if let Some(p)=d.placements.iter().find(|p|p.copy==n){CopyState2d::Placed{placement:p.clone()}}else if d.waiting_reservations.contains(&key(n)){CopyState2d::Reserved}else{CopyState2d::Waiting}}
impl std::fmt::Display for Nest2dRefusal{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"conflict")}}
struct Delta<T>{next:Option<Vec<T>>} impl<T:Clone> Delta<T>{fn is_empty(&self)->bool{self.next.is_none()} fn commit_onto(&self,_:&[T],_:())->Result<Vec<T>,protocol::MutationApplyError>{Ok(self.next.clone().unwrap())}}
struct Guard {parts:Delta<Item>,stock:Delta<Item>,placements:Delta<Nest2dPlacement>,waiting_reservations:Delta<Nest2dInstanceKey>}
fn empty_guard()->Guard{Guard{parts:Delta{next:None},stock:Delta{next:None},placements:Delta{next:None},waiting_reservations:Delta{next:None}}}
impl ChangeCopyStates {
'''
invariants = 'let mut d=make_doc(2); assert!(validate_waiting_reservations(&d, &[key(0),key(1)]).is_ok()); assert!(validate_waiting_reservations(&d, &[key(1),key(0)]).is_err()); assert!(validate_waiting_reservations(&d, &[key(0),key(0)]).is_err()); assert!(validate_waiting_reservations(&d, &[key(2)]).is_err()); d.placements.push(row(0,"peer")); assert!(validate_waiting_reservations(&d, &[key(0)]).is_err()); let mut unsorted=make_doc(3); unsorted.placements=vec![row(1,"p"),row(0,"p")]; assert!(validate_waiting_reservations(&unsorted, &[key(2)]).is_err());'
guard_impl = '\nimpl Guard { fn check(&self,base:&Nest2dSnapshot)->Result<(),protocol::MutationApplyError>{ let capability=();\n' + guard + '\nOk(())} }\n'
guard_checks = 'let base=make_doc(2); let mut reserved=base.clone(); reserved.waiting_reservations.push(key(0)); let before=reserved.clone(); let mut stale=empty_guard(); stale.placements.next=Some(vec![row(0,"peer")]); assert!(stale.check(&reserved).is_err()); assert_eq!(reserved,before); let mut placed=base.clone(); placed.placements.push(row(0,"peer")); let before=placed.clone(); let mut stale=empty_guard(); stale.waiting_reservations.next=Some(vec![key(0)]); assert!(stale.check(&placed).is_err()); assert_eq!(placed,before); let mut stale=empty_guard(); stale.parts.next=Some(vec![Item{id:"beam".into(),quantity:0}]); assert!(stale.check(&reserved).is_err());'
code = prefix + methods + '\n}\n' + 'fn invalid(_: &str,_: &str,_: &str)->Nest2dRefusal{Nest2dRefusal}\n' + validation + guard_impl + '\nfn main(){\n' + invariants + guard_checks + '\n' + '\n'.join(checks) + '\nprintln!("actual leaf and direct-diff preflight: shared cases passed");}\n'
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
path = generated / "planar-reservation-leaf.rs"
binary = generated / "planar-reservation-leaf"
try:
    path.write_text(code)
    rustc = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
    subprocess.run([str(rustc), "--edition=2021", str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
finally:
    path.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
