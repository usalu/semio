use super::*;
use semio_framework_job::{Generation,OperationId,OriginalJobFixtureCaller};
fn clock()->Option<u64>{Some(1)}
#[test]
fn mounted_origin_is_paid_and_never_replaced_by_a_later_command(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../mounted-origin.json")).unwrap();
 let n=|key:&str|law[key].as_u64().unwrap();
 let mut cursor=semio_framework::kernel::CommandPageCursor{owner:n("owner"),generation:n("generation"),command_index:n("commandIndex") as u32,command_count:4,instance:n("instance") as u32,seq:n("sequence"),kind:1,page_index:0,page_count:1,item_count:1,metadata:0};
 let stock=RetainedCloneGrant{maximum_items:1000,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(7),Generation(11),stock,clock,600000000,1000000);
 let mut state=OriginalCommandExchangeState::empty();
 let mut denied=stock;denied.maximum_copy_bytes=0;
 caller.turn(denied,|cx|{assert!(!state.admit_mounted_origin(&cursor,cx)?);Ok(())}).unwrap();
 assert_eq!(state.mounted_origin,None);
 caller.turn(stock,|cx|{assert!(state.admit_mounted_origin(&cursor,cx)?);assert!(cx.retained_progress().copied_items>0);Ok(())}).unwrap();
 let saved=state.mounted_origin.unwrap();
 let foreign=n("foreignSequence");
 let action=saved.action_origin(cursor.instance,cursor.seq,cursor.seq).unwrap();
 assert_eq!(action.activation_generation,cursor.generation);
 assert_eq!(action.action_sequence,cursor.seq);
 assert!(saved.action_origin(cursor.instance^1,cursor.seq,cursor.seq).is_none());
 assert!(saved.action_origin(cursor.instance,foreign,cursor.seq).is_none());
 assert!(saved.action_origin(cursor.instance,cursor.seq,foreign).is_none());
 cursor.seq=foreign;
 caller.turn(stock,|cx|{assert!(state.admit_mounted_origin(&cursor,cx).is_err());Ok(())}).unwrap();
 assert_eq!(state.mounted_origin,Some(saved));
}
