use super::*;
use semio_os_kernel::os_directory::schema::native_plugin_roster::NativePluginDependencyV1;

#[test]
fn native_hub_group_plans_portable_source_bound_cases() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in cases {
        let strings = |key: &str| serde_json::from_value::<Vec<String>>(case[key].clone()).unwrap();
        let packages: Vec<_> = case["nodes"].as_array().unwrap().iter().map(|node| NativePluginPackageV1 {
            plugin_id: node["id"].as_str().unwrap().into(),
            package_id: format!("semio:{}", node["id"].as_str().unwrap()),
            version: node["version"].as_str().unwrap().into(),
            component_sha256: "11".repeat(32), descriptor_sha256: "22".repeat(32), receipt_sha256: "33".repeat(32),
            dependencies: node["deps"].as_array().unwrap().iter().map(|dep| NativePluginDependencyV1 { plugin_id: dep[0].as_str().unwrap().into(), version: dep[1].as_str().unwrap().into() }).collect(),
            tags: Vec::new(),
        }).collect();
        let roster = NativePluginRosterV1::new(packages);
        let residents: Vec<_> = case["resident"].as_array().unwrap().iter().map(|row| {
            let mut package = roster.packages.iter().find(|p| p.plugin_id == row[0].as_str().unwrap()).unwrap().clone();
            if row[1] == "rotated" { package.component_sha256 = "44".repeat(32); }
            package
        }).collect();
        let actual = plan_native_hub_group_acquisition(&roster, &strings("selected"), &residents, &strings("foreign").into_iter().collect(), &strings("suppressed").into_iter().collect(), case["reload"].as_bool().unwrap());
        assert_eq!(actual.qualified_roots, strings("roots"), "{}", case["name"]);
        assert_eq!(actual.closure, strings("closure"), "{}", case["name"]);
        assert_eq!(actual.stage, strings("stage"), "{}", case["name"]);
        assert_eq!(actual.refused_roots, strings("refused"), "{}", case["name"]);
    }
}

#[test]
fn corrupt_roster_and_duplicate_residents_refuse_every_root() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let package = NativePluginPackageV1 { plugin_id: "a".into(), package_id: "semio:a".into(), version: "1.0.0".into(), component_sha256: "11".repeat(32), descriptor_sha256: "22".repeat(32), receipt_sha256: "33".repeat(32), dependencies: Vec::new(), tags: Vec::new() };
    let mut roster = NativePluginRosterV1::new(vec![package.clone()]);
    let ids = vec!["a".to_string()];
    assert!(!cases.is_empty());
    assert_eq!(plan_native_hub_group_acquisition(&roster, &ids, &[package.clone(), package], &BTreeSet::new(), &BTreeSet::new(), false).refused_roots, ids);
    roster.identity = "00".repeat(32);
    assert_eq!(plan_native_hub_group_acquisition(&roster, &ids, &[], &BTreeSet::new(), &BTreeSet::new(), false).refused_roots, ids);
}
