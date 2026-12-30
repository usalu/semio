//! 📑️ The shared closure groups of the project that owns the script providers.
//! Oracle: `sharedClosureGroupReaders` in the late mode; cases: `script-providers.json`.

use serde_json::{json, Map, Value};

/// 🗂️ The designation the policy tables are written against.
pub const DESIGNATION: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🔣️.json";

/// 📛️ The group name and recipe of every declared provider view and tool closure.
pub fn groups(designation: &Value, policy: &Value) -> Vec<(String, Value)> {
    let part = |table: &Value, key: &str| table[key].as_str().unwrap_or_default().to_owned();
    let entries = |value: &Value| value.as_object().into_iter().flatten().map(|(key, row)| (key.clone(), row.clone())).collect::<Vec<_>>();
    let separator = part(&policy["group"], "separator");
    let mut found = Vec::new();
    for (port, _) in entries(&designation["providers"]) {
        for (view, _) in entries(&policy["views"]) {
            found.push((format!("{}{port}{separator}{view}", part(&policy["group"], "prefix")), json!({"fn": "script-provider", "port": port, "view": view})));
        }
    }
    for (name, tool) in entries(&policy["tools"]["closures"]) {
        let view = part(&tool, "view");
        found.push((format!("{}{name}{separator}{view}", part(&policy["tools"], "prefix")), json!({"fn": "tool-closure", "name": name, "view": view})));
    }
    found
}

/// 🔐️ Refuses a project that designates another file than the library's.
pub fn designated(root: &str, declared: &str) -> Result<(), String> {
    if super::precision::normalize(&format!("{root}/{declared}")) == DESIGNATION {
        Ok(())
    } else {
        Err(format!("closure.provider-designation-differs: {declared}"))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    #[test]
    fn the_shared_case_names_every_provider_and_tool_group() {
        let case: Value = serde_json::from_str(include_str!("script-providers.json")).unwrap();
        let groups = super::groups(&case["designation"], &case["policy"]);
        let mut found: Vec<Value> = groups.into_iter().map(|(name, recipe)| serde_json::json!([name, recipe])).collect();
        found.sort_by_key(|row| row[0].as_str().map(str::to_owned));
        assert_eq!(Value::Array(found), case["expected"]);
        for row in case["designations"].as_array().unwrap() {
            assert_eq!(super::designated(row["root"].as_str().unwrap(), row["declared"].as_str().unwrap()).is_ok(), row["admitted"] == true, "{row}");
        }
    }
}
