
import json
refusal=(retained/"semantic-refusal.rs").resolve()
cases=json.loads(Path(__file__).with_name("xlsx-calculation-refusal-cases.json").read_text())
kinds={"wrong_part":"WrongPart","missing_root":"MissingRoot","invalid_root":"InvalidRoot","duplicate":"Duplicate","invalid_authored":"InvalidAuthored","position":"Position","unbound":"UnboundRoot"}
def lit(value):return json.dumps(value,ensure_ascii=False)
turns=[]
for case in cases:
 name="Some("+lit(case["name"])+")" if "name" in case else "None"
 turns.append("check(refusal::CalculationRefusalKind::"+kinds[case["reason"]]+","+name+","+lit(case["message"])+");")
more=r'''
extern crate self as semio_framework_replication_mutation;
pub struct FaultCode(pub String);pub struct MutationMessage{pub code:FaultCode,pub message:String,pub target:Vec<String>}impl MutationMessage{pub fn error(code:String,message:String)->Self{Self{code:FaultCode(code),message,target:Vec::new()}}}
#[path="REFUSAL"] mod refusal;
fn check(kind:refusal::CalculationRefusalKind,name:Option<&str>,expected:&str){use refusal::CalculationRefusal as R;for cut in 0..200{let mut owner=None;R::receive(kind,name,&mut owner,&mut effect(usize::MAX,1,7)).unwrap();for _ in 0..cut{if owner.as_ref().unwrap().ready(){break}let(q,w)=owner.as_ref().unwrap().quote().unwrap();assert!(matches!(owner.as_mut().unwrap().advance(name,&mut effect(0,w,7)).unwrap(),RetainedCloneStep::Progress(_)));assert!(owner.as_mut().unwrap().advance(name,&mut effect(usize::MAX,w,8)).is_err());owner.as_mut().unwrap().advance(name,&mut effect(usize::MAX,w,7)).unwrap();let _=q;}if cut==199{assert!(owner.as_ref().unwrap().ready());let rows=R::take(&mut owner);assert_eq!(rows.len(),1);assert_eq!(rows[0].code.0,"mutation.target-mismatch");assert_eq!(rows[0].message,expected);assert_eq!(rows[0].target,["xmlParts"]);continue}owner.as_mut().unwrap().begin_close(&mut effect(usize::MAX,1,7)).unwrap();for _ in 0..20{if owner.is_none(){break}let(q,w)=owner.as_ref().unwrap().close_quote().unwrap();let denied=R::close(&mut owner,&mut effect(0,w,7)).unwrap();assert!(matches!(denied,RetainedCloneStep::Progress(_)));let step=R::close(&mut owner,&mut effect(usize::MAX,w,7)).unwrap();let progress=match step{RetainedCloneStep::Progress(p)|RetainedCloneStep::Complete(p)=>p};assert_eq!(progress.released_bytes,q.release_bytes);}assert!(owner.is_none());}}
fn refusal_law(){CASES}
'''.replace("REFUSAL",str(refusal)).replace("CASES",''.join(turns))
s=s.replace("fn main(){paid();frame_law();backing_law();",more+"\nfn main(){paid();frame_law();backing_law();refusal_law();",1)
