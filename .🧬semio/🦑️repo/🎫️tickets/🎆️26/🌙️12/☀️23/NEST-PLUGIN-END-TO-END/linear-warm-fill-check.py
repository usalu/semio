from pathlib import Path
import json
import os
import sqlite3
import subprocess
import tempfile

nest=Path("✏️s/🔌️plugins/🪺️nest")
engine=(nest/"⚙️engine/📏️linear/🦀️.rs").resolve()
fixture=json.loads((engine.parent/"🧪️tests/warm-fill.json").read_text())
transition_path=next(nest.glob("🗿*/◻*/🏅*/🔖*/🪆*/✳*/🧬*/💡*/📏*linear/🧪*/🧫*/active-fill-transition.json"))
transition=json.loads(transition_path.read_text())
assert transition["sizes"]==fixture["sizes"] and transition["currentDistances"]==fixture["warmDistances"] and transition["filledDistances"]==fixture["filledDistances"]
preparation=json.loads((transition_path.parent/"input-preparation.json").read_text())
assert preparation["sizes"]==fixture["sizes"] and preparation["warmDistances"]==fixture["warmDistances"] and preparation["filledDistances"]==fixture["filledDistances"]
module=next(nest.glob("🗿*/◻*/🏅*/🔖*/🪆*/✳*/🧬*/💡*/📏*linear/🦀*")).read_text()
job=next(nest.glob("🗿*/◻*/🏅*/🔖*/🪆*/✳*/✏*editor/🎭*modes/✏*edit/🛠*tools/🪺*nest/🏃*job/🦀*" )).read_text()
def block(source, marker):
    start=source.index(marker); brace=source.index("{",start);depth,end=1,brace+1
    while depth: depth+=(source[end]=="{")-(source[end]=="}");end+=1
    return source[start:end]
job_source=block(job,"struct LinearJobSource")+"\n"+block(job,"impl LinearSolveSource for LinearJobSource")+"\n"+block(job,"fn linear_preparation(")
job_advance=block(job,"fn advance_linear_preparation(")
job_rebind=block(job,"fn rebind(&mut self, identity: ToolRunIdentity, base: Arc<Nest2dSnapshot>)")
job_source=chr(10).join([block(job,"fn accepted_linear_frontier("),block(job,"fn current_linear_acceptance("),job_source])
prepare=module[module.index("fn point("):module.index("/// ✍️ Applies one event")]
service=module[module.index("pub struct LinearPreviewRow"):module.index("/// 🧮️ Solves one element")]
sizes=fixture["sizes"]
old=fixture["warmDistances"]
with sqlite3.connect(":memory:") as db:
    db.execute("create table anchors(left_edge real, right_edge real)")
    db.executemany("insert into anchors values(?, ?)",[(old[i]-sizes[j]/2,old[i]+sizes[j]/2) for i,j in enumerate((0,2))])
    occupancy_count,=db.execute("select count(*) from anchors").fetchone()
    end,=db.execute("select max(right_edge) from anchors").fetchone()
    assert occupancy_count==preparation["occupancyRows"]
    assert preparation["indexRows"]==len(sizes)
    assert db.execute("select ? > ?",(preparation["lateInvalidPin"],fixture["newLength"])).fetchone()[0]==1
    assert preparation["engineRows"]==3*preparation["curvePoints"]+2*len(sizes)+3+8
    assert preparation["totalRows"]==len(sizes)+2*len(old)+len(fixture["sizes"])+2+occupancy_count+preparation["engineRows"]
    assert end+sizes[1]<=fixture["newLength"]
    assert end+sizes[1]/2==fixture["filledDistances"][1]
    db.execute("create table warm_copy(copy integer)")
    db.executemany("insert into warm_copy values (?)", [(0,), (2,)])
    for step, expected in enumerate(transition["previewCopies"]):
        rows=[row[0] for row in db.execute("select copy from (select copy, 0 group_id from (select 0 copy union all select 1 union all select 2) where copy < ? union all select copy, 1 group_id from warm_copy where copy >= ?) order by group_id,copy", (step,step))]
        assert rows==expected

driver=r'''
#![allow(dead_code, private_interfaces, private_bounds)]
extern crate self as semio_s_plugin_nest_foundation;
use std::collections::BTreeMap;
#[derive(Clone,Copy,Debug,Eq,Ord,PartialEq,PartialOrd)]
pub struct InstanceId{pub part:u32,pub copy:u32}
impl InstanceId{pub fn new(part:u32,copy:u32)->Self{Self{part,copy}}}
#[path=ENGINE] mod engine;
use engine::{Element,Nester,NesterPreparation,NesterWarmPreparation,Pin,Point,Priority,Problem,Refusal,Step,WarmPlacement};
type Nest2dPoint=[f64;2];
#[derive(Clone,Debug,PartialEq)]
struct Nest2dLinearElement{part_id:String,copy:u32,start:Nest2dPoint,end:Nest2dPoint,pinned_distance:Option<f64>}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
enum Nest2dLinearPriority{Input,LongestFirst,ShortestFirst}
#[derive(Clone,Debug,PartialEq)]
struct Nest2dLinearSnapshot{priority:Nest2dLinearPriority,curve:Vec<Nest2dPoint>,elements:Vec<Nest2dLinearElement>,gap:f64}
#[derive(Clone,Debug,PartialEq)]
struct Nest2dInstanceKey{part_id:String,copy:u32}
#[derive(Clone,Debug,PartialEq)]
struct Nest2dLinearPlacement{instance:Nest2dInstanceKey,distance:f64,angle:f64,translation:[f64;2]}
#[derive(Clone,Debug,Default,PartialEq)]
struct Nest2dLinearResult{placements:Vec<Nest2dLinearPlacement>,unplaced:Vec<Nest2dInstanceKey>}
PREPARE
SERVICE
use std::sync::Arc;
#[derive(Clone)]
struct Rules {linear:Option<Nest2dLinearSnapshot>}
#[derive(Clone,PartialEq)]
struct Stored {run_id:String,source:String,result:Nest2dLinearResult}
#[derive(Clone)]
struct Nest2dSnapshot {rules:Rules,linear_result:Option<Stored>}
fn linear_source_identity(plan:&Nest2dLinearSnapshot)->String { format!("{plan:?}") }
type ToolRunIdentity = u32;
#[derive(Default)]
struct Writer(ToolRunIdentity);
impl Writer { fn rebind(&mut self, identity:ToolRunIdentity){ self.0=identity; } }
struct Session;
impl Session { fn rebind(&mut self,_:Arc<Nest2dSnapshot>) {} }
fn held_stock_preview(head:&Arc<Nest2dSnapshot>,_:&())->Arc<Nest2dSnapshot>{head.clone()}
JOB_SOURCE
struct Nest2dNestRunJob {
    writer:Writer, head:Arc<Nest2dSnapshot>,session:Session,linear:Option<Result<LinearSolve,Refusal>>,
    linear_preparation:Option<LinearSolvePreparation<LinearJobSource>>, fill_curve:bool, linear_uses_accepted:bool,
    held_linear:Option<Arc<Nest2dLinearSnapshot>>, linear_preview_at:usize, linear_progress_at:usize, stock_rebind:bool, held_stock:(),
}
impl Nest2dNestRunJob {
    fn new(head:Arc<Nest2dSnapshot>,fill_curve:bool)->Self {
        let (linear,linear_preparation)=linear_preparation(head.clone(),None,fill_curve,fill_curve);
        Self {writer:Writer::default(),head,session:Session,linear,linear_preparation,fill_curve,linear_uses_accepted:fill_curve,
            held_linear:None,linear_preview_at:0,linear_progress_at:0,stock_rebind:false,held_stock:()}
    }
    fn invalidate_preview(&mut self){}
    JOB_ADVANCE
    JOB_REBIND
}
struct OwnedSource {plan:std::sync::Arc<Nest2dLinearSnapshot>,warm:std::sync::Arc<Vec<Nest2dLinearPlacement>>}
impl LinearSolveSource for OwnedSource {fn plan(&self)->&Nest2dLinearSnapshot{&self.plan} fn accepted(&self)->&[Nest2dLinearPlacement]{&self.warm}}
fn main(){
    let mut plan=Nest2dLinearSnapshot{
        priority:Nest2dLinearPriority::Input,curve:vec![[0.,0.],[OLD_LENGTH,0.]],gap:0.,
        elements:SIZES.into_iter().enumerate().map(|(copy,size)|Nest2dLinearElement{part_id:"beam".into(),copy:copy as u32,start:[0.,0.],end:[size,0.],pinned_distance:None}).collect()
    };
    let mut initial=LinearSolve::new(&plan).unwrap();
    while !initial.advance(1) {}
    let accepted=initial.result();
    assert_eq!(accepted.placements.iter().map(|row|row.distance).collect::<Vec<_>>(),OLD_DISTANCES);
    plan.curve[1][0]=NEW_LENGTH;
    let mut fill=LinearSolve::with_warm(&plan,&accepted.placements).unwrap();
    assert_eq!(fill.display_result().placements,accepted.placements);
    assert!(fill.result().placements.is_empty());
    assert!(!fill.advance(1));
    assert_eq!(fill.display_result().placements,accepted.placements);
    while !fill.advance(1) {}
    assert!(fill.result().unplaced.is_empty());
    assert_eq!(fill.result().placements.iter().map(|row|row.distance).collect::<Vec<_>>(),FILL_DISTANCES);
    assert_eq!(fill.result().placements[0],accepted.placements[0]);
    assert_eq!(fill.result().placements[2],accepted.placements[1]);
    let mut regular=LinearSolve::new(&plan).unwrap();
    while !regular.advance(1) {}
    assert_eq!(regular.result().placements.iter().map(|row|row.distance).collect::<Vec<_>>(),REGULAR_DISTANCES);
    assert!(preserves_warm(&plan,&accepted.placements,fill.result().placements.iter()));
    assert!(!preserves_warm(&plan,&accepted.placements,regular.result().placements.iter()));
    assert!(!preserves_warm(&plan,&regular.result().placements,fill.result().placements.iter()));
    let mut explicit=plan.clone();
    explicit.elements[1].pinned_distance=Some(5.);
    let mut held=LinearSolve::with_warm(&explicit,&accepted.placements).unwrap();
    while !held.advance(1) {}
    assert_eq!(held.result().placements.iter().find(|row|row.instance.copy==1).unwrap().distance,5.);
    let mut restarted=initial.restart_fill(&plan).unwrap().unwrap();
    assert_eq!(restarted.display_result().placements,accepted.placements);
    assert!(!restarted.advance(1));assert!(restarted.advance(3));
    assert_eq!(restarted.result().placements.iter().map(|row|row.distance).collect::<Vec<_>>(),FILL_DISTANCES);
    let mut preview=LinearSolve::with_warm(&plan,&accepted.placements).unwrap();let expected=PREVIEW_COPIES;let examined=EXAMINED_ROWS;
    for i in 0..expected.len(){let rows:Vec<_>=preview.preview_rows().collect();assert_eq!(rows.len(),examined[i]);let visible:Vec<_>=rows.iter().filter(|row|row.visible).map(|row|row.copy).collect();assert_eq!(visible,expected[i]);assert_eq!(visible,preview.display_result().placements.iter().map(|p|p.instance.copy).collect::<Vec<_>>());if i+1<expected.len(){preview.advance(1);}}
    for i in 0..expected.len() {
        let mut source=LinearSolve::with_warm(&plan,&accepted.placements).unwrap();source.advance(i);
        let mut capture=LinearPreviewCapture::new(Arc::new(source));let mut rows=Vec::new();
        for _ in 0..examined[i] { assert_eq!(capture.advance(|row| {if row.visible {rows.push(row.copy)} true}),LinearPreviewCaptureStep::Row); }
        assert_eq!(capture.advance(|_|panic!("done")),LinearPreviewCaptureStep::Done);assert_eq!(rows,expected[i]);
    }
    for i in 0..expected.len() {
        let mut source=LinearSolve::with_warm(&plan,&accepted.placements).unwrap();source.advance(i);
        let source=Arc::new(source);
        for budget in [1,2,7] {
            let mut reference=source.restart_fill(&plan).unwrap().unwrap();
            let mut preparation=LinearSolvePreparation::new(LiveLinearSolveSource::new(Arc::new(plan.clone()),source.clone()).unwrap());
            assert!(preparation.advance(0).unwrap().is_none());
            let mut staged=loop{let before=preparation.progress().0;let next=preparation.advance(budget).unwrap();assert!(preparation.progress().0-before<=budget);if let Some(s)=next{break s;}};
            while !reference.advance(1) {} while !staged.advance(1) {}
            assert_eq!(staged.result().placements,reference.result().placements);
        }
        let mut held_plan=plan.clone();held_plan.elements[1].pinned_distance=Some(5.);
        let mut reference=source.restart_fill(&held_plan).unwrap().unwrap();
        let mut preparation=LinearSolvePreparation::new(LiveLinearSolveSource::new(Arc::new(held_plan),source.clone()).unwrap());
        let mut staged=loop{if let Some(s)=preparation.advance(1).unwrap(){break s}};
        while !reference.advance(1) {} while !staged.advance(1) {}
        assert_eq!(staged.result().placements,reference.result().placements);
        assert_eq!(staged.result().placements.iter().find(|row|row.instance.copy==1).unwrap().distance,5.);
    }
    let source=Arc::new(LinearSolve::with_warm(&plan,&accepted.placements).unwrap());
    let mut stopped=LinearPreviewCapture::new(source.clone());stopped.cancel();assert_eq!(stopped.advance(|_|panic!("cancelled")),LinearPreviewCaptureStep::Cancelled);
    let mut refused=LinearPreviewCapture::new(source);assert_eq!(refused.advance(|_|false),LinearPreviewCaptureStep::Refused);assert_eq!(refused.advance(|_|panic!("refused")),LinearPreviewCaptureStep::Refused);
    let mut partial=LinearSolve::with_warm(&plan,&accepted.placements).unwrap();
    assert!(!partial.advance(1));assert_eq!(partial.display_result().placements,accepted.placements);
    let mut from_partial=partial.restart_fill(&plan).unwrap().unwrap();
    assert_eq!(from_partial.display_result().placements,accepted.placements);
    partial.cancel();assert!(partial.restart_fill(&plan).unwrap().is_none());
    while !from_partial.advance(1) {};
    assert_eq!(from_partial.result().placements,restarted.result().placements);
    assert_eq!(initial.result().placements,accepted.placements);
    let problem=Problem{curve:vec![Point{x:0.,y:0.},Point{x:20.,y:0.}],elements:SIZES.into_iter().enumerate().map(|(copy,size)|Element{instance:InstanceId::new(0,copy as u32),start:Point{x:0.,y:0.},end:Point{x:size,y:0.}}).collect(),gap:0.};
    let mut seeds:Vec<WarmPlacement>=accepted.placements.iter().map(|p|WarmPlacement{instance:InstanceId::new(0,p.instance.copy),distance:p.distance,angle:p.angle,translation:Point{x:p.translation[0],y:p.translation[1]}}).collect();seeds.push(seeds[0]);seeds.push(WarmPlacement{instance:InstanceId::new(77,0),..seeds[0]});seeds.push(WarmPlacement{instance:InstanceId::new(0,1),distance:5.,..seeds[0]});
    let mut staged_engine=Nester::prepare_warm(problem.clone(),vec![],seeds.iter().copied()).unwrap();assert!(staged_engine.advance(0).is_none());assert_eq!(staged_engine.index_total(),problem.elements.len());for i in 0..staged_engine.index_total()+seeds.len(){assert!(staged_engine.advance(1).is_none());assert_eq!(staged_engine.progress(),i+1);}assert!(staged_engine.advance(1).is_none());assert_eq!(staged_engine.occupancy_progress(),Some((0,OCCUPANCY_COUNT)));for i in 0..OCCUPANCY_COUNT {assert!(staged_engine.advance(0).is_none());assert_eq!(staged_engine.occupancy_progress(),Some((i,OCCUPANCY_COUNT)));assert!(staged_engine.advance(1).is_none());assert_eq!(staged_engine.occupancy_progress(),Some((i+1,OCCUPANCY_COUNT)));}let mut staged_engine=staged_engine.advance(1).unwrap();let mut batch_engine=Nester::with_pins_and_warm(problem.clone(),vec![],&seeds).unwrap();loop{let a=staged_engine.advance();let b=batch_engine.advance();assert_eq!(a,b);if a==Step::Done{break;}}
    let pinned=vec![Pin{instance:InstanceId::new(0,1),distance:13.}];
    for cut in 0..=OCCUPANCY_COUNT+1 {let mut stopped=Nester::prepare_warm(problem.clone(),pinned.clone(),seeds.iter().copied()).unwrap();let index_total=stopped.index_total();for _ in 0..index_total+seeds.len()+1+cut {assert!(stopped.advance(1).is_none());}assert_eq!(stopped.occupancy_progress(),Some((cut,OCCUPANCY_COUNT+1)));drop(stopped);}
    let mut staged=Nester::prepare_warm(problem.clone(),pinned.clone(),seeds.iter().copied()).unwrap();let mut staged=loop{if let Some(done)=staged.advance(1){break done}};let mut batch=Nester::with_pins_and_warm(problem,pinned,&seeds).unwrap();loop{let a=staged.advance();let b=batch.advance();assert_eq!(a,b);if a==Step::Done{break}}
    let source_plan=std::sync::Arc::new(plan.clone());let source_warm=std::sync::Arc::new(accepted.placements.clone());let total=source_plan.elements.len()+2*source_warm.len()+source_plan.elements.len()+source_plan.curve.len()+OCCUPANCY_COUNT+3*source_plan.curve.len()+2*source_plan.elements.len()+3*(source_plan.curve.len()-1).next_power_of_two()+8;
    for cut in 0..total+5 {let mut cursor=LinearSolvePreparation::new(OwnedSource{plan:source_plan.clone(),warm:source_warm.clone()});assert!(cursor.advance(0).unwrap().is_none());for _ in 0..cut{assert!(cursor.advance(1).unwrap().is_none());}assert!(!cursor.retire(0));while !cursor.retire(1) {} drop(cursor);assert_eq!(std::sync::Arc::strong_count(&source_plan),1);}
    for budget in [1,2,7] {let mut cursor=LinearSolvePreparation::new(OwnedSource{plan:source_plan.clone(),warm:source_warm.clone()});let mut staged=loop{let before=cursor.progress().0;let next=cursor.advance(budget).unwrap();assert!(cursor.progress().0-before<=budget);if let Some(s)=next{break s;}};assert_eq!(cursor.progress(),(total,total));assert_eq!(staged.display_result().placements,*source_warm);while !staged.advance(1){}assert_eq!(staged.result().placements,restarted.result().placements);}
    let mut invalid=plan.clone();invalid.elements[1].part_id.clear();let mut bad=LinearSolvePreparation::new(BorrowedLinearSolveSource::new(&invalid,&[]));assert!(bad.advance(1).unwrap().is_none());let refusal=loop{match bad.advance(1){Err(e)=>break e,Ok(Some(_))=>panic!("invalid input accepted"),Ok(None)=>{}}};assert_eq!(refusal,Refusal::Element);assert!(LinearSolve::new(&invalid).is_err());
    let mut invalid=plan.clone();invalid.elements[1].pinned_distance=Some(INVALID_PIN);let mut bad=LinearSolvePreparation::new(BorrowedLinearSolveSource::new(&invalid,&[]));while bad.phase!=InputPhase::RefusalRetire{assert!(bad.advance(1).unwrap().is_none());}let mut retired=0;loop{let before=bad.progress().0;let result=bad.advance(1);assert!(bad.progress().0-before<=1);retired+=1;match result{Err(error)=>{assert_eq!(error,Refusal::Pin);break},Ok(Some(_))=>panic!("invalid pin accepted"),Ok(None)=>{}}}assert!(retired>=MIN_CLEANUP_TURNS);assert!(bad.progress().0<=bad.progress().1);
    let mut invalid=plan.clone();invalid.curve.clear();let mut bad=LinearSolvePreparation::new(BorrowedLinearSolveSource::new(&invalid,&[]));let refused=loop{match bad.advance(1){Err(_)=>break true,Ok(Some(_))=>break false,Ok(None)=>{}}};assert!(refused);assert!(LinearSolve::new(&invalid).is_err());
    let head=Arc::new(Nest2dSnapshot{rules:Rules{linear:Some(plan.clone())},linear_result:Some(Stored{run_id:"original".into(),source:linear_source_identity(&plan),result:Nest2dLinearResult{placements:accepted.placements.clone(),unplaced:vec![]}})});
    let mut job=Nest2dNestRunJob::new(head.clone(),true);assert!(job.linear.is_none());assert!(!job.advance_linear_preparation(8,&mut ||true));assert_eq!(job.linear_preparation.as_ref().unwrap().progress().0,0);
    assert!(!job.advance_linear_preparation(1,&mut ||false));assert_eq!(job.linear_preparation.as_ref().unwrap().progress().0,1);while !job.advance_linear_preparation(1,&mut ||false){}let solver=job.linear.as_mut().unwrap().as_mut().unwrap();assert_eq!(solver.display_result().placements,accepted.placements);while !solver.advance(1){}assert_eq!(solver.result().placements.iter().map(|p|p.distance).collect::<Vec<_>>(),FILL_DISTANCES);
    let mut held=plan.clone();held.curve[1][0]=OLD_LENGTH;let (linear,prep)=linear_preparation(head.clone(),Some(Arc::new(held)),false,false);job.linear=linear;job.linear_preparation=prep;while !job.advance_linear_preparation(2,&mut ||false){}let solver=job.linear.as_mut().unwrap().as_mut().unwrap();while !solver.advance(1){}assert_eq!(solver.result().placements.iter().map(|p|p.distance).collect::<Vec<_>>(),OLD_DISTANCES);
    let mut large=plan.clone();large.elements=(0..20000).map(|copy|Nest2dLinearElement{part_id:"beam".into(),copy,start:[0.,0.],end:[1.,0.],pinned_distance:None}).collect();let source=Arc::new(Nest2dSnapshot{rules:Rules{linear:Some(large)},linear_result:None});let mut staged_job=Nest2dNestRunJob::new(source,false);assert!(!staged_job.advance_linear_preparation(8,&mut ||false));assert_eq!(staged_job.linear_preparation.as_ref().unwrap().progress(),(8,20002));
    let mut invalid_large=plan.clone();invalid_large.elements=(0..20000).map(|copy|Nest2dLinearElement{part_id:"beam".into(),copy,start:[0.,0.],end:[1.,0.],pinned_distance:if copy==19999{Some(INVALID_PIN)}else{None}}).collect();let mut rejected=LinearSolvePreparation::new(BorrowedLinearSolveSource::new(&invalid_large,&[]));while rejected.phase!=InputPhase::RefusalRetire{let before=rejected.progress().0;assert!(rejected.advance(7).unwrap().is_none());assert!(rejected.progress().0.saturating_sub(before)<=7);}let mut drained=0;loop{let before=rejected.progress().0;let outcome=rejected.advance(7);let after=rejected.progress().0;assert!(after.saturating_sub(before)<=7);drained+=after-before;match outcome{Err(error)=>{assert_eq!(error,Refusal::Pin);break},Ok(Some(_))=>panic!("invalid large pin accepted"),Ok(None)=>{}}}assert!(drained>invalid_large.elements.len());
    let absent=Arc::new(Nest2dSnapshot{rules:Rules{linear:None},linear_result:None});let (linear,preparation)=linear_preparation(absent,None,true,true);assert!(matches!(linear,Some(Err(Refusal::Curve)))&&preparation.is_none());
    let mut latest=Nest2dSnapshot {rules:Rules{linear:Some(plan.clone())},linear_result:None};
    let mut parent=Nest2dNestRunJob::new(Arc::new(latest.clone()),false);
    while !parent.advance_linear_preparation(2,&mut ||false) {}
    latest.linear_result=Some(Stored {run_id:"stale".into(),source:"older-plan".into(),result:fill.result().clone()});
    parent.rebind(1,Arc::new(latest.clone()));
    while !parent.advance_linear_preparation(2,&mut ||false) {}
    assert!(parent.linear.as_ref().unwrap().as_ref().unwrap().display_result().placements.is_empty());
    latest.linear_result=Some(Stored {run_id:"child".into(),source:linear_source_identity(&plan),result:fill.result().clone()});
    parent.rebind(2,Arc::new(latest.clone()));
    assert_eq!(parent.writer.0,2);
    assert!(!parent.advance_linear_preparation(0,&mut ||true));
    while !parent.advance_linear_preparation(2,&mut ||false) {}
    assert_eq!(parent.linear.as_ref().unwrap().as_ref().unwrap().display_result().placements,fill.result().placements);
    parent.rebind(3,Arc::new(latest.clone()));
    assert!(parent.linear_preparation.is_none());
    latest.linear_result=None;
    parent.rebind(4,Arc::new(latest));
    while !parent.advance_linear_preparation(2,&mut ||false) {}
    assert!(parent.linear.as_ref().unwrap().as_ref().unwrap().display_result().placements.is_empty());
    initial.cancel();assert!(initial.restart_fill(&plan).unwrap().is_none());
}
'''
for key,value in {
    "ENGINE":json.dumps(str(engine),ensure_ascii=False),"PREPARE":prepare,"SERVICE":service,"JOB_SOURCE":job_source,"JOB_ADVANCE":job_advance,"JOB_REBIND":job_rebind,
    "OCCUPANCY_COUNT":str(occupancy_count),
    "INVALID_PIN":str(float(preparation["lateInvalidPin"])),"MIN_CLEANUP_TURNS":str(preparation["minimumCleanupTurns"]),
    "OLD_LENGTH":str(float(fixture["oldLength"])),"NEW_LENGTH":str(float(fixture["newLength"])),
    "SIZES":str(list(map(float,sizes))),"OLD_DISTANCES":str(list(map(float,old))),
    "FILL_DISTANCES":str(list(map(float,fixture["filledDistances"]))),"REGULAR_DISTANCES":str(list(map(float,fixture["regularDistances"]))),
    "PREVIEW_COPIES":"vec!["+",".join("vec!["+",".join(str(i)+"u32" for i in row)+"]" for row in transition["previewCopies"])+"]",
    "EXAMINED_ROWS":"vec!["+",".join(str(i)+"usize" for i in transition["examinedRows"])+"]"
}.items():
    driver=driver.replace(key,value)
scratch=Path(__file__).parent/"🗑️generated"
scratch.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=scratch) as work:
    src=Path(work)/"check.rs"
    binary=Path(work)/("check.exe" if os.name=="nt" else "check")
    foundation=Path(work)/"libsemio_s_plugin_nest_foundation.rlib"
    linear=Path(work)/"libsemio_s_plugin_nest_linear.rlib"
    rustc=["rustup","run","stable","rustc","--edition=2021"]
    subprocess.run(rustc+["--crate-name","semio_s_plugin_nest_foundation","--crate-type=lib",str(engine.parent.parent/"🏛️foundation/🦀️.rs"),"-o",str(foundation)],check=True)
    subprocess.run(rustc+["--crate-name","semio_s_plugin_nest_linear","--crate-type=lib",str(engine),"--extern",f"semio_s_plugin_nest_foundation={foundation}","-o",str(linear)],check=True)
    src.write_text(driver)
    subprocess.run(["rustup","run","stable","rustc","--edition=2021",str(src),"-o",str(binary)],check=True)
    subprocess.run([str(binary)],check=True)
print("Actual curve fill retained accepted transforms, placed the remaining element, and rejected stale warm acceptance.")
