fn main(){
 use semio_framework_pixels::{BlockingTurns,EffectTurns};
 use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress};
 let full=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:64,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:2};
 let values=[0x12345678,2,3,4,u64::MAX];let work=[17u8,23,255];let read=|w:&[u8;3],i:usize|w.get(i).copied();
 let mut old=ArtifactCommandCheckpointCursor::new(true,values);let mut new=ArtifactCommandCheckpointCursor::new(true,values);
 let mut old_target=[MaybeUninit::uninit();64];let mut new_target=[MaybeUninit::uninit();64];
 old.advance_one(&work,&mut old_target,read,full).unwrap();new.advance_one(&work,&mut new_target,read,full).unwrap();
 let mut turns=BlockingTurns::new(64);
 for denied in [RetainedCloneGrant{maximum_items:0,..full},RetainedCloneGrant{maximum_copy_bytes:0,..full},RetainedCloneGrant{maximum_depth:0,..full}]{
  let (step,spent)=turns.turn(denied,|effect|{let p=new.advance_prefix(&work,&mut new_target,read,effect,&mut||true).unwrap();(p,effect.performed_work())}).unwrap();assert_eq!(step.progress(),RetainedCloneProgress::default());assert_eq!(spent,0);assert_eq!(new.written(),0);
 }
 let partial=RetainedCloneGrant{maximum_items:3,maximum_copy_bytes:7,..full};
 let (step,spent)=turns.turn(partial,|effect|{let p=new.advance_prefix(&work,&mut new_target,read,effect,&mut||true).unwrap();(p,effect.performed_work())}).unwrap();assert_eq!((step.progress().copied_items,step.progress().copied_bytes,spent,new.written()),(3,3,3,3));
 let partial=RetainedCloneGrant{maximum_items:7,maximum_copy_bytes:2,..full};let (step,spent)=turns.turn(partial,|effect|{let p=new.advance_prefix(&work,&mut new_target,read,effect,&mut||true).unwrap();(p,effect.performed_work())}).unwrap();assert_eq!((step.progress().copied_items,step.progress().copied_bytes,spent,new.written()),(2,2,2,5));
 let mut checks=0;let (step,spent)=turns.turn(full,|effect|{let p=new.advance_prefix(&work,&mut new_target,read,effect,&mut||{checks+=1;checks<=4}).unwrap();(p,effect.performed_work())}).unwrap();assert_eq!((step.progress().copied_items,step.progress().copied_bytes,spent,new.written()),(4,4,4,9));
 let mut small=BlockingTurns::new(5);let(step,spent)=small.turn(full,|effect|{let p=new.advance_prefix(&work,&mut new_target,read,effect,&mut||true).unwrap();(p,effect.performed_work())}).unwrap();assert_eq!((step.progress().copied_items,step.progress().copied_bytes,spent,new.written()),(5,5,5,14));
 let(step,spent)=turns.turn(full,|effect|{let p=new.advance_prefix(&work,&mut new_target,read,effect,&mut||true).unwrap();(p,effect.performed_work())}).unwrap();assert_eq!((step.progress().copied_items,step.progress().copied_bytes,spent,new.written()),(34,34,34,48));
 for _ in 0..48{old.advance_one(&work,&mut old_target,read,full).unwrap();}assert_eq!(old.bytes(&old_target).unwrap(),new.bytes(&new_target).unwrap());
 while !old.is_complete(){old.advance_one(&work,&mut old_target,read,full).unwrap();}while !new.is_complete(){new.advance_one(&work,&mut new_target,read,full).unwrap();}assert_eq!(old.bytes(&old_target).unwrap(),new.bytes(&new_target).unwrap());
 old.close_step(full).unwrap();new.close_step(full).unwrap();assert!(old.terminal_is_empty()&&new.terminal_is_empty());println!("funded checkpoint prefix matched original and closed");
}
