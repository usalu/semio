use super::*;

//#region 🧸️Fixtures
// Synthetic 3-node DAG: a "root" entity feeding two "leaf" entities, each Value = i64 sum of
// its own weight plus every ancestor's weight — smallest fixture that exercises root vs. chain
// hashing, multi-parent folding (leaf_both has two parents), and per-entity incrementality.
#[derive(Clone, Debug, Default)]
pub(crate) struct DagSnapshot {
    pub(crate) weights: BTreeMap<&'static str, i64>,
}

pub(crate) struct WeightSum;
impl InferredField<DagSnapshot> for WeightSum {
    type Dependency = Vec<u8>;
    type Key = String;
    type Value = i64;
    const FIELD_ID: &'static str = "test.dag.weight-sum";
    const SCHEMA_VERSION: u32 = 1;
    fn reads() -> &'static [&'static str] {
        &["weights"]
    }
    fn plan(_snapshot: &DagSnapshot) -> Vec<InferenceStep<Self::Key>> {
        vec![
            InferenceStep { key: "root".to_string(), parents: vec![] },
            InferenceStep { key: "leaf_a".to_string(), parents: vec!["root".to_string()] },
            InferenceStep { key: "leaf_b".to_string(), parents: vec!["root".to_string()] },
            InferenceStep { key: "leaf_both".to_string(), parents: vec!["leaf_a".to_string(), "leaf_b".to_string()] },
        ]
    }
    fn dep_input(snapshot: &DagSnapshot, key: &Self::Key, _parents: &[Self::Key]) -> Vec<u8> {
        snapshot.weights.get(key.as_str()).copied().unwrap_or(0).to_le_bytes().to_vec()
    }
    fn compute(snapshot: &DagSnapshot, key: &Self::Key, parents: &[Self::Value]) -> Self::Value {
        snapshot.weights.get(key.as_str()).copied().unwrap_or(0) + parents.iter().sum::<i64>()
    }
}

pub(crate) async fn base_snapshot() -> DagSnapshot {
    DagSnapshot { weights: BTreeMap::from([("root", 1), ("leaf_a", 2), ("leaf_b", 3), ("leaf_both", 4)]) }
}
//#endregion 🧸️Fixtures

//#region 🧪️SteppedDriver
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone)]
pub(crate) struct SlowSnapshot {
    pub(crate) nodes: Vec<(String, i64, Vec<String>)>,
    pub(crate) slices: usize,
    pub(crate) computes: Arc<AtomicUsize>,
    pub(crate) cancelled: Arc<AtomicUsize>,
}

impl SlowSnapshot {
    pub(crate) fn from_fixture(fixture: &serde_json::Value) -> Self {
        let nodes = fixture["nodes"].as_array().unwrap().iter().map(|node| (node["key"].as_str().unwrap().to_string(), node["weight"].as_i64().unwrap(), node["parents"].as_array().unwrap().iter().map(|parent| parent.as_str().unwrap().to_string()).collect())).collect();
        Self { nodes, slices: fixture["slices"].as_u64().unwrap() as usize, computes: Arc::default(), cancelled: Arc::default() }
    }

    pub(crate) fn weight(&self, key: &str) -> i64 {
        self.nodes.iter().find(|(name, _, _)| name == key).map_or(0, |(_, weight, _)| *weight)
    }
}

pub(crate) struct SlowJob {
    pub(crate) remaining: usize,
    pub(crate) total: usize,
    pub(crate) cancelled: Option<Arc<AtomicUsize>>,
}

impl InferencePending for SlowJob {
    fn cancel(&mut self) {
        if let Some(cancelled)=self.cancelled.as_ref(){cancelled.fetch_add(1, Ordering::SeqCst);}
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
    fn close_original(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        let Some(original)=self.cancelled.as_ref()else{return Ok(true)};let grant=cx.retained_grant();
        if cx.retirement_should_yield()||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes < size_of::<Arc<AtomicUsize>>(){return Ok(false)}
        if Arc::strong_count(original)<=1{return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"fixture cancellation witness must retain its actual original").into())}
        cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Arc<AtomicUsize>>(),..Default::default()})?;cx.consume_fuel(1);self.cancelled=None;Ok(true)
    }
    fn original_box_release_bytes(&self)->Option<usize>{self.cancelled.is_none().then_some(size_of::<Self>())}
}

pub(crate) struct SlowWeightSum;
impl InferredField<SlowSnapshot> for SlowWeightSum {
    type Key = String;
    type Value = i64;
    type Dependency = Vec<i64>;
    const FIELD_ID: &'static str = "test.dag.slow-weight-sum";
    const SCHEMA_VERSION: u32 = 1;
    fn reads() -> &'static [&'static str] {
        &["nodes"]
    }
    fn plan(snapshot: &SlowSnapshot) -> Vec<InferenceStep<Self::Key>> {
        snapshot.nodes.iter().map(|(key, _, parents)| InferenceStep { key: key.clone(), parents: parents.clone() }).collect()
    }





    fn dep_input(snapshot: &SlowSnapshot, key: &Self::Key, _parents: &[Self::Key]) -> Self::Dependency {
        vec![snapshot.weight(key)]
    }
    fn compute(snapshot: &SlowSnapshot, key: &Self::Key, parents: &[Self::Value]) -> Self::Value {
        snapshot.computes.fetch_add(1, Ordering::SeqCst);
        snapshot.weight(key) + parents.iter().sum::<i64>()
    }

}

pub(crate) fn stepped_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🪜️stepped-driver/🔣️.json")).unwrap()
}

pub(crate) fn expected_values(fixture: &serde_json::Value) -> BTreeMap<String, i64> {
    serde_json::from_value(fixture["expected"].clone()).unwrap()
}

pub(crate) fn original_inference_fixture_caller(items:usize)->(semio_framework_job::OriginalJobFixtureCaller,semio_framework_value::RetainedCloneGrant){
 let law=stepped_fixture();let p=&law["caller"];let raw=p["stock"].as_array().unwrap();let stock=semio_framework_value::RetainedCloneGrant{maximum_items:raw[0].as_u64().unwrap()as usize,maximum_copy_bytes:raw[1].as_u64().unwrap()as usize,maximum_capacity_bytes:raw[2].as_u64().unwrap()as usize,maximum_release_bytes:raw[3].as_u64().unwrap()as usize,maximum_depth:raw[4].as_u64().unwrap()as usize};
 (semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(p["operation"].as_u64().unwrap()),semio_framework_job::Generation(p["generation"].as_u64().unwrap()),stock,||Some(1),p["deadlineUs"].as_u64().unwrap(),p["fuel"].as_u64().unwrap()),semio_framework_value::RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:4096,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64})
}

pub(crate) fn close_stepped(caller:&mut semio_framework_job::OriginalJobFixtureCaller,grant:semio_framework_value::RetainedCloneGrant,cursor:&mut InferenceCursor<String>,values:&mut InferenceValues<i64>){
 for _ in 0..10000{
  let(result,born,freed)=semio_framework_trace_memory_testing::observe_backing(||caller.turn(grant,|cx|{let turn=|failure:InferenceWorkFailure|match failure{InferenceWorkFailure::Original(failure)=>failure,other=>panic!("{other:?}")};if !cursor.close_original_pending_step(cx).map_err(turn)?{return Ok(false)}if !values.close_step(cx).map_err(turn)?{return Ok(false)}cursor.close_original_plan_step(cx).map_err(turn)}).unwrap());
  assert_eq!((born,freed),(caller.receipt().retained_capacity_bytes,caller.receipt().released_bytes));if result{return}
 }panic!("same original driver owners did not finish paid close");
}

pub(crate) fn stepped_projection(snapshot:&SlowSnapshot,values:&InferenceValues<i64>)->BTreeMap<String,i64>{values.iter().map(|(ordinal,value)|(snapshot.nodes[ordinal].0.clone(),*value)).collect()}

pub(crate) fn run_stepped(snapshot:&SlowSnapshot,mut cache:Option<&mut OriginalInferenceCache<i64>>,items:usize)->(BTreeMap<String,i64>,usize,usize){
 let mut cursor=InferenceCursor::new();let mut values=InferenceValues::new();let(mut calls,mut spent)=(0,0);let mut progress=0.0;let(mut caller,grant)=original_inference_fixture_caller(items);
 loop{
  let(report,born,freed)=semio_framework_trace_memory_testing::observe_backing(||caller.turn(grant,|cx|Ok(infer_field_step::<SlowSnapshot,SlowWeightSum>(snapshot,snapshot,cache.as_deref_mut(),&mut cursor,&mut values,cx))).unwrap().unwrap());
  assert_eq!((born,freed),(caller.receipt().retained_capacity_bytes,caller.receipt().released_bytes));assert!(report.fuel_used<=items);assert!(report.progress>=progress);progress=report.progress;calls+=1;spent+=report.fuel_used;assert!(calls<10000);
  if report.done{let projection=stepped_projection(snapshot,&values);close_stepped(&mut caller,grant,&mut cursor,&mut values);caller.retire(grant);return(projection,calls,spent)}
 }
}

pub(crate) struct OriginalPlanSnapshot{pub(crate) nodes:Vec<String>,pub(crate) links:Vec<(String,String)>}
pub(crate) struct OriginalPlanField;
impl InferredField<OriginalPlanSnapshot>for OriginalPlanField{
 type Key=String;type Value=i64;type Dependency=Vec<u8>;
 const FIELD_ID:&'static str="test.original.inference.plan";const SCHEMA_VERSION:u32=1;
 fn reads()->&'static[&'static str]{&["nodes","links"]}
 fn plan(_snapshot:&OriginalPlanSnapshot)->Vec<InferenceStep<String>>{panic!("whole planning is not the original funded route")}



 fn dep_input(_snapshot:&OriginalPlanSnapshot,_key:&String,_parents:&[String])->Vec<u8>{panic!("dependency is outside this planning law")}
 fn compute(_snapshot:&OriginalPlanSnapshot,_key:&String,_parents:&[i64])->i64{panic!("compute is outside this planning law")}
}
pub(crate) fn original_inference_scope_clock()->Option<u64>{Some(1)}

impl OriginalInferredField<DagSnapshot> for WeightSum {
 type Source=DagSnapshot;
 fn validate_source(snapshot:&DagSnapshot,source:&Self::Source,cx:&semio_framework_job::StepContext<'_>)->Result<(),InferenceWorkFailure>{cx.original_source_parent()?.validate_borrowed_context(cx)?;if !std::ptr::eq(snapshot,source){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"native test inference changed its original input owner").into())}Ok(())}
fn compute_step(_snapshot:&DagSnapshot,_source:&Self::Source,_key:&Self::Key,_parents:&[Self::Value],_pending:&mut Option<Box<dyn InferencePending>>,_cx:&mut semio_framework_job::StepContext<'_>)->Result<ComputeStep<Self::Value>,InferenceWorkFailure>{Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"authored field has no original compute_step producer").into())}
fn compute_cyclic_step(_snapshot:&DagSnapshot,_source:&Self::Source,_key:&Self::Key,_pending:&mut Option<Box<dyn InferencePending>>,_cx:&mut semio_framework_job::StepContext<'_>)->Result<ComputeStep<Self::Value>,InferenceWorkFailure>{Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"authored field has no original compute_cyclic_step producer").into())}
}

impl OriginalInferredField<SlowSnapshot> for SlowWeightSum {
 type Source=SlowSnapshot;
 fn validate_source(snapshot:&SlowSnapshot,source:&Self::Source,cx:&semio_framework_job::StepContext<'_>)->Result<(),InferenceWorkFailure>{cx.original_source_parent()?.validate_borrowed_context(cx)?;if !std::ptr::eq(snapshot,source){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"native test inference changed its original input owner").into())}Ok(())}
fn plan_source_extent(snapshot:&SlowSnapshot,_source:&Self::Source)->Option<(usize,usize)>{Some((snapshot.nodes.len(),snapshot.nodes.iter().map(|row|row.2.len()).sum()))}
fn plan_source_node<'view>(snapshot:&'view SlowSnapshot,_source:&'view Self::Source,ordinal:usize)->Option<&'view str>{snapshot.nodes.get(ordinal).map(|row|row.0.as_str())}
fn plan_source_key<'view>(snapshot:&'view SlowSnapshot,_source:&'view Self::Source,ordinal:usize)->Option<&'view String>{snapshot.nodes.get(ordinal).map(|row|&row.0)}
fn plan_source_link<'view>(snapshot:&'view SlowSnapshot,_source:&'view Self::Source,mut ordinal:usize)->Option<(&'view str,&'view str)>{for row in &snapshot.nodes{if ordinal<row.2.len(){return Some((row.2[ordinal].as_str(),row.0.as_str()))}ordinal-=row.2.len()}None}
fn clone_original_parent(original:&i64,output:&mut Option<i64>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,InferenceWorkFailure>{
        if output.is_some(){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"fixture parent donor is occupied").into())}
        if !original_field_metadata(cx,size_of::<i64>())?{return Ok(false)}*output=Some(*original);Ok(true)
    }
fn compute_step(snapshot: &SlowSnapshot,_source:&Self::Source, key: &Self::Key, parents: &[Self::Value], pending:&mut Option<Box<dyn InferencePending>>,cx:&mut semio_framework_job::StepContext<'_>)->Result<ComputeStep<Self::Value>,InferenceWorkFailure> {
        if pending.is_none(){
            let grant=cx.retained_grant();let copy=size_of::<SlowJob>()+size_of::<Arc<AtomicUsize>>();let capacity=size_of::<SlowJob>();
            if cx.should_yield()||cx.is_cancelled()||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copy||grant.maximum_capacity_bytes<capacity{return Ok(ComputeStep::Working{fuel_used:0,progress:0.0})}
            cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:capacity,..Default::default()})?;cx.consume_fuel(1);
            *pending=Some(Box::new(SlowJob{remaining:snapshot.slices,total:snapshot.slices,cancelled:Some(Arc::clone(&snapshot.cancelled))}));return Ok(ComputeStep::Working{fuel_used:1,progress:0.0})
        }
        let job = pending.as_mut().unwrap();
        let job = job.as_any_mut().downcast_mut::<SlowJob>().ok_or_else(|| InferenceFault::new("test.pending-type", "the pending slot holds another job"))?;
        let copy=if job.remaining==1{size_of::<i64>()}else{0};if !original_field_metadata(cx,copy)?{return Ok(ComputeStep::Working{fuel_used:0,progress:1.0-job.remaining as f32/job.total as f32})}
        let spent=1;job.remaining=job.remaining.checked_sub(1).expect("fixture pending producer advances once");
        if job.remaining > 0 {
            return Ok(ComputeStep::Working { fuel_used: spent, progress: 1.0 - job.remaining as f32 / job.total as f32 });
        }
        Ok(ComputeStep::Done { value: Self::compute(snapshot, key, parents), fuel_used: spent })
    }
fn compute_cyclic_step(_snapshot:&SlowSnapshot,_source:&Self::Source,_key:&Self::Key,_pending:&mut Option<Box<dyn InferencePending>>,_cx:&mut semio_framework_job::StepContext<'_>)->Result<ComputeStep<Self::Value>,InferenceWorkFailure>{Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"authored field has no original compute_cyclic_step producer").into())}
}

impl OriginalInferredField<OriginalPlanSnapshot>for OriginalPlanField{
 type Source=OriginalPlanSnapshot;
 fn validate_source(snapshot:&OriginalPlanSnapshot,source:&Self::Source,cx:&semio_framework_job::StepContext<'_>)->Result<(),InferenceWorkFailure>{cx.original_source_parent()?.validate_borrowed_context(cx)?;if !std::ptr::eq(snapshot,source){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"native test inference changed its original input owner").into())}Ok(())}
fn plan_source_extent(snapshot:&OriginalPlanSnapshot,_source:&Self::Source)->Option<(usize,usize)>{Some((snapshot.nodes.len(),snapshot.links.len()))}
fn plan_source_node<'view>(snapshot:&'view OriginalPlanSnapshot,_source:&'view Self::Source,index:usize)->Option<&'view str>{snapshot.nodes.get(index).map(String::as_str)}
fn plan_source_link<'view>(snapshot:&'view OriginalPlanSnapshot,_source:&'view Self::Source,index:usize)->Option<(&'view str,&'view str)>{snapshot.links.get(index).map(|(from,to)|(from.as_str(),to.as_str()))}
fn compute_step(_snapshot:&OriginalPlanSnapshot,_source:&Self::Source,_key:&Self::Key,_parents:&[Self::Value],_pending:&mut Option<Box<dyn InferencePending>>,_cx:&mut semio_framework_job::StepContext<'_>)->Result<ComputeStep<Self::Value>,InferenceWorkFailure>{Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"authored field has no original compute_step producer").into())}
fn compute_cyclic_step(_snapshot:&OriginalPlanSnapshot,_source:&Self::Source,_key:&Self::Key,_pending:&mut Option<Box<dyn InferencePending>>,_cx:&mut semio_framework_job::StepContext<'_>)->Result<ComputeStep<Self::Value>,InferenceWorkFailure>{Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"authored field has no original compute_cyclic_step producer").into())}
}


pub(crate) fn original_field_metadata(cx:&mut semio_framework_job::StepContext<'_>,copy:usize)->Result<bool,InferenceWorkFailure>{
    let grant=cx.retained_grant();if cx.should_yield()||cx.is_cancelled()||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copy{return Ok(false)}
    cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})?;cx.consume_fuel(1);Ok(true)
}
