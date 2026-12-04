"""🧪 Exercise paid growth-backed PostCheck rebind with adversarial witnesses."""
from pathlib import Path
fixture=Path(__file__).with_name("audit-zip-content-type-growth.py")
s=fixture.read_text()
marker="s=s.replace(marker,\"extra += \"+repr(extra)+\"\\n\"+marker)"
assert s.count(marker)==1
extra=r'''
needle='  let mut growth=None;let mut denied=effect(0,1,9);'
assert s.count(needle)>=1
other=r"""  let mut other_checks=Vec::new();if cut==7{for kind in 0..2{let fd=retained_clone::RetainedCloneRef{data:diff.get(),id:if kind==0{(998,0,2,2)}else{diff.reference_identity()}};let fb=retained_clone::RetainedCloneRef{data:base.get(),id:if kind==1{(997,0,1,1)}else{base.reference_identity()}};let mut other=OpcContentTypePreflight::begin(fd,fb,&mut effect(usize::MAX,1,9)).result.unwrap().unwrap();while other.quote(1).1!=0{let(_,w)=other.quote(1);other.advance(fd,fb,1,&mut effect(usize::MAX,w,9)).result.unwrap();}let mut other_check=None;loop{let(_,w)=content_type_post::OpcContentTypePostCheck::quote(1);let step=content_type_post::OpcContentTypePostCheck::advance(&mut other_check,&other,fd,fb,postref,1,&mut effect(usize::MAX,w,9)).unwrap();if matches!(step,RetainedCloneStep::Complete(_)){break}}other_checks.push(other_check.unwrap());}}
"""
s=s.replace(needle,other+needle,1)
needle='  for _ in 0..cut{if growth.as_ref().unwrap().installed(){break}'
assert s.count(needle)==1
s=s.replace(needle,'  assert!(check.as_mut().unwrap().rebind_growth(growth.as_ref().unwrap(),&post.opc.content_types,&mut effect(usize::MAX,1,9)).is_err());\n'+needle)
needle='  if cut==7{assert!(growth.as_ref().unwrap().installed());'
assert s.count(needle)==1
s=s.replace(needle,'  if cut==7{assert!(growth.as_ref().unwrap().installed());assert!(check.as_mut().unwrap().rebind_growth(growth.as_ref().unwrap(),&post.opc.content_types,&mut effect(usize::MAX,1,10)).is_err());let foreign=post.opc.content_types.clone();assert!(check.as_mut().unwrap().rebind_growth(growth.as_ref().unwrap(),&foreign,&mut effect(usize::MAX,1,9)).is_err());for other in &mut other_checks{assert!(other.rebind_growth(growth.as_ref().unwrap(),&post.opc.content_types,&mut effect(usize::MAX,1,9)).is_err());}let mut denied=effect(0,1,9);assert!(check.as_mut().unwrap().rebind_growth(growth.as_ref().unwrap(),&post.opc.content_types,&mut denied).unwrap().is_none());assert_eq!(denied.done,0);check.as_mut().unwrap().rebind_growth(growth.as_ref().unwrap(),&post.opc.content_types,&mut effect(usize::MAX,1,9)).unwrap().unwrap();assert!(check.as_ref().unwrap().check_candidate(proof,diff,base,&post.opc.content_types,&effect(usize::MAX,1,9)).is_ok());assert!(check.as_mut().unwrap().rebind_growth(growth.as_ref().unwrap(),&post.opc.content_types,&mut effect(usize::MAX,1,9)).is_err());')
'''
s=s.replace(marker,"extra += "+repr(extra)+"\n"+marker)
exec(compile(s,str(fixture),"exec"),{"__file__":str(fixture),"__name__":"__main__"})
