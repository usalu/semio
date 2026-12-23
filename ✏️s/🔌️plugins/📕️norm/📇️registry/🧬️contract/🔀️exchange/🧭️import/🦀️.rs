//! 🧭️ An imported document as one edit: the typed mutations of the norm's edit rules that turn the current document into the imported one.

use semio_framework_value::{DslValue, FromValue, ToValue};

/// 🧾️ The mutations of one import and the fields they could not reach.
#[derive(Debug)]
pub struct ImportPlan<M> {
    pub mutations: Vec<M>,
    pub unreached: Vec<String>,
}

/// 🧩️ One change of the value tree the edit rules can resolve.
#[derive(Clone, Debug)]
pub enum Change {
    Set { path: String, value: DslValue },
    Insert { path: String, index: usize, value: DslValue },
    Remove { path: String, index: usize },
}

/// 🧭️ Plans the import of `imported` over `current`. `step` resolves one change through the norm's edit rules against the document as it then stands and returns the mutations with the document they lead to.
pub fn plan_import<D, M>(current: &D, imported: &D, mut step: impl FnMut(&D, &Change) -> Result<(Vec<M>, D), String>) -> ImportPlan<M>
where
    D: Clone + PartialEq + ToValue + FromValue,
{
    let mut plan = ImportPlan { mutations: Vec::new(), unreached: Vec::new() };
    let mut document = current.clone();
    walk(&current.to_value(), &imported.to_value(), "", &mut document, &mut plan, &mut step);
    if plan.unreached.is_empty() && document != *imported {
        differences(&document.to_value(), &imported.to_value(), "", &mut plan.unreached);
    }
    plan
}

fn apply<D, M>(change: Change, document: &mut D, plan: &mut ImportPlan<M>, step: &mut impl FnMut(&D, &Change) -> Result<(Vec<M>, D), String>) -> Result<(), String> {
    let (mutations, next) = step(document, &change)?;
    plan.mutations.extend(mutations);
    *document = next;
    Ok(())
}

fn joined(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.to_string()
    } else {
        format!("{path}.{key}")
    }
}

fn walk<D, M>(from: &DslValue, to: &DslValue, path: &str, document: &mut D, plan: &mut ImportPlan<M>, step: &mut impl FnMut(&D, &Change) -> Result<(Vec<M>, D), String>) {
    if from == to {
        return;
    }
    if !path.is_empty() && !matches!((from, to), (DslValue::Array(_), DslValue::Array(_))) {
        if apply(Change::Set { path: path.to_string(), value: to.clone() }, document, plan, step).is_ok() {
            return;
        }
    }
    match (from, to) {
        (DslValue::Object(_), DslValue::Object(entries)) => {
            for (key, value) in entries {
                walk(&from[key.as_str()], value, &joined(path, key), document, plan, step);
            }
        }
        (DslValue::Array(old), DslValue::Array(new)) => {
            if let Err(reason) = replace_rows(path, old, new, document, plan, step) {
                plan.unreached.push(format!("{path}: {reason}"));
            }
        }
        _ => plan.unreached.push(path.to_string()),
    }
}

/// 🔁️ Keeps the leading rows both lists share, removes the rest from the end and inserts the imported ones.
fn replace_rows<D, M>(path: &str, old: &[DslValue], new: &[DslValue], document: &mut D, plan: &mut ImportPlan<M>, step: &mut impl FnMut(&D, &Change) -> Result<(Vec<M>, D), String>) -> Result<(), String> {
    let shared = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    for index in (shared..old.len()).rev() {
        apply(Change::Remove { path: path.to_string(), index }, document, plan, step)?;
    }
    for (index, row) in new.iter().enumerate().skip(shared) {
        apply(Change::Insert { path: path.to_string(), index, value: row.clone() }, document, plan, step)?;
    }
    Ok(())
}

fn differences(left: &DslValue, right: &DslValue, path: &str, out: &mut Vec<String>) {
    match (left, right) {
        _ if left == right => {}
        (DslValue::Object(_), DslValue::Object(entries)) => entries.iter().for_each(|(key, value)| differences(&left[key.as_str()], value, &joined(path, key), out)),
        (DslValue::Array(a), DslValue::Array(b)) if a.len() == b.len() => a.iter().zip(b).enumerate().for_each(|(index, (a, b))| differences(a, b, &format!("{path}[{index}]"), out)),
        _ => out.push(path.to_string()),
    }
}
