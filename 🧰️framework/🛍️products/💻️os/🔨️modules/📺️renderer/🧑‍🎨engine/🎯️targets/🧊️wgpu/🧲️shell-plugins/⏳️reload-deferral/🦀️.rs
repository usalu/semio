use std::collections::{BTreeMap, BTreeSet};

/// 🧭️ Splits selected reloads into immediately eligible and deferred dependency closures.
pub fn partition_plugin_reload(
    selected: &BTreeSet<String>,
    edges: &[(String, Vec<String>)],
    blocked_owners: &BTreeSet<String>,
) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut requires = BTreeMap::<&str, Vec<&str>>::new();
    let mut used_by = BTreeMap::<&str, Vec<&str>>::new();
    for (owner, dependencies) in edges {
        for dependency in dependencies {
            requires.entry(owner).or_default().push(dependency);
            used_by.entry(dependency).or_default().push(owner);
        }
    }

    let mut deferred: BTreeSet<_> = blocked_owners
        .iter()
        .flat_map(|owner| reachable(owner, &requires))
        .filter(|id| selected.contains(*id))
        .collect();
    let mut pending: Vec<_> = deferred.iter().copied().collect();
    while let Some(id) = pending.pop() {
        for graph in [&requires, &used_by] {
            for related in reachable(id, graph) {
                if selected.contains(related) && deferred.insert(related) {
                    pending.push(related);
                }
            }
        }
    }

    selected.iter().cloned().partition(|id| !deferred.contains(id.as_str()))
}

/// 🧷️ Walks one direction across unchanged intermediates without merging sibling branches.
fn reachable<'a>(start: &'a str, graph: &BTreeMap<&'a str, Vec<&'a str>>) -> BTreeSet<&'a str> {
    let mut seen = BTreeSet::new();
    let mut pending = vec![start];
    while let Some(id) = pending.pop() {
        if seen.insert(id) {
            pending.extend(graph.get(id).into_iter().flatten().copied());
        }
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct Case {
        name: String,
        selected: BTreeSet<String>,
        blocked: BTreeSet<String>,
        edges: Vec<(String, Vec<String>)>,
        safe: BTreeSet<String>,
        deferred: BTreeSet<String>,
    }

    #[test]
    fn reload_deferral_follows_the_portable_cases() {
        let cases: Vec<Case> = serde_json::from_str(include_str!("🧪️cases.json")).unwrap();
        for case in cases {
            let actual = partition_plugin_reload(&case.selected, &case.edges, &case.blocked);
            assert_eq!(actual, (case.safe, case.deferred), "{}", case.name);
        }
    }
}
