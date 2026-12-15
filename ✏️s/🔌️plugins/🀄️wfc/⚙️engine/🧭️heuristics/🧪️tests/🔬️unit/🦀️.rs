use super::*;
use crate::ids::PatternId;
use crate::weights::WeightTable;

#[test]
fn mrv_picks_smallest_domain() {
    let w = WeightTable::new(&[1.0, 1.0, 1.0, 1.0]).unwrap();
    let mut store = DomainStore::new_full(3, &w);
    store.get_mut(NodeId(1)).remove(PatternId(0), &w);
    store.get_mut(NodeId(2)).remove(PatternId(0), &w);
    store.get_mut(NodeId(2)).remove(PatternId(1), &w);
    let picked = select_unresolved(ObserveHeuristic::Mrv, &store).unwrap();
    assert_eq!(picked, NodeId(2));
}

#[test]
fn ties_break_by_ascending_node_id() {
    let w = WeightTable::new(&[1.0, 1.0]).unwrap();
    let store = DomainStore::new_full(3, &w);
    let picked = select_unresolved(ObserveHeuristic::Mrv, &store).unwrap();
    assert_eq!(picked, NodeId(0));
}

#[test]
fn singleton_and_resolved_domains_are_skipped() {
    let w = WeightTable::new(&[1.0, 1.0]).unwrap();
    let mut store = DomainStore::new_full(2, &w);
    store.get_mut(NodeId(0)).assign(PatternId(0), &w);
    let picked = select_unresolved(ObserveHeuristic::Mrv, &store).unwrap();
    assert_eq!(picked, NodeId(1));
}

#[test]
fn none_when_all_singleton() {
    let w = WeightTable::new(&[1.0]).unwrap();
    let store = DomainStore::new_full(2, &w);
    assert!(select_unresolved(ObserveHeuristic::Mrv, &store).is_none());
}

#[test]
fn weighted_entropy_prefers_lower_entropy_domain() {
    let w = WeightTable::new(&[1.0, 1.0, 1.0, 1.0]).unwrap();
    let mut store = DomainStore::new_full(2, &w);
    store.get_mut(NodeId(1)).remove(PatternId(0), &w);
    store.get_mut(NodeId(1)).remove(PatternId(1), &w);
    let picked = select_unresolved(ObserveHeuristic::WeightedEntropy, &store).unwrap();
    assert_eq!(picked, NodeId(1));
}

#[test]
fn scanline_picks_lowest_unresolved_node_regardless_of_domain_shape() {
    let w = WeightTable::new(&[1.0, 1.0, 1.0, 1.0]).unwrap();
    let mut store = DomainStore::new_full(3, &w);
    store.get_mut(NodeId(0)).assign(PatternId(0), &w);
    store.get_mut(NodeId(2)).remove(PatternId(0), &w);
    store.get_mut(NodeId(2)).remove(PatternId(1), &w);
    assert_eq!(select_unresolved(ObserveHeuristic::Scanline, &store), Some(NodeId(1)));
    assert_eq!(select_unresolved(ObserveHeuristic::Mrv, &store), Some(NodeId(2)));
}

#[test]
fn shannon_entropy_is_zero_without_weight_and_log_n_for_uniform() {
    assert_eq!(shannon_entropy(0.0, 0.0), 0.0);
    assert!((shannon_entropy(4.0, 0.0) - 4.0f64.ln()).abs() < 1e-12);
    assert_eq!(key(ObserveHeuristic::Mrv, 3, 9.0), 3.0);
    assert_eq!(key(ObserveHeuristic::Scanline, 3, 9.0), 0.0);
}
