//! 📇️ Source-bound native Hub group dependency planning.

use std::collections::{BTreeMap, BTreeSet};
use semio_os_kernel::os_directory::schema::native_plugin_roster::{NativePluginPackageV1, NativePluginRosterV1};

/// 🧮️ Independent accepted roots, their exact closure and the packages needing acquisition.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct NativeHubGroupAcquisitionPlan {
    pub qualified_roots: Vec<String>,
    pub closure: Vec<String>,
    pub stage: Vec<String>,
    pub refused_roots: Vec<String>,
}

/// 🛡️ Plans each root independently against one verified Hub roster and its source-scoped residents.
pub(super) fn plan_native_hub_group_acquisition(
    roster: &NativePluginRosterV1,
    selected: &[String],
    residents: &[NativePluginPackageV1],
    foreign: &BTreeSet<String>,
    suppressed: &BTreeSet<String>,
    reload: bool,
) -> NativeHubGroupAcquisitionPlan {
    let mut plan = NativeHubGroupAcquisitionPlan { qualified_roots: Vec::new(), closure: Vec::new(), stage: Vec::new(), refused_roots: Vec::new() };
    let selected: Vec<_> = selected.iter().cloned().collect::<BTreeSet<_>>().into_iter().collect();
    let selected_set: BTreeSet<_> = selected.iter().cloned().collect();
    let by_id: BTreeMap<_, _> = roster.packages.iter().map(|package| (package.plugin_id.as_str(), package)).collect();
    let resident_by_id: BTreeMap<_, _> = residents.iter().map(|package| (package.plugin_id.as_str(), package)).collect();
    if !roster.validate() || resident_by_id.len() != residents.len() {
        plan.refused_roots = selected;
        return plan;
    }
    let graph: Vec<_> = roster.packages.iter().map(|package| (package.plugin_id.clone(), package.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect())).collect();
    let mut included = BTreeSet::new();
    for root in &selected {
        let closure = super::order_plugin_group(std::slice::from_ref(root), &graph);
        let Ok(closure) = closure else { plan.refused_roots.push(root.clone()); continue };
        let valid = closure.iter().all(|id| {
            let Some(package) = by_id.get(id.as_str()) else { return false };
            if foreign.contains(id) || suppressed.contains(id) { return false; }
            if resident_by_id.get(id.as_str()).is_some_and(|resident| *resident != *package && !(reload && selected_set.contains(id))) { return false; }
            package.dependencies.iter().all(|dependency| {
                by_id.get(dependency.plugin_id.as_str()).is_some_and(|target| {
                    semio_framework::VersionPin::parse(&dependency.version).is_ok_and(|pin| pin.to_string() == dependency.version && pin.matches_raw(&target.version))
                })
            })
        });
        if !valid { plan.refused_roots.push(root.clone()); continue; }
        plan.qualified_roots.push(root.clone());
        for id in closure {
            if included.insert(id.clone()) {
                if !resident_by_id.contains_key(id.as_str()) || reload && selected_set.contains(&id) { plan.stage.push(id.clone()); }
                plan.closure.push(id);
            }
        }
    }
    plan
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
