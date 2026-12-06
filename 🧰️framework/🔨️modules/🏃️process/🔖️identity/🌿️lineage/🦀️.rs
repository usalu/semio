//! 🌿 Classifies live process-tree roots using stable parent and birth observations.

use super::{Birth, OwnerObservation, process_birth};

/// 🧭 The relation of the first observed root to the second.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProcessTreeRelation { Same, Inside, Contains, Disjoint }

/// 🌲 Returns a relation only after positively observing the two births and traversed parent edges.
pub fn process_tree_relation(first: OwnerObservation, second: OwnerObservation) -> Option<ProcessTreeRelation> {
    if first.boot_at_ms != second.boot_at_ms { return None; }
    relation((first.pid, first.start_ms), (second.pid, second.start_ms), &|pid| process_birth(pid, true))
}

fn relation(
    first: (u64, u64), second: (u64, u64), sample: &dyn Fn(u64) -> Option<Birth>,
) -> Option<ProcessTreeRelation> {
    let a = sample(first.0).filter(|birth| birth.start_ms == first.1)?;
    let b = sample(second.0).filter(|birth| birth.start_ms == second.1)?;
    let same = first == second;
    let result = if same {
        ProcessTreeRelation::Same
    } else if a.start_ms >= b.start_ms && descends(first.0, second, sample)? {
        ProcessTreeRelation::Inside
    } else if b.start_ms >= a.start_ms && descends(second.0, first, sample)? {
        ProcessTreeRelation::Contains
    } else {
        ProcessTreeRelation::Disjoint
    };
    (sample(first.0) == Some(a) && sample(second.0) == Some(b)).then_some(result)
}

fn descends(mut next: u64, root: (u64, u64), sample: &dyn Fn(u64) -> Option<Birth>) -> Option<bool> {
    let mut previous = u64::MAX;
    let mut chain = Vec::new();
    for _ in 0..64 {
        let birth = sample(next)?;
        if birth.start_ms == 0 || birth.start_ms > previous { return None; }
        chain.push((next, birth));
        let reached = (next, birth.start_ms) == root;
        if reached || birth.start_ms < root.1 || birth.parent == 0 {
            return chain.iter().rev().all(|&(pid, seen)| sample(pid) == Some(seen)).then_some(reached);
        }
        if chain.iter().any(|(pid, _)| *pid == birth.parent) { return None; }
        previous = birth.start_ms;
        next = birth.parent;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, collections::HashMap};

    #[test]
    fn tree_relation_distinguishes_overlap_disjointness_and_unavailable_parentage() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("relations.json")).unwrap();
        let birth = |pid| {
            let item = &fixture["processes"][pid];
            Some(Birth { parent: item["parent"].as_u64()?, start_ms: item["start"].as_u64()? })
        };
        for case in fixture["edges"].as_array().unwrap() {
            let (left, right) = (case[0].as_u64().unwrap(), case[1].as_u64().unwrap());
            let actual = relation(
                (left, birth(left as usize).unwrap().start_ms),
                (right, birth(right as usize).unwrap().start_ms),
                &|pid| birth(pid as usize),
            );
            let expected = case[2].as_str().map(|value| match value {
                "same" => ProcessTreeRelation::Same,
                "inside" => ProcessTreeRelation::Inside,
                "contains" => ProcessTreeRelation::Contains,
                "disjoint" => ProcessTreeRelation::Disjoint,
                _ => panic!("unknown test relation"),
            });
            assert_eq!(actual, expected, "{case}");
        }

        let visits = Cell::new(0);
        let map = HashMap::from([(1, Birth { parent: 0, start_ms: 10 }), (2, Birth { parent: 1, start_ms: 20 })]);
        assert_eq!(relation((2, 20), (1, 10), &|pid| {
            let sample = *map.get(&pid)?;
            if pid == 2 {
                visits.set(visits.get() + 1);
                if visits.get() == 3 { return Some(Birth { parent: 0, ..sample }); }
            }
            Some(sample)
        }), None);
    }
}
