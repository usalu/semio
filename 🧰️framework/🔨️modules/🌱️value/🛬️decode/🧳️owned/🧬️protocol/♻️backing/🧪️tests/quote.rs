//! 🧪️ Native backing quote totals retain the original checked credits.

use super::*;

#[test]
fn backing_quote_preserves_extents_and_checked_work() {
    let child = RetirementDemand { copy_bytes: 9, capacity_bytes: 8, release_bytes: 7, depth: 6 };
    assert_eq!(quote_totals(0, child, 3, 4).unwrap(), (RetirementDemand::default(), 3));
    assert_eq!(quote_totals(1, child, 3, 4).unwrap(), (RetirementDemand { copy_bytes: 13, capacity_bytes: 8, release_bytes: 7, depth: 7 }, 4));
    assert_eq!(quote_totals(0, child, u64::MAX, usize::MAX).unwrap(), (RetirementDemand::default(), u64::MAX));
    assert!(quote_totals(1, RetirementDemand { copy_bytes: usize::MAX, ..Default::default() }, 0, 1).is_err());
    assert!(quote_totals(1, RetirementDemand { depth: usize::MAX, ..Default::default() }, 0, 0).is_err());
    assert!(quote_totals(1, RetirementDemand::default(), u64::MAX, 0).is_err());
}
