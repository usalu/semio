//! 🧪 Checks local input custody and selected target admission for retained Cargo.

use super::*;
use serde_json::{Value,json};

#[test]
fn metadata_must_name_all_local_inputs_and_the_exact_test_target() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("retained-test-scope.json")).unwrap();
    let request = RetainedTest {
        source: Path::new("held"), digest: "", manifest: "Cargo.toml",
        packages: vec!["app"], target: Target::Library, filters: &["one"],
    };
    for row in rows {
        let dependency = row["dependency"].as_str().unwrap();
        let vector = |key: &str, fallback: Value| row.get(key).cloned().unwrap_or(fallback);
        let metadata: Metadata = serde_json::from_value(json!({
            "workspace_root":"held","workspace_members":vector("workspaceMembers", json!(["app"])),
            "packages":[
                {"id":"app","name":"app","source":null,"manifest_path":"held/Cargo.toml",
                 "targets":[{"name":"app","kind":[row["kind"]],"test":row["test"],"src_path":"held/src/lib.rs"}]},
                {"id":vector("dependencyId", json!("dependency")),"name":vector("dependencyName", json!("dependency")),"source":row["source"],"manifest_path":format!("{dependency}/Cargo.toml"),
                 "targets":[{"name":"dependency","kind":["lib"],"test":true,"src_path":format!("{dependency}/src/lib.rs")}]}
            ],
            "resolve":{"nodes":vector("resolution", json!(["app", "dependency"])).as_array().unwrap().iter().map(|id| json!({"id":id})).collect::<Vec<_>>()},
        })).unwrap();
        let result = admit_packages(&request, &metadata, |path| path.starts_with("held"), &|| false);
        assert_eq!(result.is_ok(), row["accepted"].as_bool().unwrap(), "{}", row["case"]);
    }
}
