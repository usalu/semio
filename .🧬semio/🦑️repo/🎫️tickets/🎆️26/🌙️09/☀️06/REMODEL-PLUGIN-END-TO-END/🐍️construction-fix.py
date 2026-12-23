#!/usr/bin/env python3
"""🏭️ Applies the construction laws (law) or the fix (fix) to one tree. Usage: python3 <this file> <tree root> law|fix"""
import pathlib,sys
root=pathlib.Path(sys.argv[1]);mode=sys.argv[2]
def sub(path,old,new,count=1,done=None):
    f=root/path;s=f.read_text()
    if (done or new) in s:return
    if s.count(old)!=count:sys.exit(f"{path}: {s.count(old)} matches of {old[:90]!r}")
    f.write_text(s.replace(old,new))
J='🧰️framework/🔨️modules/🧵️job';C=J+'/🏭️construction/🦀️.rs';L=J+'/🏭️construction/🧪️tests/🦀️.rs'
if mode=='law':
    f=root/L;s=f.read_text();s=s.replace('admit_original_construction_resumable(','admit_original_construction_settled(')
    if 'a_failed_construction_names_its_owner_demand_and_cause' not in s:
        s=s.rstrip('\n')+'''

/// 🗣️ LAW: a terminally refused construction says which owner, which quoted demand and which cause refused it.
#[test]
fn a_failed_construction_names_its_owner_demand_and_cause(){
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(7545),Generation(2),stock(),clock,u64::MAX,100000);let mut decoder=caller.admitted_decoder();let mut admission=OriginalConstructionAdmission::default();let mut output:Option<Box<u8>>=None;bind(&mut caller,&mut decoder,&mut admission);
 let demand=OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:1,release_bytes:0,depth:1};
 let failure=(0..32).find_map(|_|caller.refreshed_turn_with_decoder(stock(),&mut decoder,|cx|admit_original_construction_settled(cx,&mut admission,&mut output,demand,1,|_,_|semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::InvalidValue,"refused construction")),work:1})).err()).expect("a refused constructor fails terminally");
 let error=match &failure.primary{crate::OriginalTurnPrimary::Value(error)=>error.clone(),_=>panic!("typed value refusal expected")};
 assert_eq!(error.kind,ValueRefusalKind::InvalidValue);for part in ["u8","capacity_bytes: 1","refused construction"]{assert!(error.message.contains(part),"{part} missing from {}",error.message);}
 close_admission(&mut caller,&mut admission);finish(&mut caller,&mut decoder);caller.retire(stock());
}
'''
    if 'keeps_its_born_candidate_after_the_deadline' not in s:
        a=s.index('fn deadline_interrupted_construction_resumes_the_original_candidate(){');a=s.rfind('/// ',0,a);b=s.index('/// 🧵️ A deadline-interrupted construction frame',a)
        twin=s[a:b].replace('/// ⏰️ Each interrupted construction resumes on a fresh clock without duplicating its original candidate.','/// 🕰️ A deadline after the constructor ran never loses the born candidate; refusals before it ran are the open sweep above.').replace('fn deadline_interrupted_construction_resumes_the_original_candidate(){','fn settled_construction_keeps_its_born_candidate_after_the_deadline(){').replace('prepared(9000+reads)','prepared(9500+reads)')
        old="   Err(error)=>{\n    let resident"
        assert twin.count(old)==1
        twin=twin.replace(old,"   Err(error)=>{\n    if calls.get()==0{std::mem::forget((caller,decoder,admission,output));continue}\n    let resident")
        s=s[:b]+twin+s[b:]
    f.write_text(s)
else:
    f=root/C;s=f.read_text()
    if 'fn failure_refusal' not in s:
        a=s.index('/// 🔂️ Retains a born candidate across a deadline. The caller must keep both slots');b=s.index('fn settle_original_construction<O>(');s=s[:a]+s[b:]
        def one(old,new):
            global s
            if s.count(old)!=1:sys.exit(f"{C}: {s.count(old)} matches of {old[:90]!r}")
            s=s.replace(old,new)
        one('    settle_original_construction(context,admission,output,demand,work,false,construct)\n','    settle_original_construction(context,admission,output,demand,work,construct)\n')
        one('work:u64,resume_candidate:bool,construct:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::construction::NativeConstructionScope<\'_,\'_>,&mut Option<usize>)->semio_framework_value::RetainedWorkOutcome<(O,RetainedCloneProgress)>)->Result<bool,OriginalTurnFailure>{','work:u64,construct:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::construction::NativeConstructionScope<\'_,\'_>,&mut Option<usize>)->semio_framework_value::RetainedWorkOutcome<(O,RetainedCloneProgress)>)->Result<bool,OriginalTurnFailure>{')
        one('original_construction_step(context,output,admission,demand,work,resume_candidate,|scope,actual|','original_construction_step(context,output,admission,demand,work,true,|scope,actual|')
        one('OriginalConstructionStatus::Failed=>return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original construction failed; its complete causes remain in the admission").into()),','OriginalConstructionStatus::Failed=>return Err(admission.failure_refusal(&format!("{} quoting {demand:?}",std::any::type_name::<O>())).into()),')
        one(" /// 🧾️ Reports a failure whose causes still await their paid move into the caller's destination.\n",''' /// 🚨️ Names a failed attempt's owner and every retained cause with its kind and message, while the causes stay resident.
 pub fn failure_refusal(&self,owner:&str)->ValueError{
  let Some((source,child))=self.failure_view()else{return ValueError::invariant("original construction failed; its causes already moved to their destination")};
  let call=source.call.as_ref().err();let mut kind=None;let mut causes=Vec::new();
  if let Some(error)=child.and_then(|child|child.as_ref().err()){kind=error.refusal_kind();causes.push(format!("native {error:?}"));}
  for(name,error)in[("operation",call.and_then(|call|call.operation.as_ref())),("context",call.and_then(|call|call.context.as_ref())),("receipt",call.and_then(|call|call.receipt_refusal.as_ref())),("source posting",source.source_refusal.as_ref()),("scope",source.scope_refusal.as_ref()),("observation",source.observation_refusal.as_ref()),("settlement",source.settlement_refusal.as_ref())]{if let Some(error)=error{kind.get_or_insert(error.kind);causes.push(format!("{name} {:?}: {}",error.kind,error.message));}}
  ValueError::new(kind.unwrap_or(ValueRefusalKind::InvariantViolated),format!("original construction of {owner} failed: {}",causes.join("; ")))
 }
 /// 🧾️ Reports a failure whose causes still await their paid move into the caller's destination.
''')
        f.write_text(s)
    sub(J+'/🦀️.rs','admit_original_construction_settled,admit_original_construction_resumable};','admit_original_construction_settled};')
    sub('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/📨️emission/🎟️capture/🦀️.rs','admit_original_construction_resumable(','admit_original_construction_settled(')
    sub('🧰️framework/🔨️modules/🎯️action-bus/🚪️admission/🦀️.rs','return Err(ValueError::invariant("original construction failed; its complete causes remain in the admission").into());','return Err(self.admission.failure_refusal(std::any::type_name::<O>()).into());')
    f=root/'🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🚪️native-io/🎟️source/🦀️.rs'
    if f.exists():f.write_text(f.read_text().replace('admit_original_construction_resumable','admit_original_construction_settled'))

