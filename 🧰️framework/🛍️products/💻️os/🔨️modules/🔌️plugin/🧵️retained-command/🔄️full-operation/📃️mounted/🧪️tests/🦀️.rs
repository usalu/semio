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
