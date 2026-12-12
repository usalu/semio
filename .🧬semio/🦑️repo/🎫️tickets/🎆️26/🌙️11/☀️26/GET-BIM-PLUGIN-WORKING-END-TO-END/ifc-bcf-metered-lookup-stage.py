from pathlib import Path
import difflib,hashlib,json
r=Path('🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference');changes={};new={}
def edit(p,a,b):
 s=changes.get(p,p.read_text());assert s.count(a)==1,(str(p),a[:70],s.count(a));changes[p]=s.replace(a,b,1)
trait=r/'🎯️inferred-field-and-config/🦀️.rs'
marker="/// 🎟️ Native field work borrows its defining retained source through every original driver phase."
contract='''/// 🔎️ Identifies one source-owned graph row borrowed by the original planner.
#[derive(Clone, Copy)]
pub enum OriginalPlanRead { Node(usize), Link(usize), Key(usize) }

/// 🪪️ A borrowed value whose source owner remains retained throughout the original turn.
pub enum OriginalPlanReadValue<'a, K> { Node(&'a str), Link(&'a str, &'a str), Key(&'a K) }

'''
edit(trait,marker,contract+marker)
marker=" type Source:?Sized;\n"
add=''' type Source:?Sized;
 /// 📏️ Quotes the work for one actual source-owned lookup without reading its payload.
 fn plan_source_read_work(snapshot:&P,source:&Self::Source,read:OriginalPlanRead)->Result<u64,semio_framework_value::ValueError>;
 /// 🎟️ Performs a quoted lookup only within the given original-work allowance and reports the work spent.
 fn plan_source_read<'a>(snapshot:&'a P,source:&'a Self::Source,read:OriginalPlanRead,maximum:u64)->semio_framework_value::RetainedWorkOutcome<Option<OriginalPlanReadValue<'a,Self::Key>>>;
'''
edit(trait,marker,add)
plan=r/'🧭️plan/🦀️.rs'
edit(plan,"  let node=|source|F::plan_source_node(snapshot,original,source).ok_or_else(source_changed);\n","")
edit(plan,"    let a=node(self.source)?;let b=node(*self.nodes.get(self.scan).ok_or_else(source_changed)?)?;","    let candidate=*self.nodes.get(self.scan).ok_or_else(source_changed)?;\n    let Some((a,b))=read_names::<P,F>(snapshot,original,OriginalPlanRead::Node(self.source),OriginalPlanRead::Node(candidate),cx)? else{return Ok(false)};")
edit(plan,"    let(from,to)=F::plan_source_link(snapshot,original,self.source).ok_or_else(source_changed)?;\n    let target=if self.phase==2{from}else{to};let candidate=node(*self.nodes.get(self.scan).ok_or_else(source_changed)?)?;","    let ordinal=*self.nodes.get(self.scan).ok_or_else(source_changed)?;\n    let Some((link,candidate))=read_link_name::<P,F>(snapshot,original,self.source,ordinal,cx)? else{return Ok(false)};\n    let target=if self.phase==2{link.0}else{link.1};")
helper='''
fn source_budget<P,F:OriginalInferredField<P>>(snapshot:&P,source:&F::Source,reads:&[OriginalPlanRead],cx:&StepContext<'_>)->Result<Option<u64>,InferenceWorkFailure>{
 let mut work=0u64;for read in reads { work=work.checked_add(F::plan_source_read_work(snapshot,source,*read)?).ok_or_else(||ValueError::invariant("original source read work overflow"))?; }
 let grant=cx.retained_grant();if cx.is_cancelled()||cx.should_yield()||grant.maximum_items==0||grant.maximum_depth==0||cx.fuel_remaining()<=work{return Ok(None)}Ok(Some(work))
}
fn source_read<'a,P,F:OriginalInferredField<P>>(snapshot:&'a P,source:&'a F::Source,read:OriginalPlanRead,cx:&mut StepContext<'_>)->Result<OriginalPlanReadValue<'a,F::Key>,InferenceWorkFailure>{
 let quote=F::plan_source_read_work(snapshot,source,read)?;let outcome=F::plan_source_read(snapshot,source,read,quote);cx.consume_work(outcome.work);
 if outcome.work>u128::from(quote){return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original source read exceeded its work quote").into())}
 outcome.result?.ok_or_else(||ValueError::invariant("admitted original source read did not return its row").into())
}
fn read_names<'a,P,F:OriginalInferredField<P>>(snapshot:&'a P,source:&'a F::Source,a:OriginalPlanRead,b:OriginalPlanRead,cx:&mut StepContext<'_>)->Result<Option<(&'a str,&'a str)>,InferenceWorkFailure>{
 if source_budget::<P,F>(snapshot,source,&[a,b],cx)?.is_none(){return Ok(None)}
 let OriginalPlanReadValue::Node(a)=source_read::<P,F>(snapshot,source,a,cx)? else{return Err(source_changed().into())};
 let OriginalPlanReadValue::Node(b)=source_read::<P,F>(snapshot,source,b,cx)? else{return Err(source_changed().into())};Ok(Some((a,b)))
}
fn read_link_name<'a,P,F:OriginalInferredField<P>>(snapshot:&'a P,source:&'a F::Source,edge:usize,node:usize,cx:&mut StepContext<'_>)->Result<Option<((&'a str,&'a str),&'a str)>,InferenceWorkFailure>{
 let a=OriginalPlanRead::Link(edge);let b=OriginalPlanRead::Node(node);if source_budget::<P,F>(snapshot,source,&[a,b],cx)?.is_none(){return Ok(None)}
 let OriginalPlanReadValue::Link(from,to)=source_read::<P,F>(snapshot,source,a,cx)? else{return Err(source_changed().into())};
 let OriginalPlanReadValue::Node(name)=source_read::<P,F>(snapshot,source,b,cx)? else{return Err(source_changed().into())};Ok(Some(((from,to),name)))
}
pub(super) fn read_key<'a,P,F:OriginalInferredField<P>>(snapshot:&'a P,source:&'a F::Source,ordinal:usize,cx:&mut StepContext<'_>)->Result<Option<&'a F::Key>,InferenceWorkFailure>{
 let read=OriginalPlanRead::Key(ordinal);if source_budget::<P,F>(snapshot,source,&[read],cx)?.is_none(){return Ok(None)}
 let OriginalPlanReadValue::Key(key)=source_read::<P,F>(snapshot,source,read,cx)? else{return Err(source_changed().into())};Ok(Some(key))
}
'''
edit(plan,"fn source_changed()->ValueError",helper+"fn source_changed()->ValueError")
driver=r/'🏁️driver/🦀️.rs'
edit(driver,"    let key=F::plan_source_key(snapshot,source,ordinal).ok_or_else(||ValueError::literal(ValueRefusalKind::UnsupportedOwner,\"original inferred field has no borrowed typed key producer\"))?;","    let Some(key)=original_plan::read_key::<P,F>(snapshot,source,ordinal,cx)? else{return Ok(())};")

patch=''.join(''.join(difflib.unified_diff(p.read_text().splitlines(True),after.splitlines(True),fromfile='a/'+str(p),tofile='b/'+str(p))) for p,after in changes.items())
T=Path(__file__).parent;(T/'🗑️generated'/'ifc-bcf-metered-lookup-draft.patch').write_text(patch)
manifest={str(p):{"pre":hashlib.sha256(p.read_bytes()).hexdigest(),"post":hashlib.sha256(after.encode()).hexdigest()} for p,after in changes.items()}
(T/'🗑️generated'/'ifc-bcf-metered-lookup-hashes.json').write_text(json.dumps(manifest,ensure_ascii=False))
print("combined",hashlib.sha256(patch.encode()).hexdigest());print(json.dumps(manifest,ensure_ascii=False))
