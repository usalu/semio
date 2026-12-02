//! 🧪️ Partial paged insertion refusals retain their actual physical receipt.

use super::insertion_failure;
use semio_framework_value_persistent::list::{PagedListAllocationError,PagedListEditFailure,PagedListRefusalKind};

#[test]
fn insertion_refusal_keeps_actual_copy_and_retained_allocation() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("insertion-failure.json")).unwrap();
    let copied=fixture["copiedBytes"].as_u64().unwrap() as usize;let allocated=fixture["allocatedBytes"].as_u64().unwrap() as usize;
    let error=insertion_failure(PagedListEditFailure::Allocation{error:PagedListAllocationError{work:1,allocated_bytes:allocated,kind:PagedListRefusalKind::OwnershipLimit,reason:"fixture retained allocation"},copied_bytes:copied});
    let progress=error.retained_progress();assert_eq!(progress.copied_items,fixture["copiedItems"].as_u64().unwrap() as usize);assert_eq!(progress.copied_bytes,copied);assert_eq!(progress.retained_capacity_bytes,allocated);assert_eq!(progress.released_bytes,0);
}
