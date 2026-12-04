"""🧪 Exercise actual relationship plan across all sparse Modify routes."""
from pathlib import Path
import ast,json,subprocess
ticket=Path(__file__).parent
fixture=ticket/'audit-zip-relationship-modify.py';scope={'__file__':str(fixture)}
exec(compile(fixture.read_text().split('s+=r"""',1)[0],str(fixture),'exec'),scope)
s=scope['s'];source=scope['source'];root=source.parent
s=s.replace('extern crate self as semio_framework_value;', 'extern crate self as semio_framework_value; extern crate self as semio_os_kernel;')
s=s.replace('pub enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }','pub enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }\nimpl RetainedCloneStep { fn progress(&self)->RetainedCloneProgress { match self { Self::Progress(p)|Self::Complete(p)=>*p } } }')
s=s.replace(' for flags in 1..8 { for accepted in [false,true] { modify_case(flags,false,accepted); } modify_case(flags,true,true); }',' for flags in 1..8 { for accepted in [false,true] { plan_modify(flags,accepted,1000); } for cut in 0..50 { plan_modify(flags,true,cut); } }')
plan=ast.parse((ticket/'audit-zip-relationship-plan.py').read_text())
extra=next(ast.literal_eval(n.value) for n in plan.body if isinstance(n,ast.AugAssign) and isinstance(n.target,ast.Name) and n.target.id=='rust')
extra=extra[:extra.index('fn fixture(')]
extra=extra.replace('actual:None,actual:None,','actual:None,').replace('RetainedAllocationEffect{grant:', 'RetainedAllocationEffect{actual:None,grant:')
s+=extra
s+=r"""
fn plan_modify(flags:u8,accepted:bool,cut:usize){
 let before=OpcRelationshipOwners(vec![("sheet".into(),vec![Rel{id:"rId1".into(),rel_type:"old-type".into(),target:"old-path".into(),target_mode:OpcTargetMode::Internal}])]);let mut post=before.clone();
 let original=(post.0[0].1[0].id.as_ptr(),post.0[0].1[0].rel_type.as_ptr(),post.0[0].1[0].target.as_ptr());
 let diff=OpcDiff{owner:"sheet".into(),edit:Owned::Modify(Modify{id:"rId1".into(),patch:Patch{rel_type:(flags&1!=0).then(||"new-type".into()),target:(flags&2!=0).then(||"new-path".into()),target_mode:(flags&4!=0).then_some(OpcTargetMode::External)}})};
 let d=RetainedCloneRef{data:&diff,id:(1,0,0,0)};let b=RetainedCloneRef{data:&before,id:(2,0,0,0)};let p=RetainedCloneRef{data:&post,id:(3,0,0,0)};
 let mut plan=relationship_apply::RelationshipPlan::default();
 for _ in 0..1000{let(_,w)=plan.preflight_quote(4,5);if let RetainedDiffPreflightAdvance::Ready(_,true)=plan.preflight(d,b,p,4,5,&mut effect(w)).unwrap(){break}}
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
 let row=&post.0[0].1[0];assert_eq!(row.id.as_ptr(),original.0);if flags&1==0{assert_eq!(row.rel_type.as_ptr(),original.1)}if flags&2==0{assert_eq!(row.target.as_ptr(),original.2)}
 assert_eq!(row.rel_type,if flags&1!=0{"new-type"}else{"old-type"});assert_eq!(row.target,if flags&2!=0{"new-path"}else{"old-path"});assert_eq!(row.target_mode,if flags&4!=0{OpcTargetMode::External}else{OpcTargetMode::Internal});close_plan(&mut plan);
}
fn close_plan(plan:&mut relationship_apply::RelationshipPlan){
 for _ in 0..100{if plan.empty(){return}let q=plan.close_demand().unwrap();let mut no=effect(0);assert_eq!(plan.close(&mut no).unwrap().progress().copied_items,0);let _=q;plan.close(&mut effect(1)).unwrap();}panic!("close")
}
"""
for key,p in [('SOURCE',source.with_name('relationship-preflight.rs')),('POST',source.with_name('relationship-post.rs')),('MODIFY',root/'relationship-modify.rs'),('PHYSICAL',root/'relationship-physical.rs'),('TRACKED',root/'tracked-post.rs'),('APPLY',root/'relationship-apply.rs')]:s=s.replace(key,json.dumps(str(p),ensure_ascii=False))
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
path=generated/'relationship-plan-modify-law.rs';path.write_text(s);exe=generated/'relationship-plan-modify-law'
subprocess.run(['rustc','--edition=2021','-Awarnings',str(path),'-o',str(exe)],check=True);subprocess.run([str(exe)],check=True)
print('relationship plan sparse Modify: tracked receipt, short grants and cancellation passed')
