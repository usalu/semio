use super::*;
use serde_json::{json, Value};

#[test]
fn platform_projection_keeps_darwin_parent_off_other_hosts() {
    let rows: Value = serde_json::from_str(include_str!("🧫️fixtures/platform-projection.json")).unwrap();
    let policy = document(include_str!("../🔣️policy.json"));
    let baseline = RepositoryBudget::project_for_platform(&policy, "linux", &|| false).unwrap();
    for row in rows.as_array().unwrap() {
        let platform = row["platform"].as_str().unwrap();
        let ledger = RepositoryBudget::project_for_platform(&policy, platform, &|| false).unwrap();
        assert_eq!(ledger.partitions.contains_key("darwinCompilerParent"), row["includesParent"].as_bool().unwrap(), "{row}");
        assert_eq!(ledger.partitions.len(), row["partitionCount"].as_u64().unwrap() as usize, "{row}");
        assert_eq!(ledger.partition_bytes - baseline.partition_bytes, row["extraBytes"].as_u64().unwrap(), "{row}");
        let roster: Vec<_> = RepositoryBudget::partition_directories_for_platform(platform).collect();
        assert!(!roster.iter().any(|(id, _)| *id == "darwinCompilerParent"), "{row}");
        assert_eq!(roster.len(), ledger.partitions.len() - usize::from(row["includesParent"].as_bool().unwrap()), "{row}");
    }
}

#[test]
fn darwin_compiler_parent_lives_below_the_short_root_not_the_checkout() {
    let policy: Value = serde_json::from_str(include_str!("../🔣️policy.json")).unwrap();
    let parent = &policy["partitions"]["darwinCompilerParent"];
    assert_eq!(parent["placement"].as_str(), Some("short-root"));
    assert_eq!(parent["directory"].as_str(), Some("x/p"));
    for (id, row) in policy["partitions"].as_object().unwrap() {
        if id == "darwinCompilerParent" { continue; }
        assert!(row["placement"].is_null(), "{id}");
        assert!(!row["directory"].as_str().unwrap().starts_with("x/"), "{id}");
    }
    assert!(RepositoryBudget::partition_directories_for_platform("macos").all(|(_, directory)| directory.starts_with(".cache/b/")));
}

#[test]
fn published_policy_funds_all_partitions() {
    let ledger = RepositoryBudget::read(include_str!("../🔣️policy.json"), &|| false).unwrap();
    assert_eq!(ledger.partitions.len(), if std::env::consts::OS == "macos" { 10 } else { 9 });
    assert_eq!(ledger.partitions["leases"].filesystem_bytes, 66_060_288);
    assert_eq!(ledger.partition_bytes + ledger.maximum_control_bytes + ledger.headroom_bytes, ledger.maximum_bytes);
}

#[test]
fn directory_ledger_matches_portable_vectors() {
    let cases: Value = serde_json::from_str(include_str!("🧫️fixtures/budget-reader.json")).unwrap();
    for row in cases["cases"].as_array().unwrap() {
        let mut policy: Value = serde_json::from_str(include_str!("../🔣️policy.json")).unwrap();
        for pair in row["set"].as_array().unwrap() {
            let mut slot = &mut policy;
            for part in pair[0].as_str().unwrap().split('.') { slot = &mut slot[part]; }
            *slot = pair[1].clone();
        }
        let result = RepositoryBudget::project_for_platform(&document(&policy.to_string()), "linux", &|| false);
        assert_eq!(result.is_ok(), row["accepted"].as_bool().unwrap(), "{row}");
        let Ok(ledger) = result else { continue; };
        let mut actual = json!({"maximumBytes": ledger.maximum_bytes, "maximumControlBytes": ledger.maximum_control_bytes,
            "partitionBytes": ledger.partition_bytes, "headroomBytes": ledger.headroom_bytes});
        for (id, part) in ledger.partitions {
            for (key, value) in [("directory", json!(part.directory)), ("capacityBytes", json!(part.capacity_bytes)),
                ("filesystemBytes", json!(part.filesystem_bytes)),
                ("maximumLogicalBytes", json!(part.maximum_logical_bytes)), ("maximumArtifactBytes", json!(part.maximum_artifact_bytes))] {
                actual[format!("{id}.{key}")] = value;
            }
        }
        let mut expected = cases["base"].clone();
        for (name, value) in row["expectedChanges"].as_object().unwrap() { expected[name] = value.clone(); }
        assert_eq!(actual, expected, "{row}");
    }
}

#[test]
fn published_sizes_preserve_budget_headroom_and_per_partition_fallback() {
    let authored = RepositoryBudget::read(include_str!("../🔣️policy.json"), &|| false).unwrap();
    let mut capacities: BTreeMap<_,_> = authored.partitions.iter().map(|(id,row)| (id.clone(),row.capacity_bytes)).collect();
    capacities.insert("graph".into(), 12 << 30);
    capacities.insert("leases".into(), 32 << 20);
    let ledger = RepositoryBudget::for_existing_partitions(&capacities, &|| false).unwrap();
    assert_eq!(ledger.partitions["graph"].capacity_bytes, 12 << 30);
    let leases = &ledger.partitions["leases"];
    assert_eq!((leases.capacity_bytes, leases.filesystem_bytes, leases.maximum_logical_bytes), (32 << 20, (32 << 20) - (1 << 20), authored.partitions["leases"].maximum_logical_bytes - (32 << 20)));
    assert_eq!(ledger.headroom_bytes, authored.headroom_bytes);
    capacities.remove("products");
    let without = RepositoryBudget::for_existing_partitions(&capacities, &|| false).unwrap();
    assert_eq!(without.partitions["products"], authored.partitions["products"]);
    assert_eq!(without.partitions["graph"].capacity_bytes, 12 << 30);
    capacities.insert("unknown".into(), 64 << 20);
    assert_eq!(RepositoryBudget::for_existing_partitions(&capacities, &|| false), Err(BudgetError::Invalid));
    capacities.remove("unknown");
    let mut essentials: Vec<_> = RepositoryBudget::essential_partitions().collect();
    essentials.sort();
    assert_eq!(essentials, ["leases", "rust"]);
    for essential in RepositoryBudget::essential_partitions() {
        let mut missing = capacities.clone();
        missing.remove(essential);
        assert_eq!(RepositoryBudget::for_existing_partitions(&missing, &|| false), Err(BudgetError::Invalid), "{essential}");
    }
}

#[test]
fn existing_partition_offsets_preserve_each_observed_size() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/existing-partitions.json")).unwrap();
    let source = fixture["policy"].to_string();
    let policy = document(&source);
    let observed: BTreeMap<String, u64> = serde_json::from_value(fixture["observed"].clone()).unwrap();

    let authored = RepositoryBudget::read(&source, &|| false).unwrap();
    let ledger = RepositoryBudget::project_existing(&policy, &observed, &|| false).unwrap();
    assert_eq!(ledger.maximum_bytes, authored.maximum_bytes);
    assert_eq!(ledger.partition_bytes, fixture["expected"]["partitionBytes"].as_u64().unwrap());
    assert_eq!(ledger.headroom_bytes, fixture["expected"]["headroomBytes"].as_u64().unwrap());
    for (id, capacity) in fixture["expected"]["capacities"].as_object().unwrap() {
        assert_eq!(ledger.partitions[id].capacity_bytes, capacity.as_u64().unwrap(), "{id}");
    }

    let mut missing = observed.clone();
    missing.remove("leases");
    assert_eq!(RepositoryBudget::project_existing(&policy, &missing, &|| false), Err(BudgetError::Invalid));
    assert_eq!(RepositoryBudget::project_existing(&policy, &observed, &|| true), Err(BudgetError::Cancelled));
    let mut invalid = fixture["policy"].clone();
    invalid.as_object_mut().unwrap().remove("hostFloor");
    assert_eq!(RepositoryBudget::project_existing(&document(&invalid.to_string()), &observed, &|| false), Err(BudgetError::Invalid));
}
