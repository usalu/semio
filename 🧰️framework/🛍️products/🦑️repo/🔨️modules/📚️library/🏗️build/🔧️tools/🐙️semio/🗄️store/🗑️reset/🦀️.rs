use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::LazyLock;

static CONTRACT: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("🔣️.json")).expect("Semio reset law"));

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    version: Value,
    operation: String,
    rows: Vec<Row>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    path: String,
    kind: Kind,
}

#[derive(Copy, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
enum Kind {
    Directory,
    ReadOnlyDirectory,
    Leaf,
}

/// 📋️ Plans permissions and removals from the Original's bounded Products census.
pub fn project(source: &str, _: i32, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, i32> {
    let check = || if cancelled() { Err(130) } else { Ok(()) };
    check()?;
    let request: Request = serde_json::from_str(source).map_err(|_| 2)?;
    let policy = &CONTRACT["definitions"]["Policy"]["const"];
    let namespaces = policy["namespaces"].as_array().expect("namespaces");
    let maximum_entries = policy["maximumEntries"].as_u64().expect("entry bound") as usize;
    let maximum_path = policy["maximumPath"].as_u64().expect("path bound") as usize;
    if request.version.as_f64() != Some(1.0)
        || request.operation != "semio-products-reset-plan"
        || request.rows.len() > maximum_entries
    {
        return Err(2);
    }

    let mut census = BTreeMap::new();
    let mut levels = vec![Vec::new(); maximum_path];
    let mut permissions = vec![Vec::new(); maximum_path];
    for (index, row) in request.rows.iter().enumerate() {
        check()?;
        let path = row.path.as_str();
        let mut parts = path.split('/');
        let namespace = parts.next().ok_or(2)?;
        if path.encode_utf16().count() > maximum_path
            || !namespaces.iter().any(|name| name.as_str() == Some(namespace))
            || path.chars().any(|character| matches!(character, '\\' | ':' | '\u{fffd}' | '\0'..='\u{1f}'))
        {
            return Err(2);
        }
        let mut depth = 0;
        for name in parts {
            if matches!(name, "" | "." | "..") {
                return Err(2);
            }
            depth += 1;
        }
        if census.insert(path, row.kind).is_some() {
            return Err(2);
        }
        levels[depth].push(index);
        if row.kind == Kind::ReadOnlyDirectory {
            permissions[depth].push(index);
        }
    }
    for path in census.keys() {
        check()?;
        if let Some((parent, _)) = path.rsplit_once('/') {
            if !matches!(census.get(parent), Some(Kind::Directory | Kind::ReadOnlyDirectory)) {
                return Err(2);
            }
        }
    }

    let remove: Vec<_> = levels.into_iter().rev().flatten().collect();
    let permissions: Vec<_> = permissions.into_iter().flatten().collect();
    check()?;
    serde_json::to_vec(&json!({"version":1,"plan":{"permissions":permissions,"remove":remove}}))
        .map_err(|_| 1)
}

#[cfg(test)]
#[test]
fn shared_inventory_plan_and_cancellation() {
    use std::cell::Cell;
    let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let request = row["request"].to_string();
        let result = project(&request, 75, &|| false);
        if let Some(expected) = row.get("plan") {
            let actual: Value = serde_json::from_slice(&result.unwrap()).unwrap();
            assert_eq!(actual["plan"], *expected, "{}", row["name"]);
        } else {
            assert_eq!(result, Err(2), "{}", row["name"]);
        }
        assert_eq!(project(&request, 75, &|| true), Err(130));
    }
    let request = fixture["cases"][1]["request"].to_string();
    for after in 1usize..16 {
        let remaining = Cell::new(after);
        assert_eq!(project(&request, 75, &|| {
            let count = remaining.get();
            remaining.set(count.saturating_sub(1));
            count == 0
        }), Err(130), "checkpoint {after}");
    }
}
