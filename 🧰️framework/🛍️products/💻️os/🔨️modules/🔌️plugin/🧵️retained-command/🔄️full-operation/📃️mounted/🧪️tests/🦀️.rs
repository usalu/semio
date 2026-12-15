//! 🚫️ Cancelled and admission-cancelled result pages are canonical Faults the shell can decode.
use super::*;

#[test]
fn cancelled_result_pages_are_canonical_bounded_faults(){
 for message in ["typed-operation cancelled before its next publication unit","latest-wins command admission cancelled or rejected before worker publication"]{
  let page=cancelled_publication_fault(message);
  assert!(page.len>0&&page.len<=TYPED_OPERATION_FAULT_PAGE_BYTES,"page stays within the fixed fault page");
  assert!(semio_framework_diagnostic::try_decode_fault_bytes(page.as_bytes()).is_some(),"page decodes as a canonical Fault");
  let text=std::str::from_utf8(page.as_bytes()).expect("canonical fault wire is UTF-8 JSON");
  assert!(text.contains("interactive-job.cancelled"),"page names the cancelled code: {text}");
 }
}

#[test]
fn ephemeral_custody_is_visible_until_retired() {
 let mut page=MountedPagePublication::new();
 assert!(page.terminal_is_empty());
 let before=page.phase_witness();
 page.ephemeral_close=Some(ControlledRetirement::retain(Vec::new()));
 assert!(!page.terminal_is_empty());
 assert_ne!(page.phase_witness(),before);
 let stock=RetainedCloneGrant{maximum_items:1024,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096};
 let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(44803),semio_framework_job::Generation(1),stock,||Some(1),u64::MAX,1<<20);
 for _ in 0..1000 {
  if page.terminal_is_empty(){break}
  let demand=page.close_demands(4096).unwrap();
  caller.turn(stock,|cx|cx.with_original_retirement(|cx|{semio_framework_job::close_original_effect_step(cx,demand,|effect|page.close_step(effect))?;Ok(())})).unwrap();
 }
 assert!(page.terminal_is_empty());
 caller.retire(stock);
}

#[test]
fn unavailable_witness_is_owed_only_to_a_requested_final_result_without_a_committed_group() {
 assert!(needs_unavailable_witness(true,false,false,false,false,true,false));
 assert!(needs_unavailable_witness(true,false,true,false,false,true,true));
 assert!(!needs_unavailable_witness(true,false,true,false,false,true,false));
 assert!(!needs_unavailable_witness(false,false,false,false,false,true,false));
 assert!(!needs_unavailable_witness(true,true,false,false,false,true,false));
 assert!(!needs_unavailable_witness(true,false,false,true,false,true,false));
 assert!(!needs_unavailable_witness(true,false,false,false,true,true,false));
 assert!(!needs_unavailable_witness(true,false,false,false,false,false,false));
}

#[test]
fn witness_demand_is_part_of_birth_and_a_fresh_page_owns_no_witness_custody() {
 assert!(!MountedPagePublication::new().witness_requested);
 let page=MountedPagePublication::with_commit_witness(true);
 assert!(page.witness_requested&&page.terminal_is_empty()&&!page.witness_framing_pending());
}
