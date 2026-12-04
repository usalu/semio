"""🧪 Exercise actual ZIP physical insert/modify and compensating writes."""
from pathlib import Path
fixture=Path(__file__).with_name("audit-zip-content-type-row.py")
s=fixture.read_text()
marker="s=s.replace(marker,insert+\"\\n\"+marker)"
assert s.count(marker)==1
extra=r'''
needle='   if matches!(shape,"default-insert"|"override-update"){'
assert s.count(needle)==1
s=s.replace(needle,'   if matches!(shape,"default-insert"|"override-update"){physical_law(&native,patch,source,shape);}\n'+needle)
s+=r"""
fn physical_law(proof:&OpcContentTypePreflight,diff:retained_clone::RetainedCloneRef<'_,XlsxDiff>,base:retained_clone::RetainedCloneRef<'_,XlsxSnapshot>,shape:&str){
 for accepted in [false,true]{for discard_mode in 0..3{
  let original=base.get().opc.content_types.clone();let mut post=XlsxSnapshot{opc:OpcPackage{content_types:original.clone(),bytes:vec![],..Default::default()},xml_parts:vec![],refuse:false};
  if shape=="default-insert"{post.opc.content_types.defaults.reserve(1)}
  let postref=retained_clone::RetainedCloneRef{data:&post,id:(77,0,1,1)};let mut check=None;for _ in 0..1000{let(_,w)=content_type_post::OpcContentTypePostCheck::quote(1);let step=content_type_post::OpcContentTypePostCheck::advance(&mut check,proof,diff,base,postref,1,&mut effect(usize::MAX,w,9)).unwrap();if matches!(step,RetainedCloneStep::Complete(_)){break}}let check=check.unwrap();
  let(_,w)=authored_projection::authored_content_type_quote::<XlsxDiff>().unwrap();let(projected,_)=authored_projection::project_authored_content_type(proof,diff,base,&mut effect(usize::MAX,w,9)).result.unwrap().unwrap();
  let mut draft=None;content_type_row::OpcContentTypeRowDraft::receive(&projected,&mut draft,&mut effect(usize::MAX,1,9)).unwrap();while !draft.as_ref().unwrap().ready(){draft.as_mut().unwrap().advance(&projected,&mut effect(usize::MAX,1,9)).unwrap();}let mut staged=None;content_type_row::OpcContentTypeRowDraft::take(&mut draft,&projected,&mut staged,&mut effect(usize::MAX,1,9)).unwrap();
  let mut owner=None;let mut denied=effect(0,1,9);content_type_edit::OpcContentTypePhysicalEdit::begin(&check,proof,diff,base,&projected,&post.opc.content_types,&mut staged,&mut owner,&mut denied).unwrap();assert!(staged.is_some()&&owner.is_none()&&denied.done==0);content_type_edit::OpcContentTypePhysicalEdit::begin(&check,proof,diff,base,&projected,&post.opc.content_types,&mut staged,&mut owner,&mut effect(usize::MAX,1,9)).unwrap();
  if discard_mode==1{discard_physical(&mut owner);continue}
  let mut finals=0;while !owner.as_ref().unwrap().complete(){let own=owner.as_mut().unwrap();if own.final_step(){finals+=1}let mut denied=effect(usize::MAX,0,9);own.advance(&mut post.opc.content_types,false,&mut denied).unwrap();assert_eq!(denied.done,0);own.advance(&mut post.opc.content_types,false,&mut effect(usize::MAX,2,9)).unwrap();}assert_eq!(finals,1);
  if discard_mode==2{discard_physical(&mut owner);continue}
  if !accepted{while !owner.as_ref().unwrap().restored(){owner.as_mut().unwrap().advance(&mut post.opc.content_types,true,&mut effect(usize::MAX,2,9)).unwrap();}assert_eq!(post.opc.content_types.defaults,original.defaults);assert_eq!(post.opc.content_types.overrides,original.overrides);}
  let mut returned=None;content_type_edit::OpcContentTypePhysicalEdit::finish(&mut owner,&post.opc.content_types,accepted,&mut returned,&mut effect(usize::MAX,1,9)).unwrap();assert!(owner.is_none());if !accepted{assert_eq!(returned.unwrap(),(projected.name.get().clone(),projected.value.get().clone()));}else if shape=="override-update"{assert_eq!(returned.unwrap(),original.overrides[0]);}else{assert!(returned.is_none());}
 }}
}
fn discard_physical(owner:&mut Option<content_type_edit::OpcContentTypePhysicalEdit>){let own=owner.as_mut().unwrap();assert!(own.release(&mut effect(usize::MAX,1,8)).is_err());for _ in 0..8{let(d,w)=own.release_demand().unwrap();if w==0{assert!(matches!(own.release(&mut effect(usize::MAX,0,9)).unwrap(),RetainedCloneStep::Complete(_)));break}let mut denied=effect(0,w,9);own.release(&mut denied).unwrap();assert_eq!(denied.done,0);let step=own.release(&mut effect(usize::MAX,w,9)).unwrap();match step{RetainedCloneStep::Complete(mark)=>{assert_eq!(mark.released_bytes,d.release_bytes);break},RetainedCloneStep::Progress(mark)=>assert_eq!(mark.released_bytes,d.release_bytes)}}assert_eq!(own.release_demand().unwrap().1,0);drop(owner.take());}
"""
'''
s=s.replace(marker,"insert += "+repr(extra)+"\n"+marker)
exec(compile(s,str(fixture),"exec"),{"__file__":str(fixture),"__name__":"__main__"})
