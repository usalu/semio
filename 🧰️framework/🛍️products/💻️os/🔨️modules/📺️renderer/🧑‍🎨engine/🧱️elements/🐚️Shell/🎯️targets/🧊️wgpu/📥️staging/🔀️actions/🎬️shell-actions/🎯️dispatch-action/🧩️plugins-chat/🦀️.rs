//! 🧩️ Plugin, extension and chat actions: install, reload and uninstall of plugins and extensions, chat drafts and tool call cancellation. See [`super`].

use super::*;

#[cfg(not(target_arch = "wasm32"))]
#[path = "📦️native-hub-group-lifecycle.rs"]
mod native_hub_group_lifecycle;

#[cfg(not(target_arch = "wasm32"))]
#[path = "📇️native-hub-group/🦀️.rs"]
mod native_hub_group;
#[cfg(not(target_arch = "wasm32"))]
use native_hub_group::plan_native_hub_group_acquisition;

#[cfg(not(target_arch = "wasm32"))]
fn validate_native_resident_graph(manifests: &[semio_framework::manifest::PluginManifest]) -> Result<(), String> {
    semio_framework::manifest::resolve_load_order(manifests).map(|_| ()).map_err(|error| format!("plugin dependency graph: {error:?}"))
}

#[cfg(not(target_arch = "wasm32"))]
fn native_group_catalog_progress(total: usize, completed: usize, current: bool, cancelled: bool) -> Option<(usize, usize)> {
    if !current || cancelled { return None; }
    total.checked_sub(1).map(|total| (completed.min(total), total))
}

#[cfg(not(target_arch = "wasm32"))]
fn native_store_roster_matches<T: PartialEq>(staged: &[T], current: &[T]) -> bool { staged == current }

#[cfg(not(target_arch = "wasm32"))]
fn native_group_safe_ids(selected: &[String], failed: &[String], edges: &[(String, Vec<String>)]) -> Vec<String> {
    let mut candidates: std::collections::BTreeSet<_> = selected.iter().cloned().collect();
    candidates.extend(failed.iter().cloned());
    let blocked = failed.iter().cloned().collect();
    let (safe, _) = semio_renderer_wgpu_shell_plugins::partition_plugin_reload(&candidates, edges, &blocked);
    selected.iter().filter(|id| safe.contains(*id)).cloned().collect()
}

#[cfg(not(target_arch = "wasm32"))]
fn finish_native_committed_operation(install: &mut Option<semio_renderer_wgpu_shell_plugins::ShellPluginInstall>, recovery: &mut Option<(String, bool)>, selected: &[String]) {
    *install = None;
    if recovery.as_ref().is_some_and(|(id, _)| selected.contains(id)) { *recovery = None; }
}

#[cfg(not(target_arch = "wasm32"))]
fn native_retirement_has_pending_invocation<'a>(selected: &[String], pending: impl Iterator<Item = &'a str>) -> bool {
    pending.into_iter().any(|id| selected.iter().any(|selected| selected == id))
}

#[cfg(not(target_arch = "wasm32"))]
fn native_disabled_extension_permits(selected: &[String], mounting: &[String], disabled: &[String]) -> bool {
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
            let mut install = Some(semio_renderer_wgpu_shell_plugins::ShellPluginInstall::new("group".into(), semio_renderer_wgpu_shell_plugins::ShellPluginInstallPhase::Loading, None, semio_framework_async::CancelToken::root_now()));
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
            let (safe, deferred) = semio_renderer_wgpu_shell_plugins::partition_plugin_reload(&selected, &graph, &blocked);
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
fn browser_reload_invalidates_snapshot(cancelled: bool) -> bool {
    !cancelled
}

fn affected_residents_match<T>(old: &[T], current: &[T], ids: &std::collections::BTreeSet<String>, id: impl for<'a> Fn(&'a T) -> &'a str, same: impl Fn(&T, &T) -> bool) -> bool {
    ids.iter().all(|target| match (old.iter().find(|entry| id(entry) == target.as_str()), current.iter().find(|entry| id(entry) == target.as_str())) {
        (None, None) => true,
        (Some(before), Some(after)) => same(before, after),
        _ => false,
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn native_reload_can_publish(cancelled: bool, residents_match: bool, eligible: bool) -> bool {
    !cancelled && residents_match && eligible
}

#[cfg(not(target_arch = "wasm32"))]
enum NativePluginSelectionTarget<'a> {
    Named(&'a str),
    Group(&'a str, Vec<String>),
}

#[cfg(not(target_arch = "wasm32"))]
fn native_group_tags(entry: &ProgramBridgeEntry) -> (String, Vec<String>) {
    (entry.plugin_id.clone(), entry.manifest.tags.clone())
}

#[cfg(not(target_arch = "wasm32"))]
fn native_group_members(tag: &str, source: &[ProgramBridgeEntry], residents: Vec<(String, Vec<String>)>) -> Vec<String> {
    semio_renderer_wgpu_shell_plugins::source_plugin_group_ids(tag, source.iter().map(native_group_tags), residents)
}

#[cfg(not(target_arch = "wasm32"))]
fn native_selected_group_members(tag: &str, source: &[ProgramBridgeEntry], residents: Vec<(String, Vec<String>)>, unloading: bool) -> Vec<String> {
    if unloading {
        return semio_renderer_wgpu_shell_plugins::source_plugin_group_ids(tag, source.iter().map(native_group_tags).chain(residents), std::iter::empty());
    }
    native_group_members(tag, source, residents)
}

#[cfg(not(target_arch = "wasm32"))]
fn native_plugin_load_plan<'a>(entries: &'a [ProgramBridgeEntry], residents: &'a [ProgramBridgeEntry], selected: &[String], reloading: bool) -> (std::collections::BTreeMap<&'a str, &'a ProgramBridgeEntry>, Vec<(String, Vec<String>)>) {
    let mut planned: std::collections::BTreeMap<_, _> = entries.iter().map(|entry| (entry.plugin_id.as_str(), entry)).collect();
    for entry in residents {
        if !reloading || !selected.contains(&entry.plugin_id) { planned.insert(entry.plugin_id.as_str(), entry); }
    }
    let graph = planned.values().map(|entry| (entry.plugin_id.clone(), entry.manifest.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect())).collect();
    (planned, graph)
}

#[cfg(not(target_arch = "wasm32"))]
fn native_plugin_dependency_order(
    roots: &[String], planned: &std::collections::BTreeMap<&str, &ProgramBridgeEntry>, graph: &[(String, Vec<String>)],
) -> Result<Vec<String>, String> {
    let closure = order_plugin_group(roots, graph)?;
    let manifests: Vec<_> = closure.iter().map(|id| planned[id.as_str()].manifest.clone()).collect();
    semio_framework::manifest::resolve_load_order(&manifests).map_err(|error| format!("plugin dependency graph: {error:?}"))
}

#[cfg(not(target_arch = "wasm32"))]
fn native_group_dependency_failures(
    selected: &[String], mut order: impl FnMut(&[String]) -> Result<Vec<String>, String>,
) -> Vec<String> {
    selected.iter().filter(|id| order(std::slice::from_ref(*id)).is_err()).cloned().collect()
}

#[cfg(not(target_arch = "wasm32"))]
fn native_plugin_load_closure(selected: &[String], graph: &[(String, Vec<String>)]) -> Vec<String> {
    order_plugin_group(selected, graph).unwrap_or_else(|_| selected.iter().filter_map(|id| order_plugin_group(std::slice::from_ref(id), graph).ok()).flatten().collect())
}

#[cfg(not(target_arch = "wasm32"))]
fn native_store_preflight_ids(entries: &[ProgramBridgeEntry], residents: &[ProgramBridgeEntry], selected: &[String], reloading: bool) -> std::collections::BTreeSet<String> {
    let (_, graph) = native_plugin_load_plan(entries, residents, selected, reloading);
    let resident: std::collections::BTreeSet<_> = residents.iter().map(|entry| entry.plugin_id.as_str()).collect();
    native_plugin_load_closure(selected, &graph).into_iter()
        .filter(|id| !resident.contains(id.as_str()) || reloading && selected.contains(id)).collect()
}

#[cfg(not(target_arch = "wasm32"))]
fn native_catalog_entry_matches(left: &ProgramBridgeEntry, right: &ProgramBridgeEntry) -> bool {
    left.plugin_id == right.plugin_id && left.package_id == right.package_id && left.component_sha256 == right.component_sha256
        && left.wasm_artifact_path() == right.wasm_artifact_path() && left.native_consumes() == right.native_consumes() && left.native_artifact_kinds() == right.native_artifact_kinds()
        && serde_json::to_value(&left.manifest).ok().zip(serde_json::to_value(&right.manifest).ok()).is_some_and(|(a, b)| a == b)
}

#[cfg(not(target_arch = "wasm32"))]
struct NativeRosterPlan { replacements: Vec<String>, removals: Vec<String>, insertions: Vec<String> }

#[cfg(not(target_arch = "wasm32"))]
fn plan_native_roster(resident: &std::collections::BTreeMap<String, serde_json::Value>, known: &std::collections::BTreeSet<String>, catalog: &std::collections::BTreeMap<String, serde_json::Value>, suppressed: &std::collections::BTreeSet<String>) -> NativeRosterPlan {
    let replacements = resident.iter().filter_map(|(id, old)| catalog.get(id).filter(|next| *next != old).map(|_| id.clone())).collect();
    let removals = resident.keys().filter(|id| !catalog.contains_key(*id)).cloned().collect();
    let insertions = catalog.keys().filter(|id| !known.contains(*id) && !resident.contains_key(*id) && !suppressed.contains(*id)).cloned().collect();
    NativeRosterPlan { replacements, removals, insertions }
}

#[cfg(not(target_arch = "wasm32"))]
fn native_roster_projection(entry: &ProgramBridgeEntry) -> Result<serde_json::Value, String> {
    Ok(serde_json::json!({ "package": entry.package_id.as_deref(), "component": entry.component_sha256.as_deref(), "manifest": serde_json::to_value(&entry.manifest).map_err(|error| error.to_string())?, "consumes": entry.native_consumes(), "activationKinds": entry.native_artifact_kinds() }))
}

fn validate_plugin_group(ids: &[String], active: Option<&str>) -> Result<(), String> {
    if active.is_some_and(|id| ids.iter().any(|candidate| candidate == id)) {
        return Err("cannot unload or reload the active session plugin".into());
    }
    Ok(())
}

fn order_plugin_group(ids: &[String], graph: &[(String, Vec<String>)]) -> Result<Vec<String>, String> {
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
fn plan_plugin_group_retirement(selected: &[String], protected: &[String], residents: &[(String, Vec<String>)], catalog: &[(String, Vec<String>)]) -> (Vec<String>, Vec<String>) {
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
fn native_group_unload_with_invocations<'a>(selected: &[String], protected: &[String], residents: &[(String, Vec<String>)], catalog: &[(String, Vec<String>)], pending: impl Iterator<Item = &'a str>) -> (Vec<String>, Vec<String>) {
    let mut owners = protected.to_vec();
    owners.extend(pending.map(str::to_string));
    plan_plugin_group_retirement(selected, &owners, residents, catalog)
}

#[cfg(not(target_arch = "wasm32"))]
fn native_include_independent_reload(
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
fn native_group_catalog_can_resume(cancelled: bool, residents_match: bool, source_match: bool, operation_match: bool) -> bool {
    !cancelled && residents_match && source_match && operation_match
}

#[cfg(not(target_arch = "wasm32"))]
fn native_suppression_permits<'a>(automatic: bool, selected: &[String], mounting: impl IntoIterator<Item = &'a str>, suppressed: &std::collections::BTreeSet<String>) -> bool {
    !mounting.into_iter().any(|id| suppressed.contains(id) && (automatic || !selected.iter().any(|entry| entry.as_str() == id)))
}

fn validate_browser_reload_closure(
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
fn plan_browser_group_publication(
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
        let (_, held_residents) = semio_renderer_wgpu_shell_plugins::partition_plugin_reload(&resident_chosen, &edges, &blocked);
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


impl<'ctx> ActionsCtx<'ctx> {
    /// 📦️ Selects independent resident group members and reports owners still in use.
    fn plan_group_unload(&mut self, selected: &[String], catalog: &[(String, Vec<String>)]) -> Result<Vec<String>, String> {
        if !self.opening.import_transfers.is_empty() { return Err("cannot retire plugins during a document operation".into()); }
        let mut protected: Vec<_> = self.docs.session.iter().chain(self.docs.spawned_session.iter()).map(|session| session.plugin_id.clone()).collect();
        if let Some(opening) = self.opening.document_opening.as_ref().filter(|opening| opening.running()) {
            protected.push(opening.plugin_id.clone());
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(actors) = self.opening.runtime_actors.as_ref() {
            protected.extend(actors.iter().filter(|actor| actor.resident).map(|actor| actor.plugin_id.clone()));
        }
        let graph: Vec<_> = self.plugins.plugins.iter().map(|entry| (
            entry.plugin_id.clone(),
            entry.manifest.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect(),
        )).collect();
        #[cfg(not(target_arch = "wasm32"))]
        let (retire, retained) = native_group_unload_with_invocations(selected, &protected, &graph, catalog, self.plugins.pending_extension_invocations.iter().map(|invocation| invocation.extension_id.as_str()).chain(self.plugins.draining_native_extension_invocations.iter().map(String::as_str)));
        #[cfg(target_arch = "wasm32")]
        let (retire, retained) = plan_plugin_group_retirement(selected, &protected, &graph, catalog);
        self.report_retained_group_plugins(&retained);
        Ok(retire)
    }

    /// 🔁️ Keeps the selected replacement closure separate from resident protected owners.
    fn plan_group_reload(&mut self, ids: &[String], mut graph: Vec<(String, Vec<String>)>) -> Vec<String> {
        let selected: std::collections::BTreeSet<_> = ids.iter().cloned().collect();
        #[cfg(not(target_arch = "wasm32"))]
        let candidate_graph = graph.clone();
        #[cfg(not(target_arch = "wasm32"))]
        let resident_graph: Vec<_> = self.plugins.plugins.iter().map(|entry| (entry.plugin_id.clone(), entry.manifest.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect())).collect();
        let outside_residents: std::collections::BTreeSet<_> = self.plugins.plugins.iter().filter(|entry| !selected.contains(&entry.plugin_id)).map(|entry| entry.plugin_id.as_str()).collect();
        graph.retain(|(id, _)| !outside_residents.contains(id.as_str()));
        graph.extend(self.plugins.plugins.iter().map(|entry| (
            entry.plugin_id.clone(),
            entry.manifest.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect(),
        )));
        let blocked = self.reload_blocked_owners(&selected);
        let (safe, retained) = semio_renderer_wgpu_shell_plugins::partition_plugin_reload(&selected, &graph, &blocked);
        #[cfg(not(target_arch = "wasm32"))]
        let (safe, retained) = native_include_independent_reload(&candidate_graph, &resident_graph, &blocked, safe, retained);
        self.report_retained_group_plugins(&retained.into_iter().collect::<Vec<_>>());
        safe.into_iter().collect()
    }

    /// 🔔️ Reports the selected plugins kept resident by a group operation.
    fn report_retained_group_plugins(&mut self, retained: &[String]) {
        if retained.is_empty() { return; }
        let message = if self.prefs.locale_id == "de" { "Weiterhin verwendete Plugins bleiben geladen" } else { "Plugins still in use remain loaded" };
        self.chrome.show_transient_notice(format!("{message} ({})", retained.join(", ")), semio_framework::Severity::Info, Some("shell.plugin-group.retained"));
        self.settle.owe_refresh(UiDirtyScope::Full);
    }

    /// 🛑️ Checks live document and dependency ownership before retiring plugins.
    fn preflight_plugin_retirement(&self, ids: &[String]) -> Result<(), String> {
        validate_plugin_group(ids, self.docs.session.as_ref().map(|session| session.plugin_id.as_str()))?;
        validate_plugin_group(ids, self.docs.spawned_session.as_ref().map(|session| session.plugin_id.as_str()))?;
        #[cfg(not(target_arch = "wasm32"))]
        if native_retirement_has_pending_invocation(ids, self.plugins.pending_extension_invocations.iter().map(|invocation| invocation.extension_id.as_str()).chain(self.plugins.draining_native_extension_invocations.iter().map(String::as_str))) { return Err("cannot retire extensions with pending invocations".into()); }
        if self.opening.document_opening.as_ref().is_some_and(|opening| opening.running() && ids.contains(&opening.plugin_id)) || !self.opening.import_transfers.is_empty() {
            return Err("cannot retire plugins during a document operation".into());
        }
        #[cfg(not(target_arch = "wasm32"))]
        if self.opening.runtime_actors.as_ref().is_some_and(|actors| actors.iter().any(|actor| actor.resident && ids.contains(&actor.plugin_id))) {
            return Err("cannot retire plugins with resident actors".into());
        }
        for entry in &self.plugins.plugins {
            if !ids.contains(&entry.plugin_id) && entry.manifest.dependencies.iter().any(|dependency| ids.contains(&dependency.plugin_id)) {
                return Err(format!("plugin {} depends on a selected plugin", entry.plugin_id));
            }
        }
        Ok(())
    }

    fn report_plugin_group_updated(&mut self) {
        let text = if self.prefs.locale_id == "de" { "Plugin-Gruppe aktualisiert" } else { "Plugin group updated" };
        self.chrome.show_transient_notice(text.to_string(), semio_framework::Severity::Info, Some("plugin-group"));
    }

    #[cfg(target_arch = "wasm32")]
    fn browser_group_members(&self, tag: &str, admission: Option<&str>) -> Result<Vec<String>, String> {
        let mut ids: Vec<_> = if let Some(admission) = admission {
            let snapshot = self.plugins.browser_hub_snapshot.as_ref().ok_or("Hub discovery snapshot is unavailable")?;
            if snapshot.admission_id != admission { return Err("Hub discovery snapshot was withdrawn".into()); }
            snapshot.plugins.iter().filter(|row| row.tags.iter().any(|value| value == tag)).map(|row| row.plugin_id.clone()).collect()
        } else {
            self.plugins.plugin_group_metadata().into_iter().filter(|(_, metadata)| metadata.tags.iter().any(|value| value == tag)).map(|(id, _)| id).collect()
        };
        ids.sort_unstable();
        Ok(ids)
    }

    /// 🌐️ Applies a lifecycle operation to an exact browser catalogue group.
    #[cfg(target_arch = "wasm32")]
    pub(super) async fn framework_plugin_group(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        self.apply_browser_hub_scope_change();
        let tag = action.args.as_ref().and_then(|args| args.get("tag")).and_then(|value| value.as_str()).filter(|tag| !tag.is_empty()).ok_or("plugin group tag is required")?;
        let issued = action.args.as_ref().and_then(|args| args.get("hubAdmission")).and_then(|value| value.as_str()).map(ToOwned::to_owned);
        if self.plugins.plugin_operation_running() { return Err("a plugin lifecycle operation is already in progress".into()); }
        if action.action == "unloadPluginGroup" && issued.is_none()
            && (semio_renderer_wgpu_program_bridge::browser_extension_store_configured() || self.plugins.browser_store_groups.is_some()) {
            return self.begin_browser_group_retirement(tag);
        }
        let outcome = self.apply_browser_plugin_group(tag, &action.action, issued).await;
        if outcome.is_ok() && self.plugins.plugin_install.as_ref().is_some_and(|install| !install.is_running()) {
            self.plugins.plugin_install = None;
            self.settle.owe_refresh(UiDirtyScope::Full);
        }
        outcome
    }

    #[cfg(target_arch = "wasm32")]
    fn begin_browser_group_retirement(&mut self, tag: &str) -> Result<(), String> {
        use semio_renderer_wgpu_shell_plugins::{BrowserGroupRetirement, BrowserGroupRetirementStage, ShellPluginInstall, ShellPluginInstallPhase};
        if self.plugins.plugin_operation_running() { return Err("a plugin lifecycle operation is already in progress".into()); }
        self.plugins.preempt_browser_store_refresh();
        let cancel = semio_framework_async::CancelToken::root_now();
        let requested = cancel.clone();
        let answer = ShellDetached::spawn_waking(async move {
            let observation = match semio_framework_async::select2(requested.cancelled(), semio_renderer_wgpu_program_bridge::read_js_extension_store_groups()).await {
                semio_framework_async::Either::Left(()) => return Err("plugin group unload was cancelled".into()),
                semio_framework_async::Either::Right(answer) => answer?,
            };
            semio_renderer_wgpu_shell_plugins::parse_browser_store_groups(&observation)
        });
        let install = ShellPluginInstall::new(tag.to_string(), ShellPluginInstallPhase::Resolving, None, cancel.clone());
        self.plugins.browser_group_retirement = Some(BrowserGroupRetirement { tag: tag.to_string(), operation_id: install.operation_id(), cancel, stage: BrowserGroupRetirementStage::Store(answer) });
        self.plugins.plugin_install = Some(install);
        self.settle.owe_refresh(UiDirtyScope::Full);
        Ok(())
    }

    /// 🌐️ Starts scoped worker authorization outside the shell's frame input turn.
    #[cfg(target_arch = "wasm32")]
    fn begin_scoped_browser_group_retirement(&mut self, tag: &str, ordered: Vec<String>, absent: Vec<String>, admission: String) -> Result<(), String> {
        use semio_renderer_wgpu_shell_plugins::{BrowserGroupRetirement, BrowserGroupRetirementStage, ShellPluginInstall, ShellPluginInstallPhase};
        if self.plugins.plugin_operation_running() { return Err("a plugin lifecycle operation is already in progress".into()); }
        self.plugins.preempt_browser_store_refresh();
        let cancel = semio_framework_async::CancelToken::root_now();
        let requested = cancel.clone();
        let install = ShellPluginInstall::new(tag.to_string(), ShellPluginInstallPhase::Resolving, Some((0, ordered.len() + absent.len())), cancel.clone());
        let answer = ShellDetached::spawn_waking(async move {
            semio_renderer_wgpu_program_bridge::retire_js_plugin_group(&ordered, Some(&admission), &absent, Some(&requested)).await.map(|(retired, failure)| {
                let residents = retired.iter().filter(|id| ordered.contains(id)).count();
                (retired, failure, residents)
            })
        });
        self.plugins.browser_group_retirement = Some(BrowserGroupRetirement { tag: tag.to_string(), operation_id: install.operation_id(), cancel, stage: BrowserGroupRetirementStage::Scoped(answer) });
        self.plugins.plugin_install = Some(install);
        self.settle.owe_refresh(UiDirtyScope::Full);
        Ok(())
    }

    /// 📮️ Completes the current Store observation or projects the worker's committed scoped retirement.
    #[cfg(target_arch = "wasm32")]
    pub async fn poll_browser_group_retirement(&mut self) -> bool {
        use semio_framework_async::Either::{Left, Right};
        use semio_renderer_wgpu_shell_plugins::{BrowserGroupRetirementStage, ShellPluginInstallPhase};
        let Some(result) = self.plugins.browser_group_retirement.as_ref().and_then(|task| match &task.stage {
            BrowserGroupRetirementStage::Store(answer) => answer.take().map(Left),
            BrowserGroupRetirementStage::Scoped(answer) => answer.take().map(Right),
        }) else { return false; };
        let task = self.plugins.browser_group_retirement.take().expect("group retirement remains present");
        if !self.plugins.plugin_install.as_ref().is_some_and(|install| install.operation_id() == task.operation_id && matches!(install.phase, ShellPluginInstallPhase::Resolving)) { return true; }
        let (cancelled, outcome) = match result {
            Right(Ok((retired, failure, resident))) if !retired.is_empty() => {
                (false, self.project_browser_group_retirement(retired, resident, failure).await)
            }
            _ if task.cancel.is_cancelled_now() => (true, Ok(())),
            Left(Ok(groups)) => (false, async {
                self.plugins.accept_browser_store_groups(groups)?;
                self.apply_browser_plugin_group(&task.tag, "unloadPluginGroup", None).await
            }.await),
            Right(Ok((_, failure, _))) => (false, failure.map_or(Ok(()), Err)),
            Left(Err(error)) | Right(Err(error)) => (false, Err(error)),
        };
        match (cancelled, outcome) {
            (false, Ok(())) => self.plugins.plugin_install = None,
            (cancelled, outcome) => {
                if let Some(install) = self.plugins.plugin_install.as_mut() {
                    install.progress = None;
                    install.phase = if cancelled { ShellPluginInstallPhase::Cancelled } else { ShellPluginInstallPhase::Failed(outcome.expect_err("retirement failed")) };
                }
            }
        }
        self.settle.owe_refresh(UiDirtyScope::Full);
        true
    }

    #[cfg(target_arch = "wasm32")]
    async fn apply_browser_plugin_group(&mut self, tag: &str, action: &str, issued: Option<String>) -> Result<(), String> {
        let groups = self.plugins.plugin_group_metadata();
        let mut ids = self.browser_group_members(tag, issued.as_deref())?;
        let group_members = ids.clone();
        if ids.is_empty() { return Err(format!("no plugins have tag {tag}")); }
        let destructive = action == "unloadPluginGroup";
        let reloading = action == "reloadPluginGroup";
        let staged_load = !destructive && !reloading && (issued.is_some() || semio_renderer_wgpu_program_bridge::can_reload_js_plugin_group());
        if staged_load {
            ids.retain(|id| self.plugins.plugins.iter().any(|entry| &entry.plugin_id == id) == destructive);
            if ids.is_empty() { return Ok(()); }
        }
        if reloading || staged_load {
            let graph: Vec<(String, Vec<String>)> = if issued.is_some() {
                self.plugins.browser_hub_snapshot.iter().flat_map(|snapshot| &snapshot.plugins).map(|row| (row.plugin_id.clone(), row.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect())).collect()
            } else {
                groups.iter().map(|(id, metadata)| (id.clone(), metadata.dependencies.clone())).collect()
            };
            let selected: std::collections::BTreeSet<_> = ids.iter().cloned().collect();
            let installed: std::collections::BTreeSet<_> = self.plugins.plugins.iter().map(|entry| entry.plugin_id.clone()).collect();
            let suppressed: std::collections::BTreeSet<_> = if issued.is_some() { std::collections::BTreeSet::new() } else { graph.iter().flat_map(|(id, dependencies)| std::iter::once(id).chain(dependencies.iter())).filter(|id| !selected.contains(*id) && semio_renderer_wgpu_program_bridge::js_plugin_suppressed(id)).cloned().collect() };
            let blocked = semio_renderer_wgpu_shell_plugins::suppressed_dependency_owners(&selected, &installed, &suppressed, &graph);
            ids.retain(|id| !blocked.contains(id));
            self.report_retained_group_plugins(&blocked.into_iter().collect::<Vec<_>>());
            if ids.is_empty() { return Ok(()); }
        }
        if reloading {
            let graph = if issued.is_some() {
                self.plugins.browser_hub_snapshot.iter().flat_map(|snapshot| &snapshot.plugins).map(|row| (
                    row.plugin_id.clone(),
                    row.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect(),
                )).collect()
            } else {
                semio_renderer_wgpu_program_bridge::plugin_catalog_v1().plugins.iter().map(|entry| (
                    entry.plugin_id.clone(), entry.depends_on.clone(),
                )).collect()
            };
            ids = self.plan_group_reload(&ids, graph);
            if ids.is_empty() { return Ok(()); }
        }
        if reloading || staged_load {
            return self.reload_browser_plugins(tag, &ids, issued, true, Some(group_members)).await;
        }
        let mut absent = Vec::new();
        if destructive {
            let catalog: Vec<_> = if issued.is_some() { self.plugins.browser_hub_snapshot.iter().flat_map(|snapshot| &snapshot.plugins).map(|row| (row.plugin_id.clone(), row.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect())).collect() } else { groups.iter().map(|(id, metadata)| (id.clone(), metadata.dependencies.clone())).collect() };
            ids = self.plan_group_unload(&ids, &catalog)?;
            self.preflight_plugin_retirement(&ids)?;
            ids.retain(|id| {
                if self.plugins.plugins.iter().any(|entry| &entry.plugin_id == id) { return true; }
                if issued.is_some() || !semio_renderer_wgpu_program_bridge::js_plugin_suppressed(id) { absent.push(id.clone()); }
                false
            });
        }
        let graph: Vec<_> = if issued.is_some() {
            self.plugins.browser_hub_snapshot.iter().flat_map(|snapshot| &snapshot.plugins).map(|row| (row.plugin_id.clone(), row.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).filter(|dep| !destructive || ids.binary_search(dep).is_ok()).collect())).collect()
        } else {
            groups.into_iter().map(|(id, metadata)| {
                let mut deps = metadata.dependencies;
                if destructive { deps.retain(|dep| ids.binary_search(dep).is_ok()); }
                (id, deps)
            }).collect()
        };
        let mut ordered = order_plugin_group(&ids, &graph)?;
        if destructive {
            ordered.reverse();
            if ordered.is_empty() && absent.is_empty() { return Ok(()); }
            if let Some(admission) = issued {
                return self.begin_scoped_browser_group_retirement(tag, ordered, absent, admission);
            }
            self.plugins.preempt_browser_store_refresh();
            let (retired, failure) = semio_renderer_wgpu_program_bridge::retire_js_plugin_group(&ordered, None, &absent, None).await?;
            return self.project_browser_group_retirement(retired, ordered.len(), failure).await;
        }
        self.plugins.preempt_browser_store_refresh();
        let mut changed = false;
        let operation = async {
            for id in ordered {
                if self.plugins.plugins.iter().any(|entry| entry.plugin_id == id) { continue; }
                self.plugins.install_plugin(&id).await?;
                changed = true;
                self.settle.owe_refresh(UiDirtyScope::Full);
                self.note_shell_setting_command("os.installPlugin", Some(&id)).await?;
            }
            Ok(())
        }.await;
        if changed {
            let projected = self.as_window_actions().push_contributions().await;
            let result = operation.and(projected);
            if result.is_ok() { self.report_plugin_group_updated(); }
            result
        } else {
            operation
        }
    }

    /// 📋️ Reflects the worker's committed retirement, including accepted dormant suppression.
    #[cfg(target_arch = "wasm32")]
    async fn project_browser_group_retirement(&mut self, retired: Vec<String>, resident: usize, failure: Option<String>) -> Result<(), String> {
        for id in retired.iter().take(resident) {
            self.docs.uninstall_plugin(id, &mut self.plugins, &mut self.directory);
        }
        if retired.is_empty() { return failure.map_or(Ok(()), Err); }
        self.settle.owe_refresh(UiDirtyScope::Full);
        let mut recorded = Ok(());
        for id in &retired {
            recorded = recorded.and(self.note_shell_setting_command("os.uninstallPlugin", Some(id)).await);
        }
        let projected = self.as_window_actions().push_contributions().await;
        let result = failure.map_or(Ok(()), Err).and(recorded).and(projected);
        if result.is_ok() { self.report_plugin_group_updated(); }
        result
    }

    /// 🧹️ Drops candidates and rows tied to the mount's previous Hub discovery scope.
    #[cfg(target_arch = "wasm32")]
    fn apply_browser_hub_scope_change(&mut self) -> bool {
        if !semio_renderer_wgpu_shell_window_actions::take_host_hub_plugin_scope_change() { return false; }
        self.plugins.browser_hub_snapshot = None;
        if let Some(task) = self.plugins.browser_group_retirement.as_ref().filter(|task| matches!(&task.stage, semio_renderer_wgpu_shell_plugins::BrowserGroupRetirementStage::Scoped(_))) {
            task.cancel.cancel_now();
        }
        let mut interrupted = self.plugins.browser_hub_refresh.take().is_some();
        if self.plugins.browser_reload.as_ref().is_some_and(|task| task.hub_scoped) {
            self.plugins.browser_reload.take();
            interrupted = true;
        }
        if interrupted { self.plugins.plugin_install = None; }
        self.settle.owe_refresh(UiDirtyScope::Full);
        true
    }

    /// 📇️ Refreshes the separately authorised Hub marketplace snapshot.
    #[cfg(target_arch = "wasm32")]
    pub(super) fn refresh_browser_hub_plugins(&mut self) -> Result<(), String> {
        use semio_renderer_wgpu_shell_plugins::{BrowserHubRefresh, ShellPluginInstall, ShellPluginInstallPhase};
        self.apply_browser_hub_scope_change();
        if !semio_renderer_wgpu_program_bridge::can_discover_js_hub_plugins() { return Err("Hub discovery is unavailable".into()); }
        if self.plugins.plugin_install.as_ref().is_some_and(|install| matches!(install.phase, ShellPluginInstallPhase::Failed(_) | ShellPluginInstallPhase::Cancelled)) { self.plugins.plugin_install = None; }
        if self.plugins.plugin_install.is_some() { return Err("a plugin lifecycle operation is already in progress".into()); }
        self.plugins.browser_hub_snapshot = None;
        let cancel = semio_framework_async::CancelToken::root_now();
        let requested = cancel.clone();
        let answer = ShellDetached::spawn_waking(async move {
            if requested.is_cancelled_now() { return Err("Hub discovery was cancelled".to_string()); }
            let snapshot = semio_renderer_wgpu_program_bridge::discover_js_hub_plugins("hub discovery").await?;
            if requested.is_cancelled_now() { return Err("Hub discovery was cancelled".to_string()); }
            Ok(snapshot)
        });
        self.plugins.plugin_install = Some(ShellPluginInstall::new(semio_renderer_wgpu_shell_plugins::HUB_DISCOVERY_INSTALL_TARGET.into(), ShellPluginInstallPhase::Resolving, None, cancel.clone()));
        self.plugins.browser_hub_refresh = Some(BrowserHubRefresh { cancel, answer });
        self.settle.owe_refresh(UiDirtyScope::Full);
        Ok(())
    }

    /// 📬️ Publishes a completed Hub snapshot on a fresh shell turn.
    #[cfg(target_arch = "wasm32")]
    pub fn poll_browser_hub_plugins(&mut self) -> bool {
        use semio_renderer_wgpu_shell_plugins::ShellPluginInstallPhase;
        if self.apply_browser_hub_scope_change() { return true; }
        let Some(task) = self.plugins.browser_hub_refresh.as_ref() else { return false; };
        let Some(result) = task.answer.take() else { return false; };
        let cancelled = task.cancel.is_cancelled_now();
        self.plugins.browser_hub_refresh.take();
        match result {
            Ok(snapshot) if !cancelled => { self.plugins.browser_hub_snapshot = Some(snapshot); self.plugins.plugin_install = None; }
            outcome => { if let Some(install) = self.plugins.plugin_install.as_mut() { install.phase = if cancelled { ShellPluginInstallPhase::Cancelled } else { ShellPluginInstallPhase::Failed(outcome.err().unwrap_or_else(|| "Hub discovery was cancelled".into())) }; } }
        }
        self.settle.owe_refresh(UiDirtyScope::Full);
        true
    }

    /// 🔁️ Admits every browser replacement and its exact prerequisite versions before group publication.
    #[cfg(target_arch = "wasm32")]
    async fn reload_browser_plugins(&mut self, operation: &str, selected: &[String], issued: Option<String>, group: bool, group_members: Option<Vec<String>>) -> Result<(), String> {
        use semio_renderer_wgpu_shell_plugins::{ShellPluginInstall, ShellPluginInstallPhase};

        self.apply_browser_hub_scope_change();
        if issued.as_ref().is_some_and(|admission| self.plugins.browser_hub_snapshot.as_ref().is_none_or(|snapshot| &snapshot.admission_id != admission)) {
            return Err("Hub discovery snapshot was withdrawn".into());
        }
        if !semio_renderer_wgpu_program_bridge::can_reload_js_plugin_group() { return Err("browser group reload is unavailable".into()); }
        if self.plugins.plugin_operation_running() { return Err("a plugin lifecycle operation is already in progress".into()); }
        let installed: std::collections::BTreeSet<_> = self.plugins.plugins.iter().map(|entry| entry.plugin_id.clone()).collect();
        self.preflight_plugin_retirement(&selected.iter().filter(|id| installed.contains(*id)).cloned().collect::<Vec<_>>())?;
        self.plugins.preempt_browser_store_refresh();
        let scoped = issued.is_some() || selected.iter().any(|id| !self.plugins.plugin_group_metadata().contains_key(id));
        let resident: Vec<_> = installed.iter().cloned().collect();
        let cancel = semio_framework_async::CancelToken::root_now();
        let requested = selected.to_vec();
        let operation = operation.to_string();
        let task_operation = operation.clone();
        let task_selected = requested.clone();
        let hub_admission = issued.clone();
        let worker_cancel = cancel.clone();
        let answer = ShellDetached::spawn_waking(async move {
            if worker_cancel.is_cancelled_now() { return Err("plugin group reload was cancelled".to_string()); }
            let prepared = if group { semio_renderer_wgpu_program_bridge::prepare_js_plugin_group(&task_operation, &task_selected, &resident, scoped, issued.as_deref()).await }
            else if scoped { semio_renderer_wgpu_program_bridge::prepare_js_scoped_plugin_reload(&task_operation, &task_selected, &resident, issued.as_deref()).await }
            else { semio_renderer_wgpu_program_bridge::prepare_js_plugin_reload(&task_operation, &task_selected, &resident).await }?;
            Ok((prepared, None))
        });
        self.plugins.plugin_install = Some(ShellPluginInstall::new(operation.clone(), ShellPluginInstallPhase::Loading, Some((0, requested.len())), cancel.clone()));
        let store_group_snapshot = if group { self.plugins.browser_store_groups.clone() } else { None };
        self.plugins.browser_reload = Some(semio_renderer_wgpu_shell_plugins::BrowserPluginReload { operation, group, group_members, store_group_snapshot, selected: requested, residents: self.plugins.plugins.clone(), granting_order: None, hub_scoped: scoped, hub_admission, cancel, answer });
        self.settle.owe_refresh(UiDirtyScope::Full);
        Ok(())
    }

    /// 📬️ Admits a prepared browser generation under a fresh interaction checkout.
    #[cfg(target_arch = "wasm32")]
    pub async fn poll_browser_plugin_reload(&mut self) -> bool {
        use semio_renderer_wgpu_shell_plugins::ShellPluginInstallPhase;
        let Some(task) = self.plugins.browser_reload.as_ref() else { return false; };
        let Some(result) = task.answer.take() else {
            let Some(progress) = semio_renderer_wgpu_program_bridge::js_plugin_reload_progress(&task.operation) else { return false; };
            let Some(install) = self.plugins.plugin_install.as_mut().filter(|install| install.plugin_id == task.operation) else { return false; };
            if install.progress == Some(progress) { return false; }
            install.progress = Some(progress);
            self.settle.owe_refresh(UiDirtyScope::Full);
            return true;
        };
        let selected = task.selected.clone();
        let residents = task.residents.clone();
        let cancel = task.cancel.clone();
        let granting_order = task.granting_order.clone();
        let group = task.group;
        let store_group_snapshot = task.store_group_snapshot.clone();
        let hub_admission = task.hub_admission.clone();
        let operation = task.operation.clone();
        let group_members = task.group_members.clone();
        let observe_store_group = group_members.is_some() && !task.hub_scoped
            && (semio_renderer_wgpu_program_bridge::browser_extension_store_configured()
                || store_group_snapshot.is_some() || self.plugins.browser_store_groups.is_some());
        let installed: std::collections::BTreeSet<_> = self.plugins.plugins.iter().map(|entry| entry.plugin_id.clone()).collect();
        let validated = (|| {
            if cancel.is_cancelled_now() { return Err("plugin group reload was cancelled".to_string()); }
            if let Some(members) = &group_members {
                if self.browser_group_members(&operation, hub_admission.as_deref())? != members.clone() { return Err("browser plugin group changed during reload".into()); }
            } else if hub_admission.as_ref().is_some_and(|admission| self.plugins.browser_hub_snapshot.as_ref().is_none_or(|snapshot| &snapshot.admission_id != admission)) {
                return Err("Hub discovery snapshot was withdrawn".into());
            }
            let (prepared, store_roster) = result?;
            if cancel.is_cancelled_now() { return Err("plugin group reload was cancelled".into()); }
            let staged: std::collections::BTreeSet<_> = prepared.entries().iter().map(|entry| entry.plugin_id.clone()).collect();
            if group {
                let requested: std::collections::BTreeSet<_> = selected.iter().cloned().chain(staged.iter().cloned()).collect();
                let mut blocked = self.reload_blocked_owners(&requested);
                blocked.extend(prepared.failures().iter().map(|(id, _)| id.clone()));
                blocked.extend(staged.iter().filter(|id| !selected.contains(id) && semio_renderer_wgpu_program_bridge::js_plugin_suppressed(id)).cloned());
                blocked.extend(self.plugins.extensions.iter().filter(|extension| !extension.enabled && staged.contains(&extension.record.extension_id) && prepared.is_store_entry(&extension.record.extension_id)).map(|extension| extension.record.extension_id.clone()));
                let active: Vec<_> = self.plugins.plugins.iter().map(|entry| &entry.manifest).collect();
                let candidates: Vec<_> = prepared.entries().iter().map(|entry| &entry.manifest).collect();
                let (ids, affected, retained) = plan_browser_group_publication(&selected, &active, &candidates, blocked)?;
                if ids.is_empty() {
                    let error = prepared.failures().first().map(|(id, error)| format!("{id}: {error}"));
                    return Err(error.unwrap_or_else(|| "no browser plugin branch is available".into()));
                }
                if granting_order.as_ref().is_some_and(|order| order != &ids) { return Err("browser plugin admission changed while obtaining its grant".into()); }
                self.preflight_plugin_retirement(&ids.iter().filter(|id| installed.contains(*id)).cloned().collect::<Vec<_>>())?;
                if !affected_residents_match(&residents, &self.plugins.plugins, &affected, |entry| &entry.plugin_id, |old, current| old.same_browser_identity(current) && old.manifest == current.manifest && old.package_id == current.package_id && old.component_sha256 == current.component_sha256) { return Err("browser plugin residents changed during reload".into()); }
                let contains_store = prepared.contains_store(&ids);
                let store_roster = if granting_order.is_some() && (contains_store || observe_store_group) {
                    use semio_renderer_wgpu_shell_plugins::parse_browser_store_groups;
                    let snapshot = parse_browser_store_groups(store_roster.as_deref().ok_or("browser Store admission has no group catalogue")?)?;
                    self.plugins.accept_browser_store_groups(snapshot.clone())?;
                    if let Some(members) = &group_members {
                        if self.browser_group_members(&operation, None)? != *members { return Err("browser plugin group changed during reload".into()); }
                    }
                    if contains_store && store_group_snapshot.as_ref().is_some_and(|captured| captured != &snapshot) {
                        return Err("extension Store group catalogue changed during reload".into());
                    }
                    for entry in prepared.entries().iter().filter(|entry| ids.contains(&entry.plugin_id) && prepared.is_store_entry(&entry.plugin_id)) {
                        if !snapshot.matches_store_group_candidate(entry) {
                            return Err(format!("extension Store group metadata changed for {}", entry.plugin_id));
                        }
                        if group_members.is_some() && selected.contains(&entry.plugin_id) && !entry.manifest.tags.contains(&operation) {
                            return Err(format!("extension {} left the plugin group during reload", entry.plugin_id));
                        }
                    }
                    Some(snapshot.base_roster_json()?)
                } else { store_roster };
                return Ok((prepared, ids, retained, store_roster));
            }
            self.preflight_plugin_retirement(&selected.iter().filter(|id| installed.contains(*id)).cloned().collect::<Vec<_>>())?;
            let planned: std::collections::BTreeMap<_, _> = self.plugins.plugins.iter().chain(prepared.entries()).map(|entry| (entry.plugin_id.as_str(), entry)).collect();
            let graph: Vec<_> = planned.values().map(|entry| (entry.plugin_id.clone(), entry.manifest.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect())).collect();
            let closure = validate_browser_reload_closure(&selected, &installed, &staged, &graph)?;
            let affected = selected.iter().chain(&closure).cloned().collect();
            if !affected_residents_match(&residents, &self.plugins.plugins, &affected, |entry| &entry.plugin_id, |old, current| old.same_browser_identity(current) && old.manifest == current.manifest && old.package_id == current.package_id && old.component_sha256 == current.component_sha256) { return Err("browser plugin residents changed during reload".into()); }
            let manifests: Vec<_> = planned.values().map(|entry| entry.manifest.clone()).collect();
            drop(planned);
            semio_framework::manifest::resolve_load_order(&manifests).map_err(|error| format!("plugin dependency graph: {error:?}"))?;
            if cancel.is_cancelled_now() { return Err("plugin group reload was cancelled".into()); }
            let ids: Vec<_> = closure.into_iter().filter(|id| staged.contains(id)).collect();
            Ok((prepared, ids, Vec::new(), store_roster))
        })();
        let (prepared, ids, retained, store_roster) = match validated {
            Ok(value) => value,
            Err(error) => {
                let cancelled = cancel.is_cancelled_now();
                if browser_reload_invalidates_snapshot(cancelled) && hub_admission.as_ref().is_some_and(|admission| self.plugins.browser_hub_snapshot.as_ref().is_some_and(|snapshot| &snapshot.admission_id == admission)) { self.plugins.browser_hub_snapshot = None; }
                self.plugins.browser_reload.take();
                if let Some(install) = self.plugins.plugin_install.as_mut() { install.phase = if cancelled { ShellPluginInstallPhase::Cancelled } else { ShellPluginInstallPhase::Failed(error) }; }
                self.settle.owe_refresh(UiDirtyScope::Full);
                return true;
            }
        };
        if (prepared.is_scoped() || prepared.contains_store(&ids) || observe_store_group) && granting_order.is_none() {
            let grant_cancel = cancel.clone();
            let grant_order = ids.clone();
            let answer = ShellDetached::spawn_waking(async move {
                if grant_cancel.is_cancelled_now() { return Err("plugin group reload was cancelled".to_string()); }
                let roster = if prepared.is_scoped() {
                    prepared.grant(&grant_order).await?;
                    None
                } else if group {
                    let projection = match semio_framework_async::select2(grant_cancel.cancelled(), semio_renderer_wgpu_program_bridge::read_js_extension_store_groups()).await {
                        semio_framework_async::Either::Left(()) => return Err("plugin group reload was cancelled".to_string()),
                        semio_framework_async::Either::Right(answer) => answer?,
                    };
                    Some(projection)
                } else {
                    let roster = match semio_framework_async::select2(grant_cancel.cancelled(), semio_renderer_wgpu_program_bridge::read_js_extension_store_roster()).await {
                        semio_framework_async::Either::Left(()) => return Err("plugin group reload was cancelled".to_string()),
                        semio_framework_async::Either::Right(answer) => answer?,
                    };
                    if grant_cancel.is_cancelled_now() { return Err("plugin group reload was cancelled".to_string()); }
                    if !semio_renderer_wgpu_shell_plugins::PluginState::sync_browser_extension_authority(&roster)? {
                        return Err("extension Store roster was superseded during reload".into());
                    }
                    Some(roster)
                };
                if grant_cancel.is_cancelled_now() { return Err("plugin group reload was cancelled".to_string()); }
                Ok((prepared, roster))
            });
            let task = self.plugins.browser_reload.as_mut().expect("reload task remains present");
            task.granting_order = Some(ids);
            task.answer = answer;
            self.settle.owe_refresh(UiDirtyScope::Full);
            return true;
        }
        let replacement = (|| -> Result<_, String> {
            let store_entries: Vec<_> = prepared.entries().iter().filter(|entry| ids.contains(&entry.plugin_id) && prepared.is_store_entry(&entry.plugin_id)).cloned().collect();
            let projection = if store_entries.is_empty() { None } else {
                let roster = store_roster.as_deref().ok_or("browser Store admission has no retained roster")?;
                Some(self.plugins.plan_browser_group_store_projection(&store_entries, roster)?)
            };
            Ok((prepared.commit(&ids)?, projection))
        })();
        let cancelled = cancel.is_cancelled_now();
        self.plugins.browser_reload.take();
        let (entries, projection) = match replacement {
            Ok(entries) => entries,
            Err(error) => {
                if browser_reload_invalidates_snapshot(cancelled) && hub_admission.as_ref().is_some_and(|admission| self.plugins.browser_hub_snapshot.as_ref().is_some_and(|snapshot| &snapshot.admission_id == admission)) { self.plugins.browser_hub_snapshot = None; }
                if let Some(install) = self.plugins.plugin_install.as_mut() { install.phase = if cancelled { ShellPluginInstallPhase::Cancelled } else { ShellPluginInstallPhase::Failed(error) }; }
                self.settle.owe_refresh(UiDirtyScope::Full);
                return true;
            }
        };
        self.plugins.plugin_install = None;
        if let Some(projection) = projection {
            self.plugins.apply_browser_group_store_projection(projection, self.prefs.active_terminology(), self.prefs.active_locale());
        }
        for entry in &entries {
            self.plugins.retained_plugin_groups.insert(entry.plugin_id.clone(), semio_renderer_wgpu_shell_plugins::PluginGroupMetadata::from_manifest(&entry.manifest));
        }
        self.plugins.plugins.retain(|entry| !ids.contains(&entry.plugin_id));
        let enabled_entries: Vec<_> = entries.into_iter().filter(|entry| self.plugins.extensions.iter().all(|extension| extension.record.extension_id != entry.plugin_id || extension.enabled)).collect();
        self.plugins.plugins.extend(enabled_entries);
        self.settle.owe_refresh(UiDirtyScope::Full);
        let recorded = async {
            for id in &ids {
                let command = if installed.contains(id) { "os.reloadPlugin" } else { "os.installPlugin" };
                self.note_shell_setting_command(command, Some(id)).await?;
            }
            Ok(())
        }.await;
        let projected = self.as_window_actions().push_contributions().await;
        match recorded.and(projected) {
            Err(error) => self.chrome.show_transient_notice(error, semio_framework::Severity::Error, Some("shell.plugin-reload.failed")),
            Ok(()) => if group {
                if retained.is_empty() { self.report_plugin_group_updated(); }
                else {
                    let message = if self.prefs.locale_id == "de" { format!("Plugin-Gruppe teilweise aktualisiert. Übersprungen: {}", retained.join(", ")) } else { format!("Plugin group partially updated. Skipped: {}", retained.join(", ")) };
                    self.chrome.show_transient_notice(message, semio_framework::Severity::Warning, Some("shell.plugin-group.partial"));
                }
            },
        }
        true
    }

    /// 🚧️ Identifies current owners and unchanged dependents which prevent retirement.
    fn reload_blocked_owners(&self, selected: &std::collections::BTreeSet<String>) -> std::collections::BTreeSet<String> {
        let mut blocked: std::collections::BTreeSet<_> = self.plugins.plugins.iter().filter(|entry| !selected.contains(&entry.plugin_id)).map(|entry| entry.plugin_id.clone()).collect();
        blocked.extend(self.docs.session.iter().chain(self.docs.spawned_session.iter()).map(|session| session.plugin_id.clone()));
        #[cfg(not(target_arch = "wasm32"))]
        blocked.extend(self.plugins.pending_extension_invocations.iter().map(|invocation| invocation.extension_id.clone()));
        #[cfg(not(target_arch = "wasm32"))]
        blocked.extend(self.plugins.draining_native_extension_invocations.iter().cloned());
        if let Some(opening) = self.opening.document_opening.as_ref().filter(|opening| opening.running()) { blocked.insert(opening.plugin_id.clone()); }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(actors) = self.opening.runtime_actors.as_ref() { blocked.extend(actors.iter().filter(|actor| actor.resident).map(|actor| actor.plugin_id.clone())); }
        if !self.opening.import_transfers.is_empty() { blocked.extend(selected.iter().cloned()); }
        blocked
    }

    /// 🗂️ Reads the accepted leased catalogue, or the boot catalogue without a live broker.
    #[cfg(not(target_arch = "wasm32"))]
    async fn native_plugin_catalog(&self) -> Result<Vec<ProgramBridgeEntry>, String> {
        if semio_renderer_wgpu_host_base::native_generation_channel::enabled() {
            if !semio_renderer_wgpu_host_base::native_generation_channel::healthy() { return Err("native generation authority is unavailable".into()); }
            return self.plugins.native_catalog.clone().ok_or_else(|| "native generation catalogue is not ready".to_string());
        }
        let root = self.plugins.plugin_modules_root.as_ref().ok_or("plugin modules root is unavailable")?;
        semio_renderer_wgpu_program_bridge::load_wasm_plugins(&self.plugins.plugin_filter, root).await
    }

    /// 👁️ Replaces changed local resident plugins after the same admission used by an explicit reload.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn reload_changed_native_plugins(&mut self, entries: Vec<ProgramBridgeEntry>) -> Result<(), String> {
        self.reload_changed_native_plugins_with_cancel(entries, None).await
    }

    #[cfg(not(target_arch = "wasm32"))]
    async fn reload_changed_native_plugins_with_cancel(&mut self, entries: Vec<ProgramBridgeEntry>, cancel: Option<semio_framework_async::CancelToken>) -> Result<(), String> {
        if entries.iter().any(|entry| entry.component_sha256.is_none()) { return Err("native catalogue contains an unpinned component".into()); }
        if entries.iter().any(|entry| self.plugins.extensions.iter().any(|extension| extension.record.extension_id == entry.plugin_id)) { return Err("native catalogue conflicts with an installed extension".into()); }
        let continuing = cancel.is_some() && self.plugins.plugin_install.as_ref().is_some_and(|install| matches!(install.phase, semio_renderer_wgpu_shell_plugins::ShellPluginInstallPhase::Resolving) && install.plugin_id == semio_renderer_wgpu_shell_plugins::NATIVE_GENERATION_INSTALL_TARGET);
        if self.plugins.native_reload.is_some() || (self.plugins.plugin_install.is_some() && !continuing) { self.plugins.pending_native_reload = Some(entries); self.plugins.native_deferred_gate = None; return Ok(()); }
        let mut known = self.plugins.native_known_plugins.clone();
        known.retain(|id| !self.plugins.extensions.iter().any(|extension| &extension.record.extension_id == id));
        let root = self.plugins.plugin_modules_root.as_deref();
        let local = |entry: &&ProgramBridgeEntry| entry.has_native_generation_lease() || root.is_some_and(|root| entry.wasm_artifact_path().is_some_and(|path| path.starts_with(root)));
        let resident: std::collections::BTreeMap<_, _> = self.plugins.plugins.iter().filter(local).map(|entry| Ok((entry.plugin_id.clone(), native_roster_projection(entry)?))).collect::<Result<_, String>>()?;
        known.extend(resident.keys().cloned());
        let catalog: std::collections::BTreeMap<_, _> = entries.iter().map(|entry| Ok((entry.plugin_id.clone(), native_roster_projection(entry)?))).collect::<Result<_, String>>()?;
        let plan = plan_native_roster(&resident, &known, &catalog, &self.plugins.suppressed_native_plugins);
        let removed: std::collections::BTreeSet<_> = plan.removals.iter().cloned().collect();
        let mut ids = plan.replacements; ids.extend(plan.removals); ids.extend(plan.insertions); ids.sort(); ids.dedup();
        use semio_renderer_wgpu_shell_plugins::suppressed_dependency_owners;
        let selected: std::collections::BTreeSet<_> = ids.iter().cloned().collect();
        let protected = self.reload_blocked_owners(&selected);
        let suppressed = &self.plugins.suppressed_native_plugins;
        let mut blocked = protected.clone();
        if !suppressed.is_empty() && !selected.is_empty() {
            let installed = self.plugins.plugins.iter().map(|entry| entry.plugin_id.clone()).collect();
            let mut planned: std::collections::BTreeMap<_, _> = entries.iter().map(|entry| (&entry.plugin_id, entry)).collect();
            for entry in self.plugins.plugins.iter().filter(|entry| !selected.contains(&entry.plugin_id)) {
                planned.insert(&entry.plugin_id, entry);
            }
            let dependencies: Vec<_> = planned.values().map(|entry| (entry.plugin_id.clone(), entry.manifest.dependencies.iter().map(|edge| edge.plugin_id.clone()).collect())).collect();
            let activating = selected.difference(&removed).cloned().collect();
            blocked.extend(suppressed_dependency_owners(&activating, &installed, suppressed, &dependencies));
        }
        let mut edges = std::collections::BTreeMap::<String, std::collections::BTreeSet<String>>::new();
        for entry in self.plugins.plugins.iter().chain(entries.iter()) {
            edges.entry(entry.plugin_id.clone()).or_default().extend(entry.manifest.dependencies.iter().map(|dependency| dependency.plugin_id.clone()));
        }
        let graph: Vec<_> = edges.into_iter().map(|(id, dependencies)| (id, dependencies.into_iter().collect())).collect();
        let (safe, deferred) = semio_renderer_wgpu_shell_plugins::partition_plugin_reload(&selected, &graph, &blocked);
        semio_renderer_wgpu_host_base::native_generation_channel::set_deferred_poll(!deferred.is_empty());
        if !deferred.is_empty() {
            self.plugins.pending_native_reload = Some(entries.clone());
            self.plugins.native_deferred_gate = Some(semio_renderer_wgpu_shell_plugins::NativeReloadGate { selected, blocked: protected, suppressed: suppressed.clone(), residents: self.plugins.plugins.clone() });
        }
        ids = safe.into_iter().collect();
        let removed = removed.into_iter().filter(|id| ids.binary_search(id).is_ok()).collect();
        let catalog_already_held = self.plugins.native_catalog.as_ref().is_some_and(|catalog| catalog.len() == entries.len() && catalog.iter().zip(&entries).all(|(old, current)| old.same_native_identity(current)));
        if ids.is_empty() && !deferred.is_empty() && catalog_already_held { return Ok(()); }
        if ids.is_empty() && !entries.iter().any(|entry| entry.has_native_generation_lease()) {
            let mut groups: std::collections::BTreeMap<_, _> = entries.iter().map(|entry| (entry.plugin_id.clone(), semio_renderer_wgpu_shell_plugins::PluginGroupMetadata::from_manifest(&entry.manifest))).collect();
            for extension in &self.plugins.extensions { if let Some(metadata) = self.plugins.retained_plugin_groups.get(&extension.record.extension_id) { groups.insert(extension.record.extension_id.clone(), metadata.clone()); } }
            self.plugins.retained_plugin_groups = groups;
            return Ok(());
        }
        self.apply_native_plugin_selection(NativePluginSelectionTarget::Named(semio_renderer_wgpu_shell_plugins::NATIVE_GENERATION_INSTALL_TARGET), ids, entries, false, true, removed, true, None, cancel).await
    }

    /// 🧩️ Applies one lifecycle operation to the native catalogue's exact tag group.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) async fn framework_plugin_group(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let tag = action.args.as_ref().and_then(|args| args.get("tag")).and_then(|value| value.as_str()).filter(|tag| !tag.is_empty()).ok_or("plugin group tag is required")?;
        let unloading = action.action == "unloadPluginGroup";
        let reloading = action.action == "reloadPluginGroup";
        if let Some(offer) = action.args.as_ref().and_then(|args| args.get("nativeHubOffer")) {
            let offer = offer.as_str().and_then(|value| value.parse::<u64>().ok()).ok_or("invalid Hub plugin group offer")?;
            return self.begin_native_hub_group(offer, tag, unloading, reloading);
        }
        let catalog = if semio_renderer_wgpu_host_base::native_generation_channel::enabled() { Some(self.native_plugin_catalog().await?) } else { None };
        self.begin_native_group_catalog(tag.to_string(), unloading, reloading, catalog, None)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) async fn begin_native_direct_extension(&mut self, record: semio_renderer_wgpu_program_bridge::NativeExtensionRecord) -> Result<(), String> {
        let catalog = if semio_renderer_wgpu_host_base::native_generation_channel::enabled() { Some(self.native_plugin_catalog().await?) } else { None };
        self.begin_native_group_catalog(record.extension_id.clone(), false, true, catalog, Some(record))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn begin_native_group_catalog(&mut self, tag: String, unloading: bool, reloading: bool, catalog: Option<Vec<ProgramBridgeEntry>>, direct: Option<semio_renderer_wgpu_program_bridge::NativeExtensionRecord>) -> Result<(), String> {
        use semio_renderer_wgpu_shell_plugins::{NativeGroupCatalogLoad, ShellPluginInstall, ShellPluginInstallPhase};
        if self.plugins.plugin_operation_running() { return Err("a plugin lifecycle operation is already in progress".into()); }
        let root = self.plugins.plugin_modules_root.clone().ok_or("plugin modules root is unavailable")?;
        let filter = self.plugins.plugin_filter.clone();
        let worker_root = root.clone(); let worker_filter = filter.clone();
        let residents = self.plugins.plugins.clone();
        let worker_residents = residents.clone();
        let worker_tag = tag.clone();
        let named = direct.is_some();
        let brokered = catalog.is_some();
        let cancel = semio_framework_async::CancelToken::root_now(); let worker_cancel = cancel.clone();
        let completed = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)); let worker_completed = completed.clone();
        let total = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)); let worker_total = total.clone();
        let answer = ShellDetached::spawn_waking(async move {
            let mut entries = match catalog {
                Some(entries) => entries,
                None => match semio_framework_async::select2(worker_cancel.cancelled(), semio_renderer_wgpu_program_bridge::load_wasm_plugins(&worker_filter, &worker_root)).await {
                    semio_framework_async::Either::Left(()) => return Err("plugin group load was cancelled".to_string()),
                    semio_framework_async::Either::Right(result) => result?,
                },
            };
            let store_root = semio_renderer_wgpu_program_bridge::native_extension_install_root(&worker_root);
            let pool = semio_renderer_wgpu_host_base::renderer_worker_pool();
            let records = loop {
                if worker_cancel.is_cancelled_now() { return Err("plugin group load was cancelled".into()); }
                if let Some(publication) = semio_renderer_wgpu_program_bridge::try_pin_current_native_extensions(&store_root, &[])? { break publication.current_records().to_vec(); }
                let deadline = pool.now_ms().saturating_add(50);
                semio_framework_async::race2(pool.timer().sleep_until(deadline), worker_cancel.cancelled()).await;
            };
            worker_total.store(records.len() + 1, std::sync::atomic::Ordering::Release);
            semio_renderer_wgpu_host_base::wake_host();
            let mut described = Vec::with_capacity(records.len());
            let mut failures = Vec::new();
            let mut ids: std::collections::BTreeSet<_> = entries.iter().map(|entry| entry.plugin_id.clone()).collect();
            for record in &records {
                if worker_cancel.is_cancelled_now() { return Err("plugin group load was cancelled".into()); }
                let result = if !ids.insert(record.extension_id.clone()) {
                    entries.retain(|entry| entry.plugin_id != record.extension_id);
                    Err(format!("extension conflicts with plugin catalogue: {}", record.extension_id))
                } else {
                    semio_renderer_wgpu_program_bridge::describe_native_extension(&store_root, record)
                };
                if worker_cancel.is_cancelled_now() { return Err("plugin group load was cancelled".into()); }
                match result {
                    Ok(candidate) => { entries.push(candidate.entry().clone()); described.push((record.extension_id.clone(), candidate)); }
                    Err(error) => failures.push((record.extension_id.clone(), error)),
                }
                worker_completed.fetch_add(1, std::sync::atomic::Ordering::Release);
                semio_renderer_wgpu_host_base::wake_host();
            }
            let catalog_entries = described.iter().map(|(_, candidate)| candidate.entry().clone()).collect();
            let mut prepared = Vec::new();
            if !unloading && !described.is_empty() {
                let selected = if named { vec![worker_tag] } else { native_group_members(&worker_tag, &entries, worker_residents.iter().map(native_group_tags).collect()) };
                let preflight = native_store_preflight_ids(&entries, &worker_residents, &selected, reloading);
                let count = described.iter().filter(|(id, _)| preflight.contains(id)).count();
                worker_total.store(records.len() + count + 1, std::sync::atomic::Ordering::Release);
                semio_renderer_wgpu_host_base::wake_host();
                for (id, candidate) in described {
                    if preflight.contains(&id) {
                        if worker_cancel.is_cancelled_now() { return Err("plugin group load was cancelled".into()); }
                        let result = match candidate.prepare() {
                            Ok(candidate) => candidate.entry().preflight_native_component(&worker_cancel).await.map(|()| candidate),
                            Err(error) => Err(error),
                        };
                        if worker_cancel.is_cancelled_now() { return Err("plugin group load was cancelled".into()); }
                        worker_completed.fetch_add(1, std::sync::atomic::Ordering::Release);
                        semio_renderer_wgpu_host_base::wake_host();
                        match result {
                            Ok(candidate) => prepared.push(candidate),
                            Err(error) => failures.push((id, error)),
                        }
                    }
                }
            }
            Ok((entries, semio_renderer_wgpu_shell_plugins::NativeStoreGroupCatalog { records, catalog_entries, prepared, failures }))
        });
        let install = ShellPluginInstall::new(tag.clone(), ShellPluginInstallPhase::Resolving, None, cancel.clone());
        let operation_id = install.operation_id();
        self.plugins.plugin_install = Some(install);
        self.plugins.native_group_catalog_load = Some(NativeGroupCatalogLoad { tag, unloading, reloading, direct, operation_id, root, filter, brokered, residents, cancel: Some(cancel), completed, total, observed: None, answer });
        self.settle.owe_refresh(UiDirtyScope::Full);
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    async fn poll_native_group_catalog(&mut self) -> bool {
        use semio_renderer_wgpu_shell_plugins::ShellPluginInstallPhase;
        let Some(task) = self.plugins.native_group_catalog_load.as_mut() else { return false; };
        let operation_current = self.plugins.plugin_install.as_ref().is_some_and(|install| install.operation_id() == task.operation_id && matches!(install.phase, ShellPluginInstallPhase::Resolving));
        let cancelled = task.cancel.as_ref().is_none_or(|cancel| cancel.is_cancelled_now());
        let total = task.total.load(std::sync::atomic::Ordering::Acquire);
        let completed = task.completed.load(std::sync::atomic::Ordering::Acquire);
        let progress = native_group_catalog_progress(total, completed, operation_current, cancelled);
        let changed = progress.is_some() && progress != task.observed;
        if changed {
            task.observed = progress;
            if let Some(install) = self.plugins.plugin_install.as_mut() { install.progress = progress; }
            self.settle.owe_refresh(UiDirtyScope::Full);
        }
        let Some(result) = task.answer.take() else { return changed; };
        let mut task = self.plugins.native_group_catalog_load.take().expect("group catalogue load remains present");
        let cancel = task.cancel.take().expect("group catalogue load retains cancellation");
        let operation_match = self.plugins.plugin_install.as_ref().is_some_and(|install| install.operation_id() == task.operation_id && matches!(install.phase, ShellPluginInstallPhase::Resolving));
        let residents_match = match &result {
            Ok((entries, _)) => {
                let before = if task.direct.is_some() { vec![task.tag.clone()] } else { native_selected_group_members(&task.tag, entries, task.residents.iter().map(native_group_tags).collect(), task.unloading) };
                let current = if task.direct.is_some() { before.clone() } else { native_selected_group_members(&task.tag, entries, self.plugins.plugins.iter().map(native_group_tags).collect(), task.unloading) };
                let mut affected: std::collections::BTreeSet<_> = before.iter().cloned().collect();
                if !task.unloading {
                    let (_, graph) = native_plugin_load_plan(entries, &task.residents, &before, task.reloading);
                    affected.extend(native_plugin_load_closure(&before, &graph));
                }
                before == current && affected_residents_match(&task.residents, &self.plugins.plugins, &affected, |entry| &entry.plugin_id, |old, current| old.same_native_identity(current) && native_catalog_entry_matches(old, current))
            }
            Err(_) => true,
        };
        let source_match = semio_renderer_wgpu_host_base::native_generation_channel::enabled() == task.brokered && (!task.brokered || semio_renderer_wgpu_host_base::native_generation_channel::healthy()) && self.plugins.plugin_filter == task.filter && self.plugins.plugin_modules_root.as_ref() == Some(&task.root);
        if !native_group_catalog_can_resume(cancel.is_cancelled_now(), residents_match, source_match, operation_match) {
            if operation_match {
                if let Some(install) = self.plugins.plugin_install.as_mut() { install.phase = if cancel.is_cancelled_now() { ShellPluginInstallPhase::Cancelled } else { ShellPluginInstallPhase::Failed("native plugin context changed during group selection".to_string()) }; install.progress = None; }
                self.settle.owe_refresh(UiDirtyScope::Full);
            }
            cancel.cancel_now();
            return true;
        }
        let outcome = match result {
            Ok((entries, store)) => {
                let publication = if store.failures.is_empty() { Ok(None) } else {
                    let root = semio_renderer_wgpu_program_bridge::native_extension_install_root(&task.root);
                    semio_renderer_wgpu_program_bridge::try_pin_current_native_extensions(&root, &[])
                        .and_then(|pin| pin.map(Some).ok_or_else(|| "native extension Store publication is busy".to_string()))
                };
                match publication {
                    Err(error) => Err(error),
                    Ok(publication) if publication.as_ref().is_some_and(|publication| !native_store_roster_matches(&store.records, publication.current_records())) => Err("native extension Store roster changed".into()),
                    Ok(publication) => {
                        for (id, error) in &store.failures {
                            debug_log(&format!("[TRACE] extension Store group candidate {id} deferred: {error}"));
                            if self.plugins.plugins.iter().any(|entry| &entry.plugin_id == id) { continue; }
                            if let Some(entry) = store.catalog_entries.iter().find(|entry| &entry.plugin_id == id) {
                                self.plugins.retained_plugin_groups.insert(id.clone(), semio_renderer_wgpu_shell_plugins::PluginGroupMetadata::from_manifest(&entry.manifest));
                            } else {
                                self.plugins.retained_plugin_groups.remove(id);
                            }
                        }
                        drop(publication);
                        if task.direct.is_none() && !store.failures.is_empty() {
                            let ids = store.failures.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>().join(", ");
                            let message = if self.prefs.locale_id == "de" { "Erweiterungen konnten nicht geprüft werden" } else { "Extensions could not be verified" };
                            self.chrome.show_transient_notice(format!("{message} ({ids})"), semio_framework::Severity::Warning, Some("shell.plugin-group.store-failures"));
                            self.settle.owe_refresh(UiDirtyScope::Full);
                        }
                        if let Some(record) = &task.direct {
                            if let Some((_, error)) = store.failures.iter().find(|(id, _)| id == &record.extension_id) { Err(format!("extension {}: {error}", record.extension_id)) }
                            else if !store.prepared.iter().any(|candidate| candidate.record() == record) { Err("installed extension generation changed during admission".into()) }
                            else { self.apply_native_plugin_selection(NativePluginSelectionTarget::Named(&task.tag), vec![task.tag.clone()], entries, false, true, Default::default(), false, Some(store), Some(cancel.clone())).await }
                        } else { self.apply_native_plugin_group(&task.tag, task.unloading, task.reloading, entries, Some(store), Some(cancel.clone())).await }
                    }
                }
            },
            Err(error) => Err(error),
        };
        if let Err(error) = outcome {
            if let Some(install) = self.plugins.plugin_install.as_mut().filter(|install| install.operation_id() == task.operation_id) { install.phase = if cancel.is_cancelled_now() { ShellPluginInstallPhase::Cancelled } else { ShellPluginInstallPhase::Failed(error) }; install.progress = None; }
            self.settle.owe_refresh(UiDirtyScope::Full);
        } else if self.plugins.native_reload.is_none() && self.plugins.plugin_install.as_ref().is_some_and(|install| install.operation_id() == task.operation_id) {
            self.plugins.plugin_install = None;
            self.settle.owe_refresh(UiDirtyScope::Full);
        }
        true
    }

    #[cfg(not(target_arch = "wasm32"))]
    async fn apply_native_plugin_group(&mut self, tag: &str, unloading: bool, reloading: bool, entries: Vec<ProgramBridgeEntry>, store: Option<semio_renderer_wgpu_shell_plugins::NativeStoreGroupCatalog>, cancellation: Option<semio_framework_async::CancelToken>) -> Result<(), String> {
        let ids = native_selected_group_members(tag, &entries, self.plugins.plugins.iter().map(native_group_tags).collect(), unloading);
        if ids.is_empty() {
            if unloading && self.plugins.plugin_group_metadata().values().any(|metadata| metadata.tags.iter().any(|known| known == tag)) { return Ok(()); }
            return Err(format!("no plugins have tag {tag}"));
        }
        let target = NativePluginSelectionTarget::Group(tag, ids.clone());
        let catalog: Vec<_> = entries.iter().map(|entry| (entry.plugin_id.clone(), entry.manifest.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect())).collect();
        let ids = if unloading {
            self.plan_group_unload(&ids, &catalog)?
        } else if reloading {
            self.plan_group_reload(&ids, catalog)
        } else { ids };
        let failures: Vec<_> = store.as_ref().into_iter().flat_map(|catalog| &catalog.failures).map(|(id, _)| id.clone()).collect();
        let edges: Vec<_> = entries.iter().chain(&self.plugins.plugins).map(|entry| (entry.plugin_id.clone(), entry.manifest.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect())).collect();
        let safe = native_group_safe_ids(&ids, &failures, &edges);
        let retained: Vec<_> = ids.iter().filter(|id| !safe.contains(id)).cloned().collect();
        self.report_retained_group_plugins(&retained);
        let ids = safe;
        if ids.is_empty() { return Ok(()); }
        self.apply_native_plugin_selection(target, ids, entries, unloading, reloading, Default::default(), false, store, cancellation).await
    }

    /// 📦️ Publishes the selected native programs after admitting their exact dependency closure.
    #[cfg(not(target_arch = "wasm32"))]
    async fn apply_native_plugin_selection(&mut self, target: NativePluginSelectionTarget<'_>, mut ids: Vec<String>, entries: Vec<ProgramBridgeEntry>, unloading: bool, reloading: bool, removed: std::collections::BTreeSet<String>, automatic: bool, store: Option<semio_renderer_wgpu_shell_plugins::NativeStoreGroupCatalog>, cancellation: Option<semio_framework_async::CancelToken>) -> Result<(), String> {
        let (operation, group_members) = match target {
            NativePluginSelectionTarget::Named(label) => (label, None),
            NativePluginSelectionTarget::Group(tag, members) => (tag, Some(members)),
        };
        let group = group_members.is_some();
        let hub_residents: Vec<_> = self.plugins.plugins.iter().filter(|entry| self.plugins.native_hub_ownership.resident_source(entry).is_some()).map(|entry| entry.plugin_id.clone()).collect();
        if ids.iter().any(|id| hub_residents.contains(id)) {
            if !group {
                return Err("Use the Hub Marketplace to change a Hub-owned plugin".into());
            }
            let edges: Vec<_> = entries.iter().chain(&self.plugins.plugins).map(|entry| (entry.plugin_id.clone(), entry.manifest.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect())).collect();
            let safe = native_group_safe_ids(&ids, &hub_residents, &edges);
            self.report_retained_group_plugins(&ids.iter().filter(|id| !safe.contains(id)).cloned().collect::<Vec<_>>());
            ids = safe;
            if ids.is_empty() { return Ok(()); }
        }
        let destructive = unloading || reloading;
        let ordered = if unloading { Vec::new() } else {
            let (planned, graph) = native_plugin_load_plan(&entries, &self.plugins.plugins, &ids, reloading);
            let load_ids: Vec<_> = ids.iter().filter(|id| !removed.contains(*id)).cloned().collect();
            match native_plugin_dependency_order(&load_ids, &planned, &graph) {
                Err(error) if group => {
                    let failed = native_group_dependency_failures(&load_ids, |root| native_plugin_dependency_order(root, &planned, &graph));
                    if failed.is_empty() { return Err(error); }
                    let mut edges = graph;
                    edges.extend(self.plugins.plugins.iter().map(|entry| (entry.plugin_id.clone(), entry.manifest.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect())));
                    let safe = native_group_safe_ids(&ids, &failed, &edges);
                    if safe.is_empty() { return Err(error); }
                    let (planned, graph) = native_plugin_load_plan(&entries, &self.plugins.plugins, &safe, reloading);
                    let ordered = native_plugin_dependency_order(&safe, &planned, &graph)?;
                    let retained = ids.iter().filter(|id| !safe.contains(id)).map(String::as_str).collect::<Vec<_>>().join(", ");
                    let message = if self.prefs.locale_id == "de" { "Plugin-Abhängigkeiten sind nicht verfügbar" } else { "Plugin dependencies are unavailable" };
                    self.chrome.show_transient_notice(format!("{message} ({retained})"), semio_framework::Severity::Warning, Some("shell.plugin-group.dependencies"));
                    self.settle.owe_refresh(UiDirtyScope::Full);
                    ids = safe;
                    ordered
                }
                result => result?,
            }
        };
        if destructive && !ids.is_empty() { self.preflight_plugin_retirement(&ids)?; }
        let fresh_groups = (!unloading).then(|| entries.iter().map(|entry| (
            entry.plugin_id.clone(), semio_renderer_wgpu_shell_plugins::PluginGroupMetadata::from_manifest(&entry.manifest),
        )).collect());
        let installed: std::collections::BTreeSet<_> = self.plugins.plugins.iter().map(|entry| entry.plugin_id.clone()).collect();
        let retiring: std::collections::BTreeSet<_> = ids.iter().filter(|id| destructive && installed.contains(*id)).cloned().collect();
        let retirement_graph: Vec<_> = self.plugins.plugins.iter().filter(|entry| retiring.contains(&entry.plugin_id)).map(|entry| (entry.plugin_id.clone(), entry.manifest.dependencies.iter().filter(|dependency| retiring.contains(&dependency.plugin_id)).map(|dependency| dependency.plugin_id.clone()).collect())).collect();
        let retirement_order = order_plugin_group(&retiring.iter().cloned().collect::<Vec<_>>(), &retirement_graph)?;
        let lease_guard = entries.iter().find(|entry| entry.has_native_generation_lease()).cloned();
        let leased_catalog = lease_guard.as_ref().map(|_| entries.iter().filter(|entry| !store.as_ref().is_some_and(|rows| rows.catalog_entries.iter().any(|candidate| candidate.plugin_id == entry.plugin_id))).cloned().collect());
        let offer_entries = entries.clone();
        let mut available: std::collections::BTreeMap<_, _> = entries.into_iter().map(|entry| (entry.plugin_id.clone(), entry)).collect();
        let mut mounting = Vec::new();
        if !unloading {
            for id in ordered.iter().filter(|id| !installed.contains(*id) || retiring.contains(*id)) {
                let entry = available.remove(id).ok_or_else(|| format!("catalogue missing plugin {id}"))?;
                if store.as_ref().is_some_and(|store| store.records.iter().any(|record| &record.extension_id == id) && !store.prepared.iter().any(|candidate| native_catalog_entry_matches(candidate.entry(), &entry))) {
                    return Err(format!("native extension group candidate was not prepared: {id}"));
                }
                mounting.push(entry);
            }
        }
        if !unloading {
            let mut planned: std::collections::BTreeMap<_, _> = self.plugins.plugins.iter().filter(|entry| !retiring.contains(&entry.plugin_id)).map(|entry| (entry.plugin_id.as_str(), entry)).collect();
            planned.extend(mounting.iter().map(|entry| (entry.plugin_id.as_str(), entry)));
            let manifests: Vec<_> = planned.values().map(|entry| entry.manifest.clone()).collect();
            validate_native_resident_graph(&manifests)?;
        }
        if !native_suppression_permits(automatic, &ids, mounting.iter().map(|entry| entry.plugin_id.as_str()), &self.plugins.suppressed_native_plugins) { return Err("a required native plugin is explicitly unloaded".into()); }
        if store.is_some() && !native_disabled_extension_permits(&ids, &mounting.iter().map(|entry| entry.plugin_id.clone()).collect::<Vec<_>>(), &self.plugins.extensions.iter().filter(|extension| !extension.enabled).map(|extension| extension.record.extension_id.clone()).collect::<Vec<_>>()) { return Err("a required native extension is disabled".into()); }
        if reloading || (!unloading && !mounting.is_empty()) || (unloading && (store.is_some() || self.plugins.extensions.iter().any(|extension| retiring.contains(&extension.record.extension_id) && extension.program.is_some()))) {
            use semio_renderer_wgpu_shell_plugins::{NativePluginReload, ShellPluginInstall, ShellPluginInstallPhase};
            let continuing = cancellation.is_some() && self.plugins.plugin_install.as_ref().is_some_and(|install| matches!(install.phase, ShellPluginInstallPhase::Resolving) && install.plugin_id == operation);
            if self.plugins.native_reload.is_some() || (self.plugins.plugin_install.is_some() && !continuing) { return Err("a plugin lifecycle operation is already in progress".into()); }
            let root = self.plugins.plugin_modules_root.clone().ok_or("plugin modules root is unavailable")?;
            let filter = self.plugins.plugin_filter.clone();
            let brokered = semio_renderer_wgpu_host_base::native_generation_channel::enabled();
            let worker_root = root.clone();
            let worker_filter = filter.clone();
            let group_selection = group_members.as_ref().map(|members| (operation.to_string(), members.clone()));
            let group_recheck = if !brokered && lease_guard.is_none() {
                group_members.map(|members| (operation.to_string(), members, self.plugins.plugins.iter().map(native_group_tags).collect()))
            } else { None };
            let cancel = cancellation.unwrap_or_else(semio_framework_async::CancelToken::root_now);
            let worker_cancel = cancel.clone();
            let completed = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let worker_completed = completed.clone();
            let candidates = mounting.clone();
            let worker_store = store.as_ref().map(|catalog| catalog.catalog_entries.clone()).unwrap_or_default();
            let worker_failed: std::collections::BTreeSet<_> = store.as_ref().into_iter().flat_map(|catalog| &catalog.failures).map(|(id, _)| id.clone()).collect();
            let needs_store_guard = store.is_some() || (unloading && self.plugins.extensions.iter().any(|extension| retiring.contains(&extension.record.extension_id) && extension.program.is_some()));
            let worker_prepared: Vec<_> = store.as_ref().into_iter().flat_map(|catalog| &catalog.prepared).filter(|candidate| candidates.iter().any(|entry| entry.plugin_id == candidate.entry().plugin_id)).cloned().collect();
            let registrations: Vec<_> = self.plugins.extensions.iter().filter_map(|extension| extension.native_registration.as_ref().map(|registration| (extension.record.extension_id.clone(), registration.clone()))).collect();
            let store_expected = store.as_ref().map(|rows| rows.prepared.iter().map(|candidate| {
                let id = &candidate.record().extension_id;
                if !mounting.iter().any(|entry| &entry.plugin_id == id) { return Ok(None); }
                let expected = self.plugins.extensions.iter().find(|extension| &extension.record.extension_id == id).and_then(|extension| extension.program.as_ref());
                semio_renderer_wgpu_program_bridge::native_extension_expected_registration(&registrations, id, expected)
            }).collect::<Result<Vec<_>, String>>()).transpose()?.unwrap_or_default();
            let worker_guard = lease_guard.clone();
            let total = mounting.len();
            let answer = ShellDetached::spawn_waking(async move {
                let result = async {
                for entry in &candidates {
                    if worker_cancel.is_cancelled_now() { return Err("plugin reload was cancelled".to_string()); }
                    if !worker_prepared.iter().any(|candidate| native_catalog_entry_matches(candidate.entry(), entry)) {
                        entry.preflight_native_component(&worker_cancel).await?;
                    }
                    worker_completed.fetch_add(1, std::sync::atomic::Ordering::Release);
                    semio_renderer_wgpu_host_base::wake_host();
                }
                if worker_cancel.is_cancelled_now() { return Err("plugin reload was cancelled".to_string()); }
                if group_recheck.is_some() || candidates.iter().any(|candidate| !candidate.has_native_generation_lease() && !worker_store.iter().any(|extension| extension.plugin_id == candidate.plugin_id)) {
                    let mut current = semio_renderer_wgpu_program_bridge::load_wasm_plugins(&worker_filter, &worker_root).await?;
                    current.retain(|entry| !worker_failed.contains(&entry.plugin_id));
                    current.extend(worker_store.iter().cloned());
                    if let Some((tag, members, residents)) = group_recheck {
                        if native_selected_group_members(&tag, &current, residents, unloading) != members {
                            return Err(format!("native plugin group changed: {tag}"));
                        }
                    }
                    for candidate in candidates.iter().filter(|candidate| !candidate.has_native_generation_lease() && !worker_store.iter().any(|extension| extension.plugin_id == candidate.plugin_id)) {
                        if !current.iter().any(|entry| native_catalog_entry_matches(candidate, entry)) { return Err(format!("native plugin catalogue changed: {}", candidate.plugin_id)); }
                    }
                }
                if worker_cancel.is_cancelled_now() { return Err("plugin reload was cancelled".to_string()); }
                for candidate in &candidates { candidate.accept_native_generation(&worker_cancel).await?; }
                if let Some(guard) = worker_guard { guard.accept_native_generation(&worker_cancel).await?; }
                if worker_cancel.is_cancelled_now() { return Err("plugin reload was cancelled".to_string()); }
                if needs_store_guard {
                    let store_root = semio_renderer_wgpu_program_bridge::native_extension_install_root(&worker_root);
                    let pool = semio_renderer_wgpu_host_base::renderer_worker_pool();
                    loop {
                        if worker_cancel.is_cancelled_now() { return Err("plugin reload was cancelled".to_string()); }
                        if let Some(publication) = semio_renderer_wgpu_program_bridge::try_pin_current_native_extensions(&store_root, &worker_prepared)? { return Ok(Some(publication)); }
                        let deadline = pool.now_ms().saturating_add(50);
                        semio_framework_async::race2(pool.timer().sleep_until(deadline), worker_cancel.cancelled()).await;
                    }
                }
                Ok(None)
                }.await;
                result
            });
            if continuing {
                let install = self.plugins.plugin_install.as_mut().expect("generation resolving state remains present");
                install.phase = ShellPluginInstallPhase::Loading;
                install.progress = Some((0, total));
            } else {
                self.plugins.plugin_install = Some(ShellPluginInstall::new(operation.to_string(), ShellPluginInstallPhase::Loading, Some((0, total)), cancel.clone()));
            }
            self.plugins.native_reload = Some(NativePluginReload { group, unloading, group_selection, store, store_expected, registrations, root, filter, brokered, residents: self.plugins.plugins.clone(), ids, ordered, retirement_order, lease_guard, catalog: leased_catalog, offer_entries, previous_pending: None, previous_gate: None, automatic, destructive, retiring, mounting, groups: fresh_groups.unwrap_or_default(), cancel, completed, observed: 0, answer });
            self.settle.owe_refresh(UiDirtyScope::Full);
            return Ok(());
        }
        if !unloading { self.plugins.native_known_plugins.extend(ids.iter().cloned()); }
        if !unloading && !automatic { for id in ids.iter().chain(mounting.iter().map(|entry| &entry.plugin_id)) { self.plugins.suppressed_native_plugins.remove(id); } }
        let changed = !retiring.is_empty() || !mounting.is_empty();
        let result = self.publish_native_plugin_selection(ordered, retirement_order, retiring, mounting, fresh_groups, unloading.then_some(ids), None, Vec::new(), Vec::new(), None, None, Vec::new(), None).await?;
        if group && changed && result.is_ok() { self.report_plugin_group_updated(); }
        result
    }

    /// 📥️ Starts cancellable receipt and descriptor loading for a producer offer.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn begin_native_generation(&mut self, held: semio_renderer_wgpu_host_base::native_generation_channel::HeldNativeOffer) {
        use semio_renderer_wgpu_shell_plugins::{NativeGenerationLoad, ShellPluginInstall, ShellPluginInstallPhase};
        if self.plugins.native_generation_load.is_some() || self.plugins.native_reload.is_some() || self.plugins.plugin_install.as_ref().is_some_and(|install| matches!(install.phase, ShellPluginInstallPhase::Resolving | ShellPluginInstallPhase::Loading)) {
            self.plugins.pending_native_offer = Some(held);
            return;
        }
        let cancel = semio_framework_async::CancelToken::root_now();
        let worker_cancel = cancel.clone();
        let total = held.offer.modules.len();
        let completed = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let worker_completed = completed.clone();
        let answer = ShellDetached::spawn_waking(async move {
            let result = async {
                let mut entries = Vec::with_capacity(total);
                for module in &held.offer.modules {
                    if worker_cancel.is_cancelled_now() { return Err("plugin reload was cancelled".to_string()); }
                    let load = semio_renderer_wgpu_program_bridge::load_leased_native_program(&module.plugin_id, &module.package_id, &module.wasm_sha256, &module.semantic_descriptor_sha256, std::path::Path::new(&module.root), &held.offer.profile, module.consumes.clone(), held.lease.clone());
                    let entry = match semio_framework_async::select2(worker_cancel.cancelled(), load).await {
                        semio_framework_async::Either::Left(()) => return Err("plugin reload was cancelled".to_string()),
                        semio_framework_async::Either::Right(result) => result?,
                    };
                    entries.push(entry);
                    worker_completed.fetch_add(1, std::sync::atomic::Ordering::Release);
                    semio_renderer_wgpu_host_base::wake_host();
                }
                if worker_cancel.is_cancelled_now() { return Err("plugin reload was cancelled".to_string()); }
                Ok(entries)
            }.await;
            result
        });
        self.plugins.plugin_install = Some(ShellPluginInstall::new(semio_renderer_wgpu_shell_plugins::NATIVE_GENERATION_INSTALL_TARGET.into(), ShellPluginInstallPhase::Resolving, Some((0, total)), cancel.clone()));
        self.plugins.native_generation_load = Some(NativeGenerationLoad { cancel: Some(cancel), completed, observed: 0, total, answer });
        self.settle.owe_refresh(UiDirtyScope::Full);
    }

    /// 📬️ Takes descriptor progress and hands its same cancellation owner to admission.
    #[cfg(not(target_arch = "wasm32"))]
    async fn poll_native_generation_load(&mut self) -> bool {
        use semio_renderer_wgpu_shell_plugins::{ShellPluginInstall, ShellPluginInstallPhase};
        let Some(task) = self.plugins.native_generation_load.as_mut() else { return false; };
        let completed = task.completed.load(std::sync::atomic::Ordering::Acquire);
        let changed = completed != task.observed;
        task.observed = completed;
        if changed {
            if let Some(install) = self.plugins.plugin_install.as_mut() { install.progress = Some((completed, task.total)); }
            self.settle.owe_refresh(UiDirtyScope::Full);
        }
        let Some(result) = task.answer.take() else { return changed; };
        let mut task = self.plugins.native_generation_load.take().expect("generation load remains present");
        let cancel = task.cancel.take().expect("generation load retains cancellation");
        let outcome = match result {
            Ok(entries) if !cancel.is_cancelled_now() => {
                let previous_pending = self.plugins.pending_native_reload.take();
                let previous_gate = self.plugins.native_deferred_gate.take();
                let outcome = self.reload_changed_native_plugins_with_cancel(entries, Some(cancel.clone())).await;
                if let Some(admission) = self.plugins.native_reload.as_mut() {
                    admission.previous_pending = previous_pending;
                    admission.previous_gate = previous_gate;
                } else if outcome.is_err() {
                    self.plugins.pending_native_reload = previous_pending;
                    self.plugins.native_deferred_gate = previous_gate;
                    semio_renderer_wgpu_host_base::native_generation_channel::set_deferred_poll(self.plugins.native_deferred_gate.is_some());
                }
                if outcome.is_ok() && self.plugins.native_reload.is_none() { self.plugins.plugin_install = None; }
                outcome
            }
            Ok(_) => Err("plugin reload was cancelled".to_string()),
            Err(error) => Err(error),
        };
        if let Err(error) = outcome {
            let phase = if cancel.is_cancelled_now() { ShellPluginInstallPhase::Cancelled } else { ShellPluginInstallPhase::Failed(error) };
            if let Some(install) = self.plugins.plugin_install.as_mut() { install.phase = phase; install.progress = None; }
            else { self.plugins.plugin_install = Some(ShellPluginInstall::new(semio_renderer_wgpu_shell_plugins::NATIVE_GENERATION_INSTALL_TARGET.into(), phase, None, cancel)); }
            self.settle.owe_refresh(UiDirtyScope::Full);
        }
        true
    }

    /// 📇️ Opens the authenticated native Marketplace discovery request.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn refresh_native_hub_plugins(&mut self) -> Result<(), String> {
        if self.directory.begin_native_hub_plugin_roster() { self.settle.owe_refresh(UiDirtyScope::Full); }
        Ok(())
    }

    /// 📬️ Settles one detached admission under a fresh interaction checkout.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn poll_native_plugin_reload(&mut self) -> bool {
        use semio_renderer_wgpu_shell_plugins::ShellPluginInstallPhase;
        let waiting = semio_renderer_wgpu_host_base::native_generation_channel::capacity_waiting();
        let mut authority_changed = self.plugins.native_capacity_waiting != waiting;
        if authority_changed { self.plugins.native_capacity_waiting = waiting; self.settle.owe_refresh(UiDirtyScope::Full); }
        if let Some(result) = self.directory.poll_native_hub_plugin_roster() {
            if result.is_err() {
                let message = if self.prefs.locale_id == "de" { "Hub-Gruppen konnten nicht geladen werden." } else { "Hub groups could not be loaded." };
                self.chrome.show_transient_notice(message.to_string(), semio_framework::Severity::Warning, Some("shell.plugin-group.hub-discovery"));
            }
            authority_changed = true;
            self.settle.owe_refresh(UiDirtyScope::Full);
        }
        if semio_renderer_wgpu_host_base::native_generation_channel::enabled() && !semio_renderer_wgpu_host_base::native_generation_channel::healthy() && !self.plugins.native_channel_loss_reported {
            self.plugins.native_channel_loss_reported = true;
            authority_changed = true;
            if self.plugins.native_hub_group_load.is_none() {
                if let Some(install) = self.plugins.plugin_install.as_ref() { install.cancel.cancel_now(); }
            }
            self.plugins.pending_native_offer = None;
            self.plugins.pending_native_reload = None;
            self.plugins.native_deferred_gate = None;
            self.plugins.native_catalog = None;
            semio_renderer_wgpu_host_base::native_generation_channel::set_deferred_poll(false);
            let message = if self.prefs.locale_id == "de" { "Die native Komponentenquelle ist nicht erreichbar." } else { "The native component source is unavailable." };
            self.chrome.show_transient_notice(message.to_string(), semio_framework::Severity::Error, Some("shell.native-generation.unavailable"));
            self.settle.owe_refresh(UiDirtyScope::Full);
        }
        if self.plugins.native_hub_group_load.is_some() { return self.poll_native_hub_group().await || authority_changed; }
        if self.plugins.native_group_catalog_load.is_some() { return self.poll_native_group_catalog().await || authority_changed; }
        if self.plugins.native_generation_load.is_some() { return self.poll_native_generation_load().await || authority_changed; }
        if self.plugins.native_reload.is_none() && !self.plugins.plugin_install.as_ref().is_some_and(|install| matches!(install.phase, ShellPluginInstallPhase::Resolving | ShellPluginInstallPhase::Loading)) {
            if let Some(offer) = self.plugins.pending_native_offer.take() { self.begin_native_generation(offer); return true; }
        }
        if self.plugins.native_reload.is_none() {
            let terminal = self.plugins.plugin_install.as_ref().is_some_and(|install| matches!(install.phase, ShellPluginInstallPhase::Failed(_) | ShellPluginInstallPhase::Cancelled));
            if self.plugins.plugin_install.is_some() && !terminal { return authority_changed; }
            if self.plugins.pending_native_reload.is_none() { return authority_changed; }
            if let Some(gate) = self.plugins.native_deferred_gate.as_ref() {
                let unchanged = gate.residents.len() == self.plugins.plugins.len() && gate.residents.iter().zip(&self.plugins.plugins).all(|(old, current)| old.same_native_identity(current) && native_catalog_entry_matches(old, current));
                if unchanged && gate.suppressed == self.plugins.suppressed_native_plugins && self.reload_blocked_owners(&gate.selected) == gate.blocked { return authority_changed; }
            }
            self.plugins.native_deferred_gate = None;
            if terminal { self.plugins.plugin_install = None; }
            let Some(entries) = self.plugins.pending_native_reload.take() else { return authority_changed; };
            if let Err(error) = self.reload_changed_native_plugins(entries).await {
                self.chrome.show_transient_notice(error, semio_framework::Severity::Error, Some("shell.plugin-reload.failed"));
            }
            return true;
        }
        let task = self.plugins.native_reload.as_mut().expect("reload task remains present");
        let completed = task.completed.load(std::sync::atomic::Ordering::Acquire);
        let changed = completed != task.observed;
        task.observed = completed;
        if changed {
            if let Some(install) = self.plugins.plugin_install.as_mut() { install.progress = Some((completed, task.mounting.len())); }
            self.settle.owe_refresh(UiDirtyScope::Full);
        }
        let Some(result) = task.answer.take() else { return changed || authority_changed; };
        let mut task = self.plugins.native_reload.take().expect("reload task remains present");
        let affected = task.ids.iter().chain(&task.ordered).chain(task.group_selection.iter().flat_map(|(_, members)| members)).cloned().collect();
        let group_current = task.group_selection.as_ref().is_none_or(|(tag, members)| native_selected_group_members(tag, &task.offer_entries, self.plugins.plugins.iter().map(native_group_tags).collect(), task.unloading) == members.clone());
        let residents_match = affected_residents_match(&task.residents, &self.plugins.plugins, &affected, |entry| &entry.plugin_id, |old, current| old.same_native_identity(current) && native_catalog_entry_matches(old, current));
        let graph_current = if task.unloading { Ok(()) } else { (|| {
            let mut planned: std::collections::BTreeMap<_, _> = self.plugins.plugins.iter().filter(|entry| !task.retiring.contains(&entry.plugin_id)).map(|entry| (entry.plugin_id.as_str(), entry)).collect();
            planned.extend(task.mounting.iter().map(|entry| (entry.plugin_id.as_str(), entry)));
            for id in &task.ordered { if !planned.contains_key(id.as_str()) { return Err(format!("plugin dependency missing: {id}")); } }
            let manifests: Vec<_> = planned.values().map(|entry| entry.manifest.clone()).collect();
            validate_native_resident_graph(&manifests)?;
            Ok::<(), String>(())
        })() };
        let eligible = if task.destructive && !task.ids.is_empty() { self.preflight_plugin_retirement(&task.ids) } else { Ok(()) };
        let scope_current = self.plugins.plugin_modules_root.as_ref() == Some(&task.root) && self.plugins.plugin_filter == task.filter
            && semio_renderer_wgpu_host_base::native_generation_channel::enabled() == task.brokered;
        let authority = scope_current && task.lease_guard.as_ref().is_none_or(|entry| entry.native_generation_is_active());
        let cancelled = task.cancel.is_cancelled_now();
        let admitted = result.and_then(|publication| {
            if native_reload_can_publish(cancelled, residents_match, eligible.is_ok() && graph_current.is_ok() && group_current && authority) { Ok(publication) }
            else if !authority { Err("native generation authority is unavailable".to_string()) }
            else if cancelled { Err("plugin reload was cancelled".to_string()) }
            else if !residents_match { Err("native plugin residents changed during reload".to_string()) }
            else if !group_current { Err("native plugin group changed during reload".to_string()) }
            else { eligible.and(graph_current).map(|()| publication) }
        });
        let publication = match admitted {
            Ok(publication) => publication,
            Err(error) => {
            let same_pending = self.plugins.pending_native_reload.as_ref().is_some_and(|pending| pending.len() == task.offer_entries.len() && pending.iter().zip(&task.offer_entries).all(|(left, right)| left.same_native_identity(right)));
            if same_pending { self.plugins.pending_native_reload = None; self.plugins.native_deferred_gate = None; semio_renderer_wgpu_host_base::native_generation_channel::set_deferred_poll(false); }
            if task.previous_pending.is_some() {
                self.plugins.pending_native_reload = task.previous_pending.take();
                self.plugins.native_deferred_gate = task.previous_gate.take();
                semio_renderer_wgpu_host_base::native_generation_channel::set_deferred_poll(self.plugins.native_deferred_gate.is_some());
            }
            if let Some(install) = self.plugins.plugin_install.as_mut() {
                install.phase = if cancelled { ShellPluginInstallPhase::Cancelled } else { ShellPluginInstallPhase::Failed(error) };
            }
            self.settle.owe_refresh(UiDirtyScope::Full);
            return true;
            }
        };
        let known_groups: std::collections::BTreeSet<_> = task.groups.keys().cloned().collect();
        let catalog = task.catalog.take();
        let changed = !task.retiring.is_empty() || !task.mounting.is_empty()
            || task.unloading && task.ids.iter().any(|id| !self.plugins.suppressed_native_plugins.contains(id));
        let outcome = self.publish_native_plugin_selection(std::mem::take(&mut task.ordered), std::mem::take(&mut task.retirement_order), std::mem::take(&mut task.retiring), std::mem::take(&mut task.mounting), if task.unloading { None } else { Some(std::mem::take(&mut task.groups)) }, task.unloading.then(|| task.ids.clone()), task.store.take(), std::mem::take(&mut task.store_expected), if task.automatic || task.unloading { Vec::new() } else { task.ids.clone() }, publication, Some(task.ids.clone()), std::mem::take(&mut task.registrations), None).await;
        match outcome {
            Err(error) => {
                if task.previous_pending.is_some() {
                    self.plugins.pending_native_reload = task.previous_pending.take();
                    self.plugins.native_deferred_gate = task.previous_gate.take();
                    semio_renderer_wgpu_host_base::native_generation_channel::set_deferred_poll(self.plugins.native_deferred_gate.is_some());
                }
                if let Some(install) = self.plugins.plugin_install.as_mut() {
                    install.phase = if task.cancel.is_cancelled_now() { ShellPluginInstallPhase::Cancelled } else { ShellPluginInstallPhase::Failed(error.clone()) };
                }
                self.chrome.show_transient_notice(error, semio_framework::Severity::Error, Some("shell.plugin-reload.failed"));
                self.settle.owe_refresh(UiDirtyScope::Full);
            },
            Ok(recorded) => {
                if !task.unloading {
                    let extension_ids: std::collections::BTreeSet<_> = self.plugins.extensions.iter().map(|extension| extension.record.extension_id.clone()).collect();
                    self.plugins.native_known_plugins.retain(|id| known_groups.contains(id) && !extension_ids.contains(id));
                    self.plugins.native_known_plugins.extend(task.ids.iter().filter(|id| known_groups.contains(*id) && !extension_ids.contains(*id)).cloned());
                    if let Some(catalog) = catalog { self.plugins.native_catalog = Some(catalog); }
                }
                match recorded {
                    Err(error) => self.chrome.show_transient_notice(error, semio_framework::Severity::Error, Some("shell.plugin-reload.failed")),
                    Ok(()) => if task.group && changed { self.report_plugin_group_updated(); },
                }
            },
        }
        true
    }

    /// 📦️ Publishes a validated selection and records the resulting operations.
    #[cfg(not(target_arch = "wasm32"))]
    async fn publish_native_plugin_selection(&mut self, _ordered: Vec<String>, retirement_order: Vec<String>, retiring: std::collections::BTreeSet<String>, mounting: Vec<ProgramBridgeEntry>, fresh_groups: Option<std::collections::BTreeMap<String, semio_renderer_wgpu_shell_plugins::PluginGroupMetadata>>, suppress: Option<Vec<String>>, store: Option<semio_renderer_wgpu_shell_plugins::NativeStoreGroupCatalog>, store_expected: Vec<Option<semio_renderer_wgpu_program_bridge::NativeExtensionRegistration>>, clear_suppression: Vec<String>, publication: Option<semio_renderer_wgpu_program_bridge::NativeExtensionPublication>, settling_ids: Option<Vec<String>>, registrations: Vec<(String, semio_renderer_wgpu_program_bridge::NativeExtensionRegistration)>, hub_publication: Option<(semio_renderer_wgpu_shell_plugins::NativeHubPluginOwnership, bool)>) -> Result<Result<(), String>, String> {
        let unloading = suppress.is_some();
        let has_store = store.is_some();
        let store_catalog = store.unwrap_or_default();
        let store_rows = &store_catalog.prepared;
        if !store_rows.is_empty() && store_rows.len() != store_expected.len() { return Err("extension predecessors are incomplete".into()); }
        let selected: Vec<_> = store_rows.iter().zip(&store_expected).filter(|(candidate, _)| mounting.iter().any(|entry| entry.plugin_id == candidate.entry().plugin_id)).collect();
        let prepared: Vec<_> = selected.iter().map(|(candidate, _)| (**candidate).clone()).collect();
        let expected: Vec<_> = selected.iter().map(|(_, expected)| (**expected).clone()).collect();
        let projected: Vec<semio_renderer_wgpu_shell_plugins::ShellExtensionStoreRecord> = prepared.iter().map(|candidate| serde_json::to_value(candidate.record()).and_then(serde_json::from_value).map_err(|error| error.to_string())).collect::<Result<_, _>>()?;
        let added = projected.iter().filter(|record| !self.plugins.extensions.iter().any(|extension| extension.record.extension_id == record.extension_id)).count();
        if self.plugins.extensions.len() + added > semio_renderer_wgpu_shell_plugins::SHELL_EXTENSION_LEDGER_CAPACITY { return Err("extension projection capacity exceeded".into()); }
        let removals: Vec<_> = self.plugins.extensions.iter().filter(|extension| retiring.contains(&extension.record.extension_id) && !prepared.iter().any(|candidate| candidate.record().extension_id == extension.record.extension_id)).filter_map(|extension| extension.program.as_ref().map(|program| (&extension.record.extension_id, program))).map(|(id, program)| semio_renderer_wgpu_program_bridge::native_extension_expected_registration(&registrations, id, Some(program)).and_then(|entry| entry.map(|entry| (id.to_string(), entry)).ok_or_else(|| format!("native extension predecessor missing: {id}")))).collect::<Result<_, String>>()?;
        let published = if has_store || !removals.is_empty() {
            let publication = publication.as_ref().ok_or("native extension Store custody is unavailable")?;
            if has_store {
                if !native_store_roster_matches(&store_catalog.records, publication.current_records()) { return Err("native extension Store roster changed".into()); }
            }
            publication.commit_with_removals(&expected, &removals)?
        } else { Vec::new() };
        for (id, _) in &removals {
            if let Some(extension) = self.plugins.extensions.iter_mut().find(|extension| extension.record.extension_id == *id) {
                extension.program = None;
                extension.native_registration = None;
                extension.load_status = semio_renderer_wgpu_shell_plugins::ShellExtensionLoadStatus::Available;
            }
            semio_ui_retained_tree::reconcile::retire_extension_host(id);
        }
        for (record, candidate) in projected.into_iter().zip(&prepared) {
            let id = record.extension_id.clone();
            let index = match self.plugins.extensions.iter().position(|extension| extension.record.extension_id == id) {
                Some(index) => { self.plugins.extensions[index].record = record; index },
                None => { self.plugins.extensions.push(semio_renderer_wgpu_shell_plugins::ShellExtensionProjection { record, enabled: true, load_status: semio_renderer_wgpu_shell_plugins::ShellExtensionLoadStatus::Available, program: None, native_registration: None }); self.plugins.extensions.len() - 1 },
            };
            let extension = &mut self.plugins.extensions[index];
            extension.enabled = true;
            extension.program = Some(candidate.entry().clone());
            extension.native_registration = Some(published.iter().find(|(owner, _)| owner == &id).expect("committed extension tenure").1.clone());
            extension.load_status = semio_renderer_wgpu_shell_plugins::ShellExtensionLoadStatus::Loaded;
            if extension.enabled { semio_ui_retained_tree::reconcile::register_extension_host(&id, extension.record.label.resolve(self.prefs.active_terminology(), self.prefs.active_locale()), |_| Vec::new()); }
        }
        for id in clear_suppression { self.plugins.suppressed_native_plugins.remove(&id); }
        let mut changes = Vec::new();
        if let Some(ids) = suppress {
            for id in ids {
                if self.plugins.suppressed_native_plugins.insert(id.clone()) && !retiring.contains(&id) { changes.push(("os.uninstallPlugin", id)); }
            }
        }
        for id in retirement_order.iter().rev().filter(|id| retiring.contains(*id)) {
            self.docs.uninstall_plugin(id, &mut self.plugins, &mut self.directory);
            if unloading { self.plugins.suppressed_native_plugins.insert(id.clone()); }
            if !mounting.iter().any(|entry| &entry.plugin_id == id) { changes.push(("os.uninstallPlugin", id.clone())); }
        }
        for entry in mounting {
            let command = if retiring.contains(&entry.plugin_id) { "os.reloadPlugin" } else { "os.installPlugin" };
            changes.push((command, entry.plugin_id.clone()));
            self.plugins.plugins.push(entry);
        }
        if let Some(mut groups) = fresh_groups {
            for extension in &self.plugins.extensions { if !groups.contains_key(&extension.record.extension_id) && !store_catalog.failures.iter().any(|(id, _)| id == &extension.record.extension_id) { if let Some(metadata) = self.plugins.retained_plugin_groups.get(&extension.record.extension_id) { groups.insert(extension.record.extension_id.clone(), metadata.clone()); } } }
            self.plugins.retained_plugin_groups = groups;
        }
        if let Some((ownership, changed)) = hub_publication {
            self.plugins.native_hub_ownership = ownership;
            if changed { self.report_plugin_group_updated(); }
        }
        self.settle.owe_refresh(UiDirtyScope::Full);
        drop(publication);
        if let Some(ids) = settling_ids { finish_native_committed_operation(&mut self.plugins.plugin_install, &mut self.opening.plugin_recovery, &ids); }
        let recorded = async {
            for (command, id) in changes {
                self.note_shell_setting_command(command, Some(&id)).await?;
            }
            Ok(())
        }.await;
        let projected = self.as_window_actions().push_contributions().await;
        Ok(recorded.and(projected))
    }
    /// 🔌 Installs, updates or restarts a plugin.
    pub(super) async fn framework_install_or_reload_plugin(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(plugin_id) = action.args.as_ref().and_then(|args| args.get("pluginId")).and_then(|v| v.as_str()).map(ToOwned::to_owned) {
            if action.action == "reloadPlugin" {
                #[cfg(target_arch = "wasm32")]
                {
                    let issued = action.args.as_ref().and_then(|args| args.get("hubAdmission")).and_then(|value| value.as_str()).map(ToOwned::to_owned);
                    if let Some(admission) = &issued {
                        let snapshot = self.plugins.browser_hub_snapshot.as_ref().ok_or("Hub discovery snapshot is unavailable")?;
                        if &snapshot.admission_id != admission || !snapshot.plugins.iter().any(|row| row.plugin_id == plugin_id) { return Err("Hub discovery snapshot was withdrawn".into()); }
                    }
                    return self.reload_browser_plugins(&plugin_id, std::slice::from_ref(&plugin_id), issued, false, None).await;
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let entries = self.native_plugin_catalog().await?;
                    return self.apply_native_plugin_selection(NativePluginSelectionTarget::Named(&plugin_id), vec![plugin_id.clone()], entries, false, true, Default::default(), false, None, None).await;
                }
            }
            #[cfg(target_arch = "wasm32")]
            if action.action == "installPlugin" && self.plugins.extensions.iter().any(|entry| entry.record.extension_id == plugin_id) {
                if self.plugins.plugins.iter().any(|entry| entry.plugin_id == plugin_id) { return Ok(()); }
                return self.reload_browser_plugins(&plugin_id, std::slice::from_ref(&plugin_id), None, false, None).await;
            }
            #[cfg(not(target_arch = "wasm32"))]
            if action.action == "installPlugin" {
                if self.plugins.plugins.iter().any(|entry| entry.plugin_id == plugin_id) { return Ok(()); }
                let entries = self.native_plugin_catalog().await?;
                return self.apply_native_plugin_selection(NativePluginSelectionTarget::Named(&plugin_id), vec![plugin_id.clone()], entries, false, true, Default::default(), false, None, None).await;
            }
            let restarting = action.action == "restartPlugin";
            #[cfg(not(target_arch = "wasm32"))]
            if restarting {
                if !self.opening.plugin_recovery.as_ref().is_some_and(|(owner, _)| owner == &plugin_id) { return Err("plugin has no pending recovery".into()); }
                let entries = self.native_plugin_catalog().await?;
                return self.apply_native_plugin_selection(NativePluginSelectionTarget::Named(&plugin_id), vec![plugin_id.clone()], entries, false, true, Default::default(), false, None, None).await;
            }
            if restarting {
                if !self.opening.plugin_recovery.as_ref().is_some_and(|(owner, _)| owner == &plugin_id) {
                    return Err("plugin has no pending recovery".into());
                }
                self.docs.uninstall_plugin(&plugin_id, &mut self.plugins, &mut self.directory);
            }
            #[cfg(target_arch = "wasm32")]
            self.plugins.preempt_browser_store_refresh();
            let installed = self.plugins.install_plugin(&plugin_id).await;
            if restarting {
                self.opening.plugin_recovery = installed.is_err().then(|| (plugin_id.clone(), false));
                self.settle.owe_settle();
            }
            installed?;
            #[cfg(not(target_arch = "wasm32"))]
            self.plugins.suppressed_native_plugins.remove(&plugin_id);
            self.note_shell_setting_command(if restarting { "os.reloadPlugin" } else { "os.installPlugin" }, Some(&plugin_id)).await?;
        }
        Ok(())
    }

    /// ⏳️ Answers a guest's typed activation request (`os.on-demand.request`, queued by the host-effect funnel): every deferred owner the frame Worker's activator resolves for it is installed through [`PluginState::install_plugin`], so the install band shows the progress and its cancel stops the load, then the contributions push moves the flow registry generation and the parked document resumes. An owner that cannot load tells the person in their language and leaves the rest of the document working; a cancelled install is silent.
    #[cfg(target_arch = "wasm32")]
    pub(super) async fn framework_activate_on_demand(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let Some(request) = action.args.as_ref().and_then(|args| args.get("request")).and_then(|value| value.as_str()).map(ToOwned::to_owned) else { return Ok(()) };
        let owners = match semio_renderer_wgpu_program_bridge::resolve_on_demand_owners(&request) {
            Ok(owners) => owners,
            Err(error) => {
                debug_log(&format!("[TRACE] wgpu shell on-demand activation request failed: {error}"));
                return Ok(());
            }
        };
        let mut installed = false;
        for plugin_id in owners {
            match self.plugins.install_plugin_background(&plugin_id).await {
                Ok(()) => installed = true,
                Err(error) => {
                    debug_log(&format!("[TRACE] wgpu shell on-demand install of {plugin_id} failed: {error}"));
                    if let Some((text, alert)) = semio_renderer_wgpu_program_bridge::on_demand_status_notice(&plugin_id, &self.prefs.locale_id) {
                        self.chrome.show_transient_notice(text, if alert { semio_framework::Severity::Error } else { semio_framework::Severity::Info }, Some(&format!("on-demand.{plugin_id}")));
                    }
                }
            }
        }
        if installed {
            self.as_window_actions().push_contributions().await?;
            self.settle.owe_refresh(UiDirtyScope::Full);
        }
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) async fn framework_activate_on_demand(&mut self, _action: &ActionDescriptor) -> Result<(), String> {
        Ok(())
    }

    /// 🩺️ React's `recovery.disablePlugin`: the plugin is quarantined, and dropped unless it is the session's own program.
    pub(super) async fn framework_quarantine_plugin(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(plugin_id) = action.args.as_ref().and_then(|args| args.get("pluginId")).and_then(|v| v.as_str()).map(ToOwned::to_owned) {
            #[cfg(target_arch = "wasm32")]
            if self.plugins.browser_reload.is_some() { return Err("plugin quarantine is unavailable during reload".into()); }
            self.docs.uninstall_plugin(&plugin_id, &mut self.plugins, &mut self.directory);
            #[cfg(not(target_arch = "wasm32"))]
            self.plugins.suppressed_native_plugins.insert(plugin_id.clone());
            self.opening.plugin_recovery = Some((plugin_id, true));
            self.settle.owe_settle();
        }
        Ok(())
    }

    /// 🔧 Uninstalls a plugin.
    pub(super) async fn framework_uninstall_plugin(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(plugin_id) = action.args.as_ref().and_then(|args| args.get("pluginId")).and_then(|v| v.as_str()).map(ToOwned::to_owned) {
            let Some(_resident) = self.plugins.plugins.iter().find(|entry| entry.plugin_id == plugin_id) else { return Ok(()); };
            #[cfg(not(target_arch = "wasm32"))]
            let hub_source = self.plugins.native_hub_ownership.resident_source(_resident).cloned();
            self.preflight_plugin_retirement(std::slice::from_ref(&plugin_id))?;
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(extension) = self.plugins.extensions.iter_mut().find(|entry| entry.record.extension_id == plugin_id && entry.program.is_some()) {
                let expected = extension.native_registration.as_ref().ok_or("native extension registration missing")?;
                semio_renderer_wgpu_program_bridge::retire_native_extension_registration(&plugin_id, expected)?;
                extension.native_registration = None;
                extension.program = None;
                extension.load_status = semio_renderer_wgpu_shell_plugins::ShellExtensionLoadStatus::Available;
                semio_ui_retained_tree::reconcile::retire_extension_host(&plugin_id);
            }
            #[cfg(target_arch = "wasm32")]
            {
                let metadata = self.plugins.plugin_group_metadata().get(&plugin_id).cloned();
                self.plugins.preempt_browser_store_refresh();
                semio_renderer_wgpu_program_bridge::retire_js_plugin(&plugin_id).await?;
                if let Some(metadata) = metadata { self.plugins.retained_plugin_groups.insert(plugin_id.clone(), metadata); }
                if let Some(extension) = self.plugins.extensions.iter_mut().find(|entry| entry.record.extension_id == plugin_id) {
                    extension.program = None;
                    extension.load_status = semio_renderer_wgpu_shell_plugins::ShellExtensionLoadStatus::Available;
                    semio_renderer_wgpu_program_bridge::unregister_extension_program(&plugin_id);
                    semio_ui_retained_tree::reconcile::retire_extension_host(&plugin_id);
                }
            }
            if self.docs.uninstall_plugin(&plugin_id, &mut self.plugins, &mut self.directory) {
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(source) = hub_source {
                    self.plugins.native_hub_ownership.suppress(&source, &plugin_id);
                    self.plugins.native_hub_ownership.prune(&self.plugins.plugins);
                } else {
                    self.plugins.suppressed_native_plugins.insert(plugin_id.clone());
                }
                self.settle.owe_refresh(UiDirtyScope::Full);
                self.note_shell_setting_command("os.uninstallPlugin", Some(&plugin_id)).await?;
                self.as_window_actions().push_contributions().await?;
            }
        }
        Ok(())
    }

    /// 🌍 Installs an extension from a url.
    pub(super) async fn framework_install_extension_url(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let url = action.args.as_ref().and_then(|args| args.get("url")).and_then(|value| value.as_str()).filter(|url| !url.is_empty()).map(ToOwned::to_owned);
        let mut request = serde_json::json!({
            "op": "extension-store-install-url",
            "prompt": shell_chrome_string("plugins.extension.urlPrompt", self.prefs.locale_id == "de")
        });
        if let Some(url) = url.as_deref() {
            request["url"] = serde_json::Value::String(url.to_string());
        }
        if self.install_extension_from_store(request).await? {
            self.note_shell_setting_command("os.installExtensionUrl", url.as_deref()).await?;
        }
        Ok(())
    }

    /// 📦 Installs an extension from a file.
    pub(super) async fn framework_install_extension_file(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let mut request = serde_json::json!({ "op": "extension-store-install-file" });
        if let Some(path) = action.args.as_ref().and_then(|args| args.get("path")).and_then(|value| value.as_str()).filter(|path| !path.is_empty()) {
            request["path"] = serde_json::Value::String(path.to_string());
        }
        if self.install_extension_from_store(request).await? {
            self.note_shell_setting_command("os.installExtensionFile", None).await?;
        }
        Ok(())
    }

    /// 🔛 Enables or disables an extension.
    pub(super) async fn framework_set_extension_enabled(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        let extension_id = action.args.as_ref().and_then(|args| args.get("extensionId")).and_then(|value| value.as_str()).map(ToOwned::to_owned);
        let enabled = action.args.as_ref().and_then(|args| args.get("enabled")).and_then(semio_framework_value::DslValue::as_bool).unwrap_or(true);
        if let Some(extension_id) = extension_id {
            if self.set_extension_enabled(&extension_id, enabled).await? {
                self.note_shell_setting_command(if enabled { "os.enableExtension" } else { "os.disableExtension" }, Some(&extension_id)).await?;
            }
        }
        Ok(())
    }

    /// 🚮 Uninstalls an extension.
    pub(super) async fn framework_uninstall_extension(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(extension_id) = action.args.as_ref().and_then(|args| args.get("extensionId")).and_then(|value| value.as_str()).map(ToOwned::to_owned) {
            if self.uninstall_extension(&extension_id).await? {
                self.note_shell_setting_command("os.uninstallExtension", Some(&extension_id)).await?;
            }
        }
        Ok(())
    }

    /// 💬 Stores the chat draft.
    pub(super) async fn framework_set_chat_draft(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(value) = action.args.as_ref().and_then(|args| args.get("value")).and_then(|v| v.as_str()) {
            self.directory.agent_chat_draft = value.to_string();
        }
        Ok(())
    }

    /// 📨 Sends the chat draft.
    pub(super) async fn framework_send_chat_draft(&mut self) -> Result<(), String> {
        self.directory.send_agent_chat_draft(&mut self.chrome);
        Ok(())
    }

    /// 🛑 Cancels a running tool call.
    pub(super) async fn framework_cancel_tool_call(&mut self, action: &ActionDescriptor) -> Result<(), String> {
        if let Some(invocation_id) = action.args.as_ref().and_then(|args| args.get("invocationId")).and_then(|value| value.as_str()).map(ToOwned::to_owned) {
            self.chrome.cancel_agent_tool_call(&invocation_id);
        }
        Ok(())
    }
}
