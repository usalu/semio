//! 🕵️ The read audit of all units of one document within seconds: instead of one evaluation per unit and leaf, every leaf a unit does not declare is changed together with the others of its group.

use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use semio_s_plugin_norm_compliance::incremental_evaluation::CheckUnit;
use serde_json::Value;

/// 🧺️ Leaf `n` of the document belongs to group `n % GROUPS`; more than one group keeps a change from hiding behind another.
const GROUPS: usize = 8;

fn leaves(value: &Value, path: &mut Vec<String>, out: &mut Vec<Vec<String>>) {
    let mut child = |key: String, value: &Value| {
        path.push(key);
        leaves(value, path, out);
        path.pop();
    };
    match value {
        Value::Object(fields) => fields.iter().for_each(|(key, value)| child(key.clone(), value)),
        Value::Array(rows) => rows.iter().enumerate().for_each(|(index, value)| child(index.to_string(), value)),
        _ => out.push(path.clone()),
    }
}

fn change(tree: &mut Value, leaf: &[String]) {
    let found = leaf.iter().fold(tree, |value, key| match value {
        Value::Array(rows) => &mut rows[key.parse::<usize>().expect("row index")],
        fields => &mut fields[key.as_str()],
    });
    *found = match &*found {
        Value::Bool(flag) => Value::Bool(!flag),
        Value::String(text) => Value::String(format!("{text}~")),
        Value::Number(number) => number.as_u64().map_or_else(|| Value::from(number.as_f64().expect("number") + 1.0), |whole| Value::from(whole + 1)),
        other => other.clone(),
    };
}

fn changed<'l>(tree: &Value, leaves: impl Iterator<Item = &'l Vec<String>>) -> Option<En1993Snapshot> {
    let mut tree = tree.clone();
    leaves.for_each(|leaf| change(&mut tree, leaf));
    serde_json::from_value(tree).ok()
}

/// 🕵️ Every leaf whose change alters the result of a unit that does not declare it, as `unit: leaf`; a leaf that no other value fits (a stored choice) is left to the test of the choices.
pub fn undeclared_reads(units: &[CheckUnit<En1993Snapshot>], document: &En1993Snapshot) -> Vec<String> {
    let tree = serde_json::to_value(document).expect("document");
    let mut all = Vec::new();
    leaves(&tree, &mut Vec::new(), &mut all);
    all.retain(|leaf| changed(&tree, std::iter::once(leaf)).is_some());
    assert!(all.len() > 100, "{} leaves", all.len());
    let mut found = Vec::new();
    for unit in units {
        let known = unit.execute(document);
        let alters = |leaves: &[&Vec<String>]| unit.execute(&changed(&tree, leaves.iter().copied()).expect("changed document")) != known;
        for group in 0..GROUPS {
            let outside: Vec<&Vec<String>> = all.iter().enumerate().filter(|(index, leaf)| index % GROUPS == group && !unit.reads.covers(&leaf.join("."))).map(|(_, leaf)| leaf).collect();
            if outside.is_empty() || !alters(&outside) {
                continue;
            }
            let single: Vec<String> = outside.iter().filter(|leaf| alters(&[**leaf])).map(|leaf| format!("{:?}: {}", unit.id, leaf.join("."))).collect();
            found.extend(if single.is_empty() { vec![format!("{:?}: several leaves of group {group} together", unit.id)] } else { single });
        }
    }
    found
}
