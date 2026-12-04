"""🧪 Exercise actual relationship plan Insert with spare and paid-grown storage."""
from pathlib import Path
import subprocess,json
ticket=Path(__file__).parent
fixture=ticket/'audit-zip-relationship-plan-modify.py';scope={'__file__':str(fixture)}
exec(compile(fixture.read_text().split("generated=ticket/",1)[0],str(fixture),'exec'),scope)
s=scope['s']
s=s.replace('for flags in 1..8 { for accepted in [false,true] { plan_modify(flags,accepted,1000); } for cut in 0..50 { plan_modify(flags,true,cut); } }','for spare in [false,true] { for accepted in [false,true] { plan_insert(spare,accepted,1000); } for cut in 0..100 { plan_insert(spare,true,cut); } }')
start=s.index('fn plan_modify(');end=s.index('fn close_plan(',start)
s=s[:start]+r"""
fn plan_insert(spare:bool,accepted:bool,cut:usize){
 let before=OpcRelationshipOwners(vec![("sheet".into(),(0..3).map(|i|Rel{id:format!("rId{i}"),rel_type:format!("type{i}"),target:format!("path{i}"),target_mode:OpcTargetMode::Internal}).collect())]);let mut post=before.clone();
 post.0[0].1=std::mem::take(&mut post.0[0].1).into_boxed_slice().into_vec();if spare{post.0[0].1.reserve(1)}assert_eq!(post.0[0].1.capacity()>post.0[0].1.len(),spare);
 let backing=post.0[0].1.as_ptr() as usize;let original:Vec<_>=post.0[0].1.iter().map(|r|r.id.as_ptr()).collect();let ownerptr=post.0[0].0.as_ptr();
 let diff=OpcDiff{owner:"sheet".into(),edit:Owned::Insert(Insert{index:1,row:Rel{id:"new".into(),rel_type:"new-type".into(),target:"new-path".into(),target_mode:OpcTargetMode::External}})};
 let d=RetainedCloneRef{data:&diff,id:(1,0,0,0)};let b=RetainedCloneRef{data:&before,id:(2,0,0,0)};let p=RetainedCloneRef{data:&post,id:(3,0,0,0)};let mut plan=relationship_apply::RelationshipPlan::default();
 let mut ready=false;for _ in 0..1000{let(_,w)=plan.preflight_quote(4,5);if let RetainedDiffPreflightAdvance::Ready(_,true)=plan.preflight(d,b,p,4,5,&mut effect(w)).unwrap(){ready=true;break}}assert!(ready);
 let mut tracked=0;
 for _ in 0..cut {
  let(_,w)=plan.commit_quote(d).unwrap();let mut denied=effect(0);assert_eq!(plan.commit(d,b,&mut post,w,&mut denied).unwrap().progress().copied_items,0);
  if plan.post_demand().is_some(){tracked+=1;assert!(plan.commit(d,b,&mut post,w,&mut effect(w)).is_err());let mut action=effect(w);action.stamp=Some(4);assert!(matches!(plan.commit(d,b,&mut post,w,&mut action).unwrap(),RetainedCloneStep::Complete(_)));break}
  plan.commit(d,b,&mut post,w,&mut effect(w)).unwrap();
 }
 if tracked==0{assert!(!plan.post_pending());close_plan(&mut plan);return}
 assert_eq!(tracked,1);assert!(plan.post_pending());assert!(plan.close(&mut effect(1)).is_err());
 let status=if accepted{OriginalConstructionAcceptStatus::Accepted}else{OriginalConstructionAcceptStatus::Refused};
 let wrong=native_decoding::OriginalConstructionPostProof(4,1,6,status,Default::default());assert!(plan.acknowledge(d,b,&post,&wrong,&mut effect(2),false).is_err());
 let proof=native_decoding::OriginalConstructionPostProof(4,1,5,status,Default::default());let mut denied=effect(2);denied.grant=0;assert_eq!(plan.acknowledge(d,b,&post,&proof,&mut denied,false).unwrap().copied_items,0);assert!(plan.post_pending());plan.acknowledge(d,b,&post,&proof,&mut effect(2),false).unwrap();
 assert_eq!(post.0[0].0.as_ptr(),ownerptr);assert_eq!(post.0[0].1[1].id,"new");assert_eq!(post.0[0].1[1].rel_type,"new-type");assert_eq!(post.0[0].1[1].target,"new-path");assert_eq!(post.0[0].1[1].target_mode,OpcTargetMode::External);
 assert_eq!(vec![post.0[0].1[0].id.as_ptr(),post.0[0].1[2].id.as_ptr(),post.0[0].1[3].id.as_ptr()],original);assert_eq!(post.0[0].1.as_ptr() as usize==backing,spare);close_plan(&mut plan);
}
"""+s[end:]
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
path=generated/'relationship-plan-insert-law.rs';path.write_text(s);exe=generated/'relationship-plan-insert-law'
subprocess.run(['rustc','--edition=2021','-Awarnings',str(path),'-o',str(exe)],check=True);subprocess.run([str(exe)],check=True)
print('relationship plan Insert: full/spare capacity, tracked receipt and cancellation passed')
