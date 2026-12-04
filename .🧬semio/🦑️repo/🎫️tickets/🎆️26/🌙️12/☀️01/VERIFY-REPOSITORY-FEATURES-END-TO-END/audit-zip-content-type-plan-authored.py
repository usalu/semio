"""🧪 Integrated generic ContentTypePlan authored row and tracked Post laws."""
from pathlib import Path
import shutil,subprocess,tempfile
T=Path(__file__).parent;fixture=T/"audit-xlsx-opc-single-content-type.py"
scope={"__file__":str(fixture)};prefix=fixture.read_text().split("with tempfile.TemporaryDirectory(prefix='opc-shape-'",1)[0];exec(compile(prefix,str(fixture),"exec"),scope);s=scope["rust"]
needle="fn main() {"
assert s.count(needle)==1
s=s.replace(needle,needle+"\n for modify in [false,true] { for spare in [false,true] { for accepted in [false,true] { prove_authored_plan(modify,spare,accepted); } prove_authored_cancellation(modify,spare); } }\n")
s+=r'''
fn authored_fixture(modify:bool,spare:bool)->(XlsxSnapshot,XlsxSnapshot,XlsxDiff){
 let make=||XlsxSnapshot{opc:OpcPackage{content_types:OpcContentTypes{defaults:vec![("xml".into(),"type/xml".into()),("rels".into(),"type/rels".into())],..Default::default()},bytes:vec![],..Default::default()},xml_parts:vec![],refuse:false};
 let before=make();let mut post=make();post.opc.content_types.defaults=std::mem::take(&mut post.opc.content_types.defaults).into_boxed_slice().into_vec();if spare{post.opc.content_types.defaults.reserve(1)}assert_eq!(post.opc.content_types.defaults.capacity()>post.opc.content_types.defaults.len(),spare);
 let mut rows=OpcContentTypeEntriesDelta::default();if modify{rows.modified.push(OpcContentTypeModification{id:"xml".into(),patch:Patch{content_type:Some("type/new".into())}})}else{rows.inserted.push(OpcContentTypeInsertion{index:1,row:Row{name:"bin".into(),content_type:"type/bin".into()}})}
 let diff=XlsxDiff{xml_parts:None,opc:Some(OpcDiff{content_types:Some(OpcContentTypesDiff{defaults:Some(rows),overrides:None}),..Default::default()})};(before,post,diff)
}
fn authored_preflight(plan:&mut content_type_apply::ContentTypePlan,d:retained_clone::RetainedCloneRef<'_,XlsxDiff>,a:retained_clone::RetainedCloneRef<'_,XlsxSnapshot>,post:&XlsxSnapshot){
 let original=retained_clone::RetainedCloneRef{data:post,id:(3,0,10,0)};for _ in 0..1000{let(_,w)=plan.preflight_quote(4,5);if let RetainedDiffPreflightAdvance::Ready(_,ready)=plan.preflight(d,a,original,4,5,&mut effect(usize::MAX,w,9)).unwrap(){assert!(ready);return}}panic!("authored preflight did not settle")
}
fn close_authored(plan:&mut content_type_apply::ContentTypePlan){for _ in 0..1000{if plan.empty(){return}let q=plan.close_demand().unwrap();let mut denied=effect(usize::MAX,0,9);let blocked=plan.close(&mut denied).unwrap();assert_eq!(blocked.progress().copied_items,0);assert_eq!(denied.done,0);let _=q;plan.close(&mut effect(usize::MAX,1,9)).unwrap();}panic!("authored close did not settle")}
fn prove_authored_plan(modify:bool,spare:bool,accepted:bool){
 let(before,mut post,diff)=authored_fixture(modify,spare);let a=retained_clone::RetainedCloneRef{data:&before,id:(1,0,9,0)};let d=retained_clone::RetainedCloneRef{data:&diff,id:(2,0,8,0)};let original:Vec<_>=before.opc.content_types.defaults.iter().map(|r|(r.0.as_ptr(),r.1.as_ptr())).collect();let mut wrong=authored_fixture(modify,spare).1;wrong.opc.content_types.defaults[if modify{0}else{1}].1="changed".into();let wrongref=retained_clone::RetainedCloneRef{data:&wrong,id:(4,0,10,0)};let mut rejected=content_type_apply::ContentTypePlan::default();let mut rejected_ok=false;for _ in 0..1000{let(_,w)=rejected.preflight_quote(4,5);if rejected.preflight(d,a,wrongref,4,5,&mut effect(usize::MAX,w,9)).is_err(){rejected_ok=true;break}}assert!(rejected_ok);close_authored(&mut rejected);let mut plan=content_type_apply::ContentTypePlan::default();authored_preflight(&mut plan,d,a,&post);let mut tracked=0;
 for _ in 0..10000{let(q,w)=plan.commit_quote(d,&post).unwrap();let mut denied=effect(usize::MAX,0,9);let step=plan.commit(d,a,&mut post,w,&mut denied).unwrap();assert_eq!(step.progress().copied_items,0);assert_eq!(denied.done,0);if plan.post_demand().is_some(){tracked+=1;assert!(plan.commit(d,a,&mut post,w,&mut effect(usize::MAX,w,9)).is_err());let mut action=effect(usize::MAX,w,9);action.stamp=Some(4);assert!(matches!(plan.commit(d,a,&mut post,w,&mut action).unwrap(),RetainedCloneStep::Complete(_)));break}else{plan.commit(d,a,&mut post,w,&mut effect(usize::MAX,w,9)).unwrap();}let _=q;}
 assert_eq!(tracked,1);assert!(plan.post_pending());assert!(plan.close(&mut effect(usize::MAX,1,9)).is_err());let status=if accepted{OriginalConstructionAcceptStatus::Accepted}else{OriginalConstructionAcceptStatus::Refused};let wrong=native_decoding::OriginalConstructionPostProof(4,9,6,status,Default::default());assert!(plan.acknowledge(d,a,&post,&wrong,&mut effect(usize::MAX,2,9),false).is_err());let proof=native_decoding::OriginalConstructionPostProof(4,9,5,status,Default::default());let mut denied=effect(0,2,9);assert_eq!(plan.acknowledge(d,a,&post,&proof,&mut denied,false).unwrap().copied_items,0);assert!(plan.post_pending());plan.acknowledge(d,a,&post,&proof,&mut effect(usize::MAX,2,9),false).unwrap();assert!(!plan.post_pending());
 if modify{assert_eq!(post.opc.content_types.defaults[0],("xml".into(),"type/new".into()));}else{assert_eq!(post.opc.content_types.defaults[1],("bin".into(),"type/bin".into()));}assert_eq!(before.opc.content_types.defaults.iter().map(|r|(r.0.as_ptr(),r.1.as_ptr())).collect::<Vec<_>>(),original);close_authored(&mut plan);
}
fn prove_authored_cancellation(modify:bool,spare:bool){
 for cut in 0..100{let(before,mut post,diff)=authored_fixture(modify,spare);let a=retained_clone::RetainedCloneRef{data:&before,id:(1,0,9,0)};let d=retained_clone::RetainedCloneRef{data:&diff,id:(2,0,8,0)};let mut plan=content_type_apply::ContentTypePlan::default();authored_preflight(&mut plan,d,a,&post);for _ in 0..cut{if plan.post_demand().is_some(){break}let(_,w)=plan.commit_quote(d,&post).unwrap();plan.commit(d,a,&mut post,w,&mut effect(usize::MAX,w,9)).unwrap();}assert!(!plan.post_pending());close_authored(&mut plan);drop(post);}
}
'''
with tempfile.TemporaryDirectory(dir=T/"🗑️generated") as d:
 src=Path(d)/"law.rs";exe=Path(d)/"law";src.write_text(s);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True);subprocess.run([str(exe)],check=True)
print("actual generic ContentTypePlan insert/modify tracked Post and cancellation laws passed")
