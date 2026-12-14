//! 🧪️ Funded span appends honor page, byte, item, depth and work limits.
use super::*;
#[test]
fn reserved_span_matches_neutral_cases_and_does_not_allocate(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 for row in law["cases"].as_array().unwrap(){let mut list=PagedList::<u8,64>::with_page_items(law["pageItems"].as_u64().unwrap()as usize);while !list.has_reserved_slot(){let bytes=list.next_allocation_bytes().unwrap();assert!(list.reserve_one_granted(bytes,&mut None).unwrap().progressed)}
  for v in row["initial"].as_array().unwrap(){list.push_reserved(v.as_u64().unwrap()as u8).unwrap()}
  let input:Vec<u8>=row["source"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap()as u8).collect();let expected:Vec<u8>=row["expected"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap()as u8).collect();let mut actual=None;
  let mut grant=crate::effect::STOCK;grant.maximum_items=row["items"].as_u64().unwrap()as usize;
  let turn=crate::effect::with_effect(grant,u64::MAX,&mut actual,|effect|list.append_reserved_byte_span_effect(&input,effect));let result=turn.result.unwrap();let written=result.map_or(0,|(n,p)|{assert_eq!(p.copied_items,n);assert_eq!(p.copied_bytes,n+2*std::mem::size_of::<usize>());n});assert_eq!(written,row["written"].as_u64().unwrap()as usize);assert_eq!(list.iter().copied().collect::<Vec<_>>(),expected);assert!(actual.is_none());
 }
}
#[test]
fn reserved_span_denied_axes_and_short_work_leave_owner_unchanged(){let mut list=PagedList::<u8,64>::with_page_items(4);while !list.has_reserved_slot(){let bytes=list.next_allocation_bytes().unwrap();list.reserve_one_granted(bytes,&mut None).unwrap();}let(count,demand,work)=list.reserved_byte_span_quote(4).unwrap();assert_eq!(count,4);let before=list.len();for grant in [semio_framework_value_control_contract::RetainedCloneGrant{maximum_items:0,..crate::effect::STOCK},semio_framework_value_control_contract::RetainedCloneGrant{maximum_depth:demand.depth-1,..crate::effect::STOCK}]{let mut actual=None;let turn=crate::effect::with_effect(grant,work,&mut actual,|effect|list.append_reserved_byte_span_effect(&[1,2,3,4],effect));assert!(turn.result.unwrap().is_none());assert_eq!(turn.work,0);assert_eq!(list.len(),before);assert!(actual.is_none());}let mut g=crate::effect::STOCK;g.maximum_copy_bytes=demand.copy_bytes-count;let mut actual=None;let turn=crate::effect::with_effect(g,work,&mut actual,|effect|list.append_reserved_byte_span_effect(&[1,2,3,4],effect));assert!(turn.result.unwrap().is_none());assert_eq!(list.len(),before);let turn=crate::effect::with_effect(crate::effect::STOCK,work-count as u64,&mut actual,|effect|list.append_reserved_byte_span_effect(&[1,2,3,4],effect));assert!(turn.result.unwrap().is_none());assert_eq!(turn.work,0);assert_eq!(list.len(),before);}

#[test]
fn reserved_span_uses_only_admitted_work_and_preserves_input(){
 let mut list=PagedList::<u8,64>::with_page_items(4);while !list.has_reserved_slot(){let bytes=list.next_allocation_bytes().unwrap();list.reserve_one_granted(bytes,&mut None).unwrap();}
 let source=[3,4,5,6];let(count,_,quoted)=list.reserved_byte_span_quote(source.len()).unwrap();assert_eq!(count,4);let mut actual=None;
 let turn=crate::effect::with_effect(crate::effect::STOCK,quoted-2,&mut actual,|effect|list.append_reserved_byte_span_effect(&source,effect));assert_eq!(turn.work,u128::from(quoted-2));let(written,receipt)=turn.result.unwrap().unwrap();assert_eq!(written,2);assert_eq!(receipt.copied_items,2);assert_eq!(receipt.copied_bytes,2+2*std::mem::size_of::<usize>());assert_eq!(source,[3,4,5,6]);assert_eq!(list.iter().copied().collect::<Vec<_>>(),[3,4]);assert!(actual.is_none());
}
