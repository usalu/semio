from pathlib import Path
import json, sqlite3, subprocess, tempfile

root = Path.cwd()
subset = next(root.glob("✏️s/*plugins/*nest/*artifacts/*2d/*standards/*1/*subsets/*any"))
mutation = next(subset.glob("*schema/*mutations/*change-rules/*.rs")).read_text()
diff = next(subset.glob("*schema/*mutations/*change-rules/*diff/*.rs")).read_text()
inverse = next(subset.glob("*schema/*mutations/*change-rules/*inverse/*.rs")).read_text()
patch = next(subset.glob("*schema/*diff/*.rs")).read_text()
fixture = json.loads(next(subset.glob("*schema/*mutations/*tests/*fixtures/rules-field-guard.json")).read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("create table rules(seed integer, objective integer, pin integer, work integer)")
    db.execute("insert into rules values (?, ?, ?, ?)", tuple(fixture[k] for k in ("seed", "objective", "pin", "workLimit")))
    assert db.execute("update rules set seed=? where seed=?",(fixture["nextSeed"],fixture["seed"])).rowcount == 1
    db.execute("update rules set pin=? where pin=?",(fixture["nextPin"],fixture["pin"]))
    db.execute("update rules set objective=? where objective=?",(fixture["nextObjective"],fixture["objective"]))
    assert db.execute("update rules set seed=10 where seed=?",(fixture["seed"],)).rowcount == 0
    db.execute("update rules set seed=? where seed=?",(fixture["seed"],fixture["nextSeed"]))
    db.execute("update rules set work=null where work=?",(fixture["workLimit"],))
    assert db.execute("select seed,objective,pin,work from rules").fetchone()==(fixture["seed"],fixture["nextObjective"],fixture["nextPin"],None)

def block(source, marker):
    start = source.index(marker); brace = source.index("{", start); depth, end = 1, brace + 1
    while depth:
        depth += (source[end] == "{") - (source[end] == "}"); end += 1
    return source[start:end]

macro=block(patch,"macro_rules! nest_patch")
macro=macro.replace("#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, protocol::__value_derive::RetireOwned)]", "#[derive(Clone, Debug, Default, PartialEq)]").replace("#[value(rename_all = \"camelCase\", default)]", "")
code = r"""
#[derive(Clone,Debug,PartialEq)] struct Nest2dLinearSnapshot { pin: i32 }
type Nest2dObjective=i32; type Nest2dCorner=i32;
#[derive(Clone,Debug,PartialEq)] struct Nest2dRules { spacing:f64,kerf:f64,objective:Nest2dObjective,part_in_hole:bool,common_line:bool,guillotine:bool,start_corner:Nest2dCorner,work_limit:Option<u64>,seed:u64,search_lanes:Option<u32>,curve_tolerance:Option<f64>,linear:Option<Nest2dLinearSnapshot> }
#[derive(Clone,Debug,PartialEq)] struct Nest2dSnapshot { rules:Nest2dRules }
#[derive(Debug)] struct Nest2dRefusal;
impl Nest2dRefusal {fn new(_: &str,_:&str,_:&str,_:&str)->Self{Self}}
fn validate_rules(r:&Nest2dRules)->Result<(),Nest2dRefusal>{if r.spacing.is_finite() && r.spacing>=0. {Ok(())}else{Err(Nest2dRefusal)}}
fn validate_snapshot(_: &Nest2dSnapshot)->Result<(),Nest2dRefusal>{Ok(())}
mod semio_framework_value {pub type ValueError=();}
mod protocol {
 #[derive(Clone,Copy)] pub struct ApplyCapability;
 #[derive(Debug)] pub struct MutationApplyError;
 pub mod list_delta { use super::*; pub trait RowPatch<T> { fn commit_into(&self,row:&mut T,c:ApplyCapability)->Result<(),MutationApplyError>; fn inverse(&self,row:&T)->Self; fn absorb(&mut self,later:Self); fn is_empty(&self)->bool; } }
}
use protocol::list_delta::RowPatch;
#[derive(Clone,Debug,Default,PartialEq)] struct Nest2dOptionalU64 {value:Option<u64>}
#[derive(Clone,Debug,Default,PartialEq)] struct Nest2dOptionalGrade {value:Option<u32>}
#[derive(Clone,Debug,Default,PartialEq)] struct Nest2dOptionalNumber {value:Option<f64>}
#[derive(Clone,Debug,Default,PartialEq)] struct Nest2dOptionalLinear {value:Option<Nest2dLinearSnapshot>}
MACRO
nest_patch!( Nest2dRulesPatch for Nest2dRules { plain { spacing: f64, kerf: f64, objective: Nest2dObjective, part_in_hole: bool, common_line: bool, guillotine: bool, start_corner: Nest2dCorner, seed: u64 } optional { work_limit: Nest2dOptionalU64, search_lanes: Nest2dOptionalGrade, curve_tolerance: Nest2dOptionalNumber, linear: Nest2dOptionalLinear } });
#[derive(Clone,Debug,PartialEq)] ENUM
IMPL_EDIT
#[derive(Clone,Debug,PartialEq)] STRUCT
IMPL_CHANGE
SUCCESSOR
INVERSE
fn main(){
 let rules=Nest2dRules{spacing:0.,kerf:0.,objective:OBJECTIVE,part_in_hole:false,common_line:false,guillotine:false,start_corner:0,work_limit:Some(WORK),seed:SEED,search_lanes:None,curve_tolerance:None,linear:Some(Nest2dLinearSnapshot{pin:PIN})};
 let base=Nest2dSnapshot{rules:rules.clone()};
 let mut changed=rules.clone();changed.seed=NEXT_SEED;let seed=ChangeRules::between(&rules,&changed,"seed").unwrap();
 changed=rules.clone();changed.objective=NEXT_OBJECTIVE;let objective=ChangeRules::between(&rules,&changed,"objective").unwrap();
 changed=rules.clone();changed.linear.as_mut().unwrap().pin=NEXT_PIN;let target=ChangeRules::between(&rules,&changed,"linearEnabled").unwrap();
 let first=successor(&seed,&base).unwrap();let merged=successor(&objective,&successor(&target,&first).unwrap()).unwrap();
 assert_eq!(merged,successor(&seed,&successor(&target,&successor(&objective,&base).unwrap()).unwrap()).unwrap());
 assert!(successor(&seed,&first).is_err());
 let undo=inverse::<ChangeRules>(&seed,&base).unwrap().pop().unwrap();let undone=successor(&undo,&merged).unwrap();assert_eq!(undone.rules.seed,SEED);assert_eq!(undone.rules.linear.as_ref().unwrap().pin,NEXT_PIN);
 changed=rules.clone();changed.linear=None;let disable=ChangeRules::between(&rules,&changed,"linearEnabled").unwrap();assert!(successor(&disable,&merged).is_err());
 changed=rules.clone();changed.work_limit=None;let clear=ChangeRules::between(&rules,&changed,"workLimit").unwrap();let cleared=successor(&clear,&merged).unwrap();assert_eq!(cleared.rules.work_limit,None);
 changed=rules.clone();changed.spacing=f64::NAN;let invalid=ChangeRules::between(&rules,&changed,"spacing").unwrap();assert!(successor(&invalid,&base).is_err());
 macro_rules! field_case { ($name:literal,$field:ident,$value:expr) => {{ let mut next=rules.clone();next.$field=$value;let event=ChangeRules::between(&rules,&next,$name).unwrap();let applied=successor(&event,&base).unwrap();assert_eq!(applied.rules,next);let undo=inverse::<ChangeRules>(&event,&base).unwrap().pop().unwrap();assert_eq!(successor(&undo,&applied).unwrap(),base);assert!(successor(&event,&applied).is_err()); }}; }
 field_case!("spacing",spacing,1.);field_case!("kerf",kerf,1.);field_case!("objective",objective,1);field_case!("partInHole",part_in_hole,true);field_case!("commonLine",common_line,true);field_case!("guillotine",guillotine,true);field_case!("startCorner",start_corner,1);field_case!("workLimit",work_limit,None);field_case!("seed",seed,9);field_case!("searchLanes",search_lanes,Some(3));field_case!("curveTolerance",curve_tolerance,Some(0.1));field_case!("linearEnabled",linear,None);
 let seed_patch=Nest2dRulesPatch::between(&rules,&first.rules);let target_snapshot=successor(&target,&base).unwrap();let target_patch=Nest2dRulesPatch::between(&rules,&target_snapshot.rules);
 let mut composed=seed_patch.clone();composed.absorb(target_patch.clone());let mut result=rules.clone();composed.commit_into(&mut result,protocol::ApplyCapability).unwrap();assert_eq!(result.seed,NEXT_SEED);assert_eq!(result.linear.as_ref().unwrap().pin,NEXT_PIN);
 let mut reverse=target_patch.clone();reverse.absorb(seed_patch.clone());let mut result2=rules.clone();reverse.commit_into(&mut result2,protocol::ApplyCapability).unwrap();assert_eq!(result,result2);
 seed_patch.inverse(&rules).commit_into(&mut result,protocol::ApplyCapability).unwrap();assert_eq!(result.seed,SEED);assert_eq!(result.linear.as_ref().unwrap().pin,NEXT_PIN);
 let clear_patch=Nest2dRulesPatch::between(&rules,&cleared.rules);let mut composed=seed_patch;composed.absorb(clear_patch);composed.commit_into(&mut result,protocol::ApplyCapability).unwrap();assert_eq!(result.work_limit,None);
 println!("Actual rule field successor/inverse and sparse patch composition passed");
}
"""
code=code.replace("MACRO",macro).replace("ENUM",block(mutation,"pub enum RuleFieldEdit")).replace("IMPL_EDIT",block(mutation,"impl RuleFieldEdit")).replace("STRUCT",block(mutation,"pub struct ChangeRules")).replace("IMPL_CHANGE",block(mutation,"impl ChangeRules")).replace("SUCCESSOR",block(diff,"pub fn successor(").replace("super::ChangeRules","ChangeRules")).replace("INVERSE",block(inverse,"pub fn inverse<Op>").replace("super::ChangeRules","ChangeRules").replace("super::diff::successor","successor"))
for key,value in [("NEXT_OBJECTIVE",fixture["nextObjective"]),("NEXT_SEED",fixture["nextSeed"]),("NEXT_PIN",fixture["nextPin"]),("OBJECTIVE",fixture["objective"]),("SEED",fixture["seed"]),("PIN",fixture["pin"]),("WORK",fixture["workLimit"])]: code=code.replace(key,str(value))
generated=Path(__file__).parent/"🗑️generated";generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="rules-field-",dir=generated) as work:
    source=Path(work)/"check.rs";binary=Path(work)/"check";source.write_text(code)
    subprocess.run(["rustup","run","stable","rustc","--edition=2021","-Awarnings",str(source),"-o",str(binary)],check=True)
    subprocess.run([str(binary)],check=True)
print("SQLite independent guarded-rule reference passed")
