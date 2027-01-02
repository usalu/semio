//! 🧮️ Plans Shell plugin dependency closures, retirement, and publication against the observed roster.

#[cfg(not(target_arch = "wasm32"))]
use semio_renderer_wgpu_program_bridge::ProgramBridgeEntry;

#[cfg(not(target_arch = "wasm32"))]
pub fn validate_native_resident_graph(manifests: &[semio_framework::manifest::PluginManifest]) -> Result<(), String> {
    semio_framework::manifest::resolve_load_order(manifests).map(|_| ()).map_err(|error| format!("plugin dependency graph: {error:?}"))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn native_group_catalog_progress(total: usize, completed: usize, current: bool, cancelled: bool) -> Option<(usize, usize)> {
    if !current || cancelled { return None; }
    total.checked_sub(1).map(|total| (completed.min(total), total))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn native_store_roster_matches<T: PartialEq>(staged: &[T], current: &[T]) -> bool { staged == current }

#[cfg(not(target_arch = "wasm32"))]
pub fn native_group_safe_ids(selected: &[String], failed: &[String], edges: &[(String, Vec<String>)]) -> Vec<String> {
    let mut candidates: std::collections::BTreeSet<_> = selected.iter().cloned().collect();
    candidates.extend(failed.iter().cloned());
    let blocked = failed.iter().cloned().collect();
    let (safe, _) = crate::partition_plugin_reload(&candidates, edges, &blocked);
    selected.iter().filter(|id| safe.contains(*id)).cloned().collect()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn finish_native_committed_operation(install: &mut Option<crate::ShellPluginInstall>, recovery: &mut Option<(String, bool)>, selected: &[String]) {
    *install = None;
    if recovery.as_ref().is_some_and(|(id, _)| selected.contains(id)) { *recovery = None; }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn native_retirement_has_pending_invocation<'a>(selected: &[String], pending: impl Iterator<Item = &'a str>) -> bool {
    pending.into_iter().any(|id| selected.iter().any(|selected| selected == id))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn native_disabled_extension_permits(selected: &[String], mounting: &[String], disabled: &[String]) -> bool {
    !disabled.iter().any(|id| mounting.contains(id) && !selected.contains(id))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod plugin_group_tests {
    use super::{validate_plugin_group, order_plugin_group};

    #[test]
    fn native_group_catalog_progress_ignores_stale_or_cancelled_work() {
        assert_eq!(super::native_group_catalog_progress(0, 0, true, false), None);
        assert_eq!(super::native_group_catalog_progress(1, 0, true, false), Some((0, 0)));
        assert_eq!(super::native_group_catalog_progress(4, 2, true, false), Some((2, 3)));
        assert_eq!(super::native_group_catalog_progress(4, 2, false, false), None);
        assert_eq!(super::native_group_catalog_progress(4, 2, true, true), None);
    }

    #[test]
    fn browser_reload_cancellation_keeps_snapshot() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️browser-snapshot-cancel.json")).unwrap();
        for case in cases.as_array().unwrap() {
            assert_eq!(super::browser_reload_invalidates_snapshot(case["cancelled"].as_bool().unwrap()), case["invalidate"].as_bool().unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn native_publication_settlement_matches_portable_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️native-publication-settlement.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let mut install = Some(crate::ShellPluginInstall::new("group".into(), crate::ShellPluginInstallPhase::Loading, None, semio_framework_async::CancelToken::root_now()));
            let mut recovery = case["recovery"].as_str().map(|id| (id.to_string(), false));
            let selected: Vec<String> = serde_json::from_value(case["selected"].clone()).unwrap();
            if case["committed"].as_bool().unwrap() { super::finish_native_committed_operation(&mut install, &mut recovery, &selected); }
            assert_eq!(install.is_some(), case["installRetained"].as_bool().unwrap(), "{}", case["name"]);
            assert_eq!(recovery.as_ref().map(|(id, _)| id.as_str()), case["recoveryAfter"].as_str(), "{}", case["name"]);
        }
    }

    #[test]
    fn native_group_unload_preserves_pending_invocation_branches() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️native-unload-invocations.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let strings = |name| serde_json::from_value::<Vec<String>>(case[name].clone()).unwrap();
            let selected = strings("selected"); let protected = strings("protected");
            let queued = strings("queued"); let draining = strings("draining");
            let graph = serde_json::from_value::<Vec<(String, Vec<String>)>>(case["edges"].clone()).unwrap();
            let actual = super::native_group_unload_with_invocations(&selected, &protected, &graph, &[], queued.iter().chain(&draining).map(String::as_str));
            assert_eq!(actual, (strings("retire"), strings("retained")), "{}", case["name"]);
        }
    }

    #[test]
    fn native_pending_invocation_retirement_matches_portable_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️native-pending-invocation.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let strings = |name| serde_json::from_value::<Vec<String>>(case[name].clone()).unwrap();
            let selected = strings("selected"); let pending = strings("pending"); let draining = strings("draining");
            assert_eq!(super::native_retirement_has_pending_invocation(&selected, pending.iter().chain(&draining).map(String::as_str)), case["blocked"].as_bool().unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn native_group_dependency_admission_preserves_independent_branches() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️native-deps.json")).unwrap();
        for case in cases {
            let strings = |name| serde_json::from_value::<Vec<String>>(case[name].clone()).unwrap();
            let graph = |name| serde_json::from_value::<Vec<(String, Vec<String>)>>(case[name].clone()).unwrap();
            let selected = strings("selected");
            let available = graph("available");
            let mut edges = available.clone();
            edges.extend(graph("resident"));
            let invalid = strings("versionInvalid");
            let failed = super::native_group_dependency_failures(&selected, |root| {
                let closure = order_plugin_group(root, &available)?;
                if closure.iter().any(|id| invalid.contains(id)) { return Err("unavailable dependency version".into()); }
                Ok(closure)
            });
            assert_eq!(failed, strings("failed"), "{}", case["name"]);
            assert_eq!(super::native_group_safe_ids(&selected, &failed, &edges), strings("admitted"), "{}", case["name"]);
        }
    }

    #[test]
    fn native_store_group_failures_preserve_affected_branches() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️native-store-failures.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let strings = |name| serde_json::from_value::<Vec<String>>(case[name].clone()).unwrap();
            let edges = serde_json::from_value::<Vec<(String, Vec<String>)>>(case["edges"].clone()).unwrap();
            assert_eq!(super::native_group_safe_ids(&strings("selected"), &strings("failed"), &edges), strings("safe"), "{}", case["name"]);
        }
    }

    #[test]
    fn native_disabled_store_dependency_matches_portable_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️native-store-activation.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let strings = |key| serde_json::from_value::<Vec<String>>(case[key].clone()).unwrap();
            assert_eq!(super::native_disabled_extension_permits(&strings("selected"), &strings("mounting"), &strings("disabled")), case["permitted"].as_bool().unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn native_store_roster_recheck_matches_portable_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️native-store-roster.json")).unwrap();
        for case in cases.as_array().unwrap() {
            assert_eq!(super::native_store_roster_matches(case["staged"].as_array().unwrap(), case["current"].as_array().unwrap()), case["matches"].as_bool().unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn native_mount_suppression_matches_portable_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️native-suppression.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let strings = |name: &str| serde_json::from_value::<Vec<String>>(case[name].clone()).unwrap();
            let selected = strings("selected"); let mounting = strings("mounting");
            let suppressed = strings("suppressed").into_iter().collect();
            assert_eq!(super::native_suppression_permits(case["automatic"].as_bool().unwrap(), &selected, mounting.iter().map(String::as_str), &suppressed), case["allowed"].as_bool().unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn affected_resident_identity_matches_portable_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️affected-residents.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let old = case["old"].as_array().unwrap();
            let current = case["current"].as_array().unwrap();
            let ids = serde_json::from_value(case["affected"].clone()).unwrap();
            let matches = super::affected_residents_match(old, current, &ids, |entry| entry["id"].as_str().unwrap(), |left, right| left == right);
            assert_eq!(matches, case["allowed"].as_bool().unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn browser_reload_affected_residents_match_portable_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️browser-reload.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let old = case["old"].as_array().unwrap();
            let current = case["current"].as_array().unwrap();
            let affected: std::collections::BTreeSet<String> = case["selected"].as_array().unwrap().iter().chain(case["closure"].as_array().unwrap()).map(|value| value.as_str().unwrap().to_string()).collect();
            let same = super::affected_residents_match(old, current, &affected, |entry| entry["id"].as_str().unwrap(), |left, right| left == right);
            let allowed = same && case["tagBefore"] == case["tagAfter"] && case["scope"].as_bool().unwrap();
            assert_eq!(allowed, case["allowed"].as_bool().unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn native_group_catalog_resume_matches_portable_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️native-group-catalog.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let flag = |name: &str| case[name].as_bool().unwrap();
            assert_eq!(super::native_group_catalog_can_resume(flag("cancelled"), flag("residentsMatch"), flag("sourceMatch"), flag("operationMatch")), flag("admitted"), "{}", case["name"]);
        }
    }

    #[test]
    fn native_independent_replacements_match_portable_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️native-leaf.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let strings = |name: &str| serde_json::from_value::<std::collections::BTreeSet<String>>(case[name].clone()).unwrap();
            let edges = |name: &str| serde_json::from_value::<Vec<(String, Vec<String>)>>(case[name].clone()).unwrap();
            let selected = strings("selected"); let blocked = strings("blocked"); let candidate = edges("candidate"); let resident = edges("resident");
            let graph: Vec<_> = candidate.iter().chain(&resident).cloned().collect();
            let (safe, deferred) = crate::partition_plugin_reload(&selected, &graph, &blocked);
            let actual = super::native_include_independent_reload(&candidate, &resident, &blocked, safe, deferred);
            assert_eq!(actual, (strings("safe"), strings("deferred")), "{}", case["name"]);
        }
    }

    #[test]
    fn native_roster_plan_matches_portable_cases() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️native-roster-plan.json")).unwrap();
        for case in cases {
            let resident = serde_json::from_value(case["resident"].clone()).unwrap();
            let catalog = serde_json::from_value(case["catalog"].clone()).unwrap();
            let known = serde_json::from_value(case["known"].clone()).unwrap();
            let suppressed = serde_json::from_value(case["suppressed"].clone()).unwrap();
            let plan = super::plan_native_roster(&resident, &known, &catalog, &suppressed);
            assert_eq!(plan.replacements, serde_json::from_value::<Vec<String>>(case["replace"].clone()).unwrap(), "{}", case["name"]);
            assert_eq!(plan.removals, serde_json::from_value::<Vec<String>>(case["remove"].clone()).unwrap(), "{}", case["name"]);
            assert_eq!(plan.insertions, serde_json::from_value::<Vec<String>>(case["install"].clone()).unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn detached_native_reload_rechecks_ownership_before_publication() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️native-reload-sequencing.json")).unwrap();
        for case in cases {
            assert_eq!(super::native_reload_can_publish(case["cancelled"].as_bool().unwrap(), case["residentsMatch"].as_bool().unwrap(), case["eligible"].as_bool().unwrap()), case["publish"].as_bool().unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn active_session_blocks_destructive_group_operations() {
        let ids = vec!["alpha".to_string(), "beta".to_string()];
        assert!(validate_plugin_group(&ids, Some("beta")).is_err());
        assert!(validate_plugin_group(&ids, Some("other")).is_ok());
        assert!(validate_plugin_group(&ids, None).is_ok());
    }

    #[test]
    fn dependencies_load_first_and_cycles_are_refused() {
        let graph = vec![("app".to_string(), vec!["base".to_string()]), ("base".to_string(), vec![])];
        assert_eq!(order_plugin_group(&["app".into()], &graph).unwrap(), vec!["base", "app"]);
        assert!(order_plugin_group(&["missing".into()], &graph).is_err());
        let cycle = vec![("a".to_string(), vec!["b".to_string()]), ("b".to_string(), vec!["a".to_string()])];
        assert!(order_plugin_group(&["a".into()], &cycle).is_err());
    }

    #[test]
    fn browser_retirement_protects_resident_and_dormant_prerequisites() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../../../../../🎯️targets/🧊️wgpu/🎞️frame-worker/plugin-group-unload.cases.json")).unwrap();
        for case in cases {
            let ids = |key: &str| serde_json::from_value::<Vec<String>>(case[key].clone()).unwrap();
            let residents: Vec<(String, Vec<String>)> = serde_json::from_value(case["residents"].clone()).unwrap();
            let catalog: Vec<(String, Vec<String>)> = serde_json::from_value(case["catalog"].clone()).unwrap();
            assert_eq!(super::plan_plugin_group_retirement(&ids("selected"), &ids("protected"), &residents, &catalog), (ids("retire"), ids("retain")), "{}", case["name"]);
        }
    }

    #[test]
    fn browser_reload_validates_portable_candidate_closures() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../../../../../🎯️targets/🧊️wgpu/🎞️frame-worker/plugin-reload.cases.json")).unwrap();
        for case in cases {
            let selected: Vec<String> = serde_json::from_value(case["selected"].clone()).unwrap();
            let installed: std::collections::BTreeSet<String> = serde_json::from_value(case["resident"].clone()).unwrap();
            let staged: std::collections::BTreeSet<String> = serde_json::from_value(case["expected"].clone()).unwrap();
            let graph: Vec<(String, Vec<String>)> = serde_json::from_value::<std::collections::BTreeMap<String, Vec<String>>>(case["dependencies"].clone()).unwrap().into_iter().collect();
            let result = super::validate_browser_reload_closure(&selected, &installed, &staged, &graph);
            if case["name"] == "cycle is bounded" { assert!(result.is_err()); } else {
                let closure = result.unwrap();
                if staged.contains("b") { assert!(closure.iter().position(|id| id == "b") < closure.iter().position(|id| id == "a")); }
                let mut extra = staged.clone();
                extra.insert("unrelated".into());
                assert!(super::validate_browser_reload_closure(&selected, &installed, &extra, &graph).is_err());
            }
        }
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn native_direct_replacement_validates_all_resident_pins() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../../../../../🎯️targets/🧊️wgpu/🎞️frame-worker/native-direct-extension.cases.json")).unwrap();
        for case in cases {
            let manifest = |row: &serde_json::Value| {
                let dependencies: Vec<_> = row["deps"].as_array().unwrap().iter().map(|dependency| serde_json::json!({"pluginId": dependency["id"], "version": dependency["version"]})).collect();
                serde_json::from_value::<semio_framework::manifest::PluginManifest>(serde_json::json!({
                    "pluginId": row["id"], "version": row["version"], "dependencies": dependencies,
                    "label": { "native": {"en": "Fixture", "de": "Test"}, "reuse": {"en": "Fixture", "de": "Test"} },
                    "apps": [], "examples": []
                })).unwrap()
            };
            let candidate = manifest(&case["candidate"]);
            let mut planned: std::collections::BTreeMap<_, _> = case["resident"].as_array().unwrap().iter().map(manifest).map(|manifest| (manifest.plugin_id.clone(), manifest)).collect();
            planned.insert(candidate.plugin_id.clone(), candidate);
            let manifests: Vec<_> = planned.into_values().collect();
            assert_eq!(super::validate_native_resident_graph(&manifests).is_ok(), case["accepted"].as_bool().unwrap(), "{}", case["name"]);
        }
    }

    #[test]
    fn browser_reload_publishes_only_independent_admitted_branches() {
        use semio_framework::manifest::PluginManifest;
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../../../../../🎯️targets/🧊️wgpu/🎞️frame-worker/plugin-group-partial.cases.json")).unwrap();
        let manifests = |rows: &serde_json::Value| rows.as_array().unwrap().iter().map(|row| {
            serde_json::from_value::<PluginManifest>(serde_json::json!({
                "pluginId": row["id"], "version": row["version"], "dependencies": row["dependencies"],
                "label": { "native": {"en": "Fixture", "de": "Test"}, "reuse": {"en": "Fixture", "de": "Test"} },
                "apps": [], "examples": [],
            })).unwrap()
        }).collect::<Vec<_>>();
        for case in cases {
            let selected: Vec<String> = serde_json::from_value(case["selected"].clone()).unwrap();
            let blocked = serde_json::from_value(case["blocked"].clone()).unwrap();
            let resident = manifests(&case["resident"]);
            let staged = manifests(&case["staged"]);
            let resident: Vec<_> = resident.iter().collect();
            let staged: Vec<_> = staged.iter().collect();
            let (order, affected, retained) = super::plan_browser_group_publication(&selected, &resident, &staged, blocked).unwrap();
            assert_eq!(order, serde_json::from_value::<Vec<String>>(case["commit"].clone()).unwrap(), "{}", case["name"]);
            assert_eq!(retained, serde_json::from_value::<Vec<String>>(case["retained"].clone()).unwrap(), "{}", case["name"]);
            assert!(order.iter().all(|id| affected.contains(id)), "{}", case["name"]);
        }
    }

    #[test]
    fn group_retirement_keeps_only_selected_members_still_in_use() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../../../../🏛️ShellHost/🚀️plugin-lifecycle/group-plan.cases.json")).unwrap();
        for case in cases.iter().filter(|case| case["error"] != true || case["unloadAfterLoadRefused"] == true) {
            let ids = |value: &serde_json::Value| serde_json::from_value::<Vec<String>>(value.clone()).unwrap();
            let active = ids(&case["active"]);
            let graph: Vec<_> = case["entries"].as_array().unwrap().iter().filter_map(|entry| {
                let id = entry["pluginId"].as_str().unwrap();
                if !active.iter().any(|resident| resident == id) { return None; }
                let dependencies = entry["dependencies"].as_array().into_iter().flatten()
                    .filter(|edge| edge["activation"].as_str() != Some("on-demand"))
                    .map(|edge| edge["pluginId"].as_str().unwrap().to_string()).collect();
                Some((id.to_string(), dependencies))
            }).collect();
            let (mut retireable, retained) = super::plan_plugin_group_retirement(&ids(&case["selected"]), &ids(&case["protected"]), &graph, &[]);
            let mut expected = ids(&case["expected"]["unload"]);
            retireable.sort_unstable();
            expected.sort_unstable();
            assert_eq!(retireable, expected, "{}", case["name"]);
            assert_eq!(retained, ids(&case["expected"]["blocked"]), "{}", case["name"]);
        }
    }

    #[test]
    fn group_load_order_matches_the_portable_plan() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../../../../🏛️ShellHost/🚀️plugin-lifecycle/group-plan.cases.json")).unwrap();
        for case in cases {
            let graph: Vec<_> = case["entries"].as_array().unwrap().iter().map(|entry| {
                let dependencies = entry["dependencies"].as_array().into_iter().flatten()
                    .filter(|dependency| dependency["activation"].as_str() != Some("on-demand"))
                    .map(|dependency| dependency["pluginId"].as_str().unwrap().to_string()).collect();
                (entry["pluginId"].as_str().unwrap().to_string(), dependencies)
            }).collect();
            let selected: Vec<String> = serde_json::from_value(case["selected"].clone()).unwrap();
            let active: Vec<String> = serde_json::from_value(case["active"].clone()).unwrap();
            let expected: Vec<String> = serde_json::from_value(case["expected"]["load"].clone()).unwrap();
            let plan = order_plugin_group(&selected, &graph);
            assert_eq!(plan.is_err(), case["error"].as_bool().unwrap_or(false), "{}", case["name"]);
            if let Ok(mut ordered) = plan {
                let reload = case["reload"].as_bool().unwrap_or(false);
                ordered.retain(|id| !active.contains(id) || (reload && selected.contains(id)));
                assert_eq!(ordered, expected, "{}", case["name"]);
            }
        }
    }
}

#[cfg(any(test, target_arch = "wasm32"))]
pub fn browser_reload_invalidates_snapshot(cancelled: bool) -> bool {
    !cancelled
}

pub fn affected_residents_match<T>(old: &[T], current: &[T], ids: &std::collections::BTreeSet<String>, id: impl for<'a> Fn(&'a T) -> &'a str, same: impl Fn(&T, &T) -> bool) -> bool {
    ids.iter().all(|target| match (old.iter().find(|entry| id(entry) == target.as_str()), current.iter().find(|entry| id(entry) == target.as_str())) {
        (None, None) => true,
        (Some(before), Some(after)) => same(before, after),
        _ => false,
    })
}

#[cfg(not(target_arch = "wasm32"))]
pub fn native_reload_can_publish(cancelled: bool, residents_match: bool, eligible: bool) -> bool {
    !cancelled && residents_match && eligible
}

#[cfg(not(target_arch = "wasm32"))]
pub fn native_group_tags(entry: &ProgramBridgeEntry) -> (String, Vec<String>) {
    (entry.plugin_id.clone(), entry.manifest.tags.clone())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn native_selected_group_members(tag: &str, source: &[ProgramBridgeEntry], residents: Vec<(String, Vec<String>)>, unloading: bool) -> Vec<String> {
    crate::source_plugin_group_ids(tag, source.iter().map(native_group_tags), residents, unloading)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn native_plugin_load_plan<'a>(entries: &'a [ProgramBridgeEntry], residents: &'a [ProgramBridgeEntry], selected: &[String], reloading: bool) -> (std::collections::BTreeMap<&'a str, &'a ProgramBridgeEntry>, Vec<(String, Vec<String>)>) {
    let mut planned: std::collections::BTreeMap<_, _> = entries.iter().map(|entry| (entry.plugin_id.as_str(), entry)).collect();
    for entry in residents {
        if !reloading || !selected.contains(&entry.plugin_id) { planned.insert(entry.plugin_id.as_str(), entry); }
    }
    let graph = planned.values().map(|entry| (entry.plugin_id.clone(), entry.manifest.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect())).collect();
    (planned, graph)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn native_plugin_dependency_order(
    roots: &[String], planned: &std::collections::BTreeMap<&str, &ProgramBridgeEntry>, graph: &[(String, Vec<String>)],
) -> Result<Vec<String>, String> {
    let closure = order_plugin_group(roots, graph)?;
    let manifests: Vec<_> = closure.iter().map(|id| planned[id.as_str()].manifest.clone()).collect();
    semio_framework::manifest::resolve_load_order(&manifests).map_err(|error| format!("plugin dependency graph: {error:?}"))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn native_group_dependency_failures(
    selected: &[String], mut order: impl FnMut(&[String]) -> Result<Vec<String>, String>,
) -> Vec<String> {
    selected.iter().filter(|id| order(std::slice::from_ref(*id)).is_err()).cloned().collect()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn native_plugin_load_closure(selected: &[String], graph: &[(String, Vec<String>)]) -> Vec<String> {
    order_plugin_group(selected, graph).unwrap_or_else(|_| selected.iter().filter_map(|id| order_plugin_group(std::slice::from_ref(id), graph).ok()).flatten().collect())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn native_store_preflight_ids(entries: &[ProgramBridgeEntry], residents: &[ProgramBridgeEntry], selected: &[String], reloading: bool) -> std::collections::BTreeSet<String> {
    let (_, graph) = native_plugin_load_plan(entries, residents, selected, reloading);
    let resident: std::collections::BTreeSet<_> = residents.iter().map(|entry| entry.plugin_id.as_str()).collect();
    native_plugin_load_closure(selected, &graph).into_iter()
        .filter(|id| !resident.contains(id.as_str()) || reloading && selected.contains(id)).collect()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn native_catalog_entry_matches(left: &ProgramBridgeEntry, right: &ProgramBridgeEntry) -> bool {
    left.plugin_id == right.plugin_id && left.package_id == right.package_id && left.component_sha256 == right.component_sha256
        && left.wasm_artifact_path() == right.wasm_artifact_path() && left.native_consumes() == right.native_consumes() && left.native_artifact_kinds() == right.native_artifact_kinds()
        && serde_json::to_value(&left.manifest).ok().zip(serde_json::to_value(&right.manifest).ok()).is_some_and(|(a, b)| a == b)
}

#[cfg(not(target_arch = "wasm32"))]
pub struct NativeRosterPlan {
    pub replacements: Vec<String>,
    pub removals: Vec<String>,
    pub insertions: Vec<String>,
}

#[cfg(not(target_arch = "wasm32"))]
pub fn plan_native_roster(resident: &std::collections::BTreeMap<String, serde_json::Value>, known: &std::collections::BTreeSet<String>, catalog: &std::collections::BTreeMap<String, serde_json::Value>, suppressed: &std::collections::BTreeSet<String>) -> NativeRosterPlan {
    let replacements = resident.iter().filter_map(|(id, old)| catalog.get(id).filter(|next| *next != old).map(|_| id.clone())).collect();
    let removals = resident.keys().filter(|id| !catalog.contains_key(*id)).cloned().collect();
    let insertions = catalog.keys().filter(|id| !known.contains(*id) && !resident.contains_key(*id) && !suppressed.contains(*id)).cloned().collect();
    NativeRosterPlan { replacements, removals, insertions }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn native_roster_projection(entry: &ProgramBridgeEntry) -> Result<serde_json::Value, String> {
    Ok(serde_json::json!({ "package": entry.package_id.as_deref(), "component": entry.component_sha256.as_deref(), "manifest": serde_json::to_value(&entry.manifest).map_err(|error| error.to_string())?, "consumes": entry.native_consumes(), "activationKinds": entry.native_artifact_kinds() }))
}

pub fn validate_plugin_group(ids: &[String], active: Option<&str>) -> Result<(), String> {
    if active.is_some_and(|id| ids.iter().any(|candidate| candidate == id)) {
        return Err("cannot unload or reload the active session plugin".into());
    }
    Ok(())
}

pub fn order_plugin_group(ids: &[String], graph: &[(String, Vec<String>)]) -> Result<Vec<String>, String> {
    use std::collections::{HashMap, HashSet};

    let dependencies: HashMap<_, _> = graph.iter().map(|(id, dependencies)| (id.as_str(), dependencies)).collect();
    let mut visiting = HashSet::new();
    let mut visited = HashSet::new();
    let mut ordered = Vec::new();
    for root in ids {
        let mut pending = vec![(root.as_str(), false)];
        while let Some((id, complete)) = pending.pop() {
            if complete {
                visiting.remove(id);
                visited.insert(id);
                ordered.push(id.to_string());
                continue;
            }
            if visited.contains(id) { continue; }
            if !visiting.insert(id) { return Err(format!("plugin dependency cycle at {id}")); }
            let children = dependencies.get(id).ok_or_else(|| format!("plugin dependency {id} is unavailable"))?;
            pending.push((id, true));
            pending.extend(children.iter().rev().map(|child| (child.as_str(), false)));
        }
    }
    Ok(ordered)
}

/// 🧮️ Keeps protected owners and their transitive resident prerequisites.
pub fn plan_plugin_group_retirement(selected: &[String], protected: &[String], residents: &[(String, Vec<String>)], catalog: &[(String, Vec<String>)]) -> (Vec<String>, Vec<String>) {
    use std::collections::{BTreeMap, BTreeSet};

    let selected: BTreeSet<_> = selected.iter().map(String::as_str).collect();
    let dependencies: BTreeMap<_, _> = catalog.iter().chain(residents).map(|(id, dependencies)| (id.as_str(), dependencies)).collect();
    let mut pending: Vec<_> = residents.iter().map(|(id, _)| id.as_str()).filter(|id| !selected.contains(id)).collect();
    pending.extend(protected.iter().map(String::as_str));
    let mut retained = BTreeSet::new();
    while let Some(id) = pending.pop() {
        if let Some(children) = dependencies.get(id).filter(|_| retained.insert(id)) {
            pending.extend(children.iter().map(String::as_str));
        }
    }
    let known_members = selected.into_iter().filter(|id| dependencies.contains_key(id));
    let (keep, retire): (Vec<_>, Vec<_>) = known_members.map(str::to_string).partition(|id| retained.contains(id.as_str()));
    (retire, keep)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn native_group_unload_with_invocations<'a>(selected: &[String], protected: &[String], residents: &[(String, Vec<String>)], catalog: &[(String, Vec<String>)], pending: impl Iterator<Item = &'a str>) -> (Vec<String>, Vec<String>) {
    let mut owners = protected.to_vec();
    owners.extend(pending.map(str::to_string));
    plan_plugin_group_retirement(selected, &owners, residents, catalog)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn native_include_independent_reload(
    candidate: &[(String, Vec<String>)], resident: &[(String, Vec<String>)], blocked: &std::collections::BTreeSet<String>,
    mut safe: std::collections::BTreeSet<String>, mut deferred: std::collections::BTreeSet<String>,
) -> (std::collections::BTreeSet<String>, std::collections::BTreeSet<String>) {
    let independent: Vec<_> = deferred.iter().filter(|id| {
        let mut rows = candidate.iter().filter(|(owner, _)| owner == *id);
        !blocked.contains(*id) && rows.next().is_some_and(|(_, deps)| deps.is_empty()) && rows.next().is_none()
            && resident.iter().all(|(_, deps)| !deps.contains(*id))
    }).cloned().collect();
    for id in independent { deferred.remove(&id); safe.insert(id); }
    (safe, deferred)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn native_group_catalog_can_resume(cancelled: bool, residents_match: bool, source_match: bool, operation_match: bool) -> bool {
    !cancelled && residents_match && source_match && operation_match
}

#[cfg(not(target_arch = "wasm32"))]
pub fn native_suppression_permits<'a>(automatic: bool, selected: &[String], mounting: impl IntoIterator<Item = &'a str>, suppressed: &std::collections::BTreeSet<String>) -> bool {
    !mounting.into_iter().any(|id| suppressed.contains(id) && (automatic || !selected.iter().any(|entry| entry.as_str() == id)))
}

pub fn validate_browser_reload_closure(
    selected: &[String], installed: &std::collections::BTreeSet<String>, staged: &std::collections::BTreeSet<String>, graph: &[(String, Vec<String>)],
) -> Result<Vec<String>, String> {
    if selected.iter().any(|id| !staged.contains(id)) || staged.iter().any(|id| installed.contains(id) && !selected.contains(id)) {
        return Err("browser reload returned an invalid candidate set".into());
    }
    let closure = order_plugin_group(selected, graph)?;
    let expected: std::collections::BTreeSet<_> = closure.iter().filter(|id| selected.contains(id) || !installed.contains(*id)).cloned().collect();
    if *staged != expected { return Err("browser reload returned an invalid dependency closure".into()); }
    Ok(closure)
}

/// 🧮️ Narrows one browser lease to coherent selected branches and their staged prerequisites.
pub fn plan_browser_group_publication(
    selected: &[String], resident: &[&semio_framework::manifest::PluginManifest], staged: &[&semio_framework::manifest::PluginManifest],
    mut blocked: std::collections::BTreeSet<String>,
) -> Result<(Vec<String>, std::collections::BTreeSet<String>, Vec<String>), String> {
    use std::collections::{BTreeMap, BTreeSet};

    let installed: BTreeMap<_, _> = resident.iter().map(|manifest| (manifest.plugin_id.clone(), *manifest)).collect();
    let candidates: BTreeMap<_, _> = staged.iter().map(|manifest| (manifest.plugin_id.clone(), *manifest)).collect();
    let chosen: BTreeSet<_> = selected.iter().cloned().collect();
    if chosen.len() != selected.len() || candidates.len() != staged.len() || candidates.keys().any(|id| installed.contains_key(id) && !chosen.contains(id)) {
        return Err("browser reload returned an invalid candidate set".into());
    }
    let edges: Vec<_> = resident.iter().chain(staged).map(|manifest| (
        manifest.plugin_id.clone(),
        manifest.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect(),
    )).collect();
    let resident_chosen: BTreeSet<_> = chosen.iter().filter(|id| installed.contains_key(*id)).cloned().collect();
    blocked.extend(chosen.iter().filter(|id| !candidates.contains_key(*id)).cloned());
    loop {
        let (_, held_residents) = crate::partition_plugin_reload(&resident_chosen, &edges, &blocked);
        let roots: Vec<_> = chosen.difference(&blocked).filter(|id| !held_residents.contains(*id)).cloned().collect();
        if roots.is_empty() { return Ok((Vec::new(), BTreeSet::new(), chosen.into_iter().collect())); }
        let mut available = installed.clone();
        let eligible_candidates: BTreeSet<_> = candidates.keys().filter(|id| !blocked.contains(*id) && !held_residents.contains(*id)).cloned().collect();
        for id in &eligible_candidates {
            available.insert(id.clone(), candidates[id]);
        }
        let graph: Vec<_> = available.values().map(|manifest| (
            manifest.plugin_id.clone(),
            manifest.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect(),
        )).collect();
        let mut affected = BTreeSet::new();
        let mut unavailable = BTreeSet::new();
        for root in &roots {
            match order_plugin_group(std::slice::from_ref(root), &graph) {
                Ok(closure) => affected.extend(closure),
                Err(_) => { unavailable.insert(root.clone()); }
            }
        }
        if !unavailable.is_empty() {
            blocked.extend(unavailable);
            continue;
        }
        let admitted: BTreeSet<_> = affected.intersection(&eligible_candidates).cloned().collect();
        let mut planned = installed.clone();
        for id in &admitted { planned.insert(id.clone(), candidates[id]); }
        let manifests: Vec<_> = planned.values().map(|manifest| (**manifest).clone()).collect();
        match semio_framework::manifest::resolve_load_order(&manifests) {
            Ok(order) => return Ok((order.into_iter().filter(|id| admitted.contains(id)).collect(), affected, chosen.difference(&admitted).cloned().collect())),
            Err(error) => {
                use semio_framework::manifest::DependencyGraphError;
                let related: Vec<_> = match error {
                    DependencyGraphError::MissingDependency { plugin_id, depends_on } | DependencyGraphError::VersionMismatch { plugin_id, depends_on, .. } => {
                        vec![if admitted.contains(&plugin_id) { plugin_id } else { depends_on }]
                    }
                    DependencyGraphError::Cycle { members } => members,
                };
                let previous = blocked.len();
                blocked.extend(related.into_iter().filter(|id| admitted.contains(id)));
                if blocked.len() == previous { return Err("browser plugin dependency graph changed during reload".into()); }
            }
        }
    }
}
