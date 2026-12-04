//! 🧩️ Longest dependency depth for each compilation unit in a validated adjacency list.

use serde_json::Value;
use std::collections::BTreeSet;

use super::CANCELLED;

/// 📏️ Computes each unit’s longest dependency depth from its validated adjacency list.
pub fn layers(dependencies: &Value, cancelled: &dyn Fn() -> bool) -> Result<Vec<usize>, i32> {
    let rows = dependencies.as_array().ok_or(2)?;
    let mut dependents = vec![Vec::new(); rows.len()];
    let mut pending = Vec::with_capacity(rows.len());
    let mut ready = Vec::new();
    let mut depth = vec![0; rows.len()];
    for (unit, row) in rows.iter().enumerate() {
        if cancelled() { return Err(130); }
        let edges = row.as_array().ok_or(2)?;
        pending.push(edges.len());
        if edges.is_empty() { ready.push(unit); }
        for edge in edges {
            let index = edge.as_u64().and_then(|v| usize::try_from(v).ok()).ok_or(2)?;
            dependents.get_mut(index).ok_or(2)?.push(unit);
        }
    }
    let mut processed = 0;
    while let Some(unit) = ready.pop() {
        if cancelled() { return Err(130); }
        processed += 1;
        for &dependent in &dependents[unit] {
            depth[dependent] = depth[dependent].max(depth[unit] + 1);
            pending[dependent] -= 1;
            if pending[dependent] == 0 { ready.push(dependent); }
        }
    }
    if processed == rows.len() { Ok(depth) } else { Err(2) }
}

/// 🔁️ Finds connected components without recursion while preserving cancellation.
pub(super) fn components(edges: &[BTreeSet<usize>], cancelled: &dyn Fn() -> bool) -> Result<Vec<Vec<usize>>, i32> {
    let mut reverse = vec![Vec::new(); edges.len()];
    for (from, adjacent) in edges.iter().enumerate() {
        if cancelled() { return Err(CANCELLED); }
        for &to in adjacent { reverse[to].push(from); }
    }
    let mut seen = vec![false; edges.len()];
    let mut finished = Vec::new();
    for start in 0..edges.len() {
        if seen[start] { continue; }
        seen[start] = true;
        let mut active = vec![(start, edges[start].iter())];
        while let Some((unit, remaining)) = active.last_mut() {
            if cancelled() { return Err(CANCELLED); }
            if let Some(&next) = remaining.next() {
                if !std::mem::replace(&mut seen[next], true) { active.push((next, edges[next].iter())); }
            } else {
                finished.push(*unit);
                active.pop();
            }
        }
    }
    seen.fill(false);
    let mut groups = Vec::new();
    for start in finished.into_iter().rev() {
        if std::mem::replace(&mut seen[start], true) { continue; }
        let mut active = vec![start];
        let mut group = Vec::new();
        while let Some(unit) = active.pop() {
            if cancelled() { return Err(CANCELLED); }
            group.push(unit);
            for &next in &reverse[unit] {
                if !std::mem::replace(&mut seen[next], true) { active.push(next); }
            }
        }
        groups.push(group);
    }
    Ok(groups)
}


#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn neutral_unit_graphs_match_layer_numbers() {
        let cases: Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
        for case in cases["graphs"].as_array().unwrap().iter().filter(|case| case["expect"]["valid"] == true) {
            let units = case["graph"]["units"].as_array().unwrap();
            let indices: std::collections::HashMap<_, _> = units.iter().enumerate().map(|(i, u)| (u["id"].as_str().unwrap(), i)).collect();
            let edges: Vec<Vec<usize>> = units.iter().map(|u| u["dependencies"].as_array().unwrap().iter().map(|e| indices[e["unit"].as_str().unwrap()]).collect()).collect();
            let expected: Vec<usize> = units.iter().map(|u| case["expect"]["layer"][u["id"].as_str().unwrap()].as_u64().unwrap() as usize).collect();
            assert_eq!(layers(&json!(edges), &|| false).unwrap(), expected);
        }
        assert_eq!(layers(&json!([[1], [0]]), &|| false), Err(2));
        assert_eq!(layers(&json!([[1]]), &|| false), Err(2));
        assert_eq!(layers(&json!([[]]), &|| true), Err(130));
    }
}
