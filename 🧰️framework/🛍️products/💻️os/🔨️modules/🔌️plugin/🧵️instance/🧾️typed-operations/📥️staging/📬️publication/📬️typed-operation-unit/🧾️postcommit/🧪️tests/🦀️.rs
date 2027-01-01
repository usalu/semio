//! 🧪️ Post-commit delivery is exact, cancellation-aware and incarnation-bound.
use super::*;
#[test]
fn any_frontier_change_requires_retirement() {
    let source = Frontier { generation: 4, revision: [37; 32], incarnation: 2 };
    assert!(!stale(source, source, false));
    assert!(stale(source, source, true));
    assert!(stale(source, Frontier { generation: 5, ..source }, false));
    assert!(stale(source, Frontier { revision: [38; 32], ..source }, false));
    assert!(stale(source, Frontier { incarnation: 3, ..source }, false));
}
