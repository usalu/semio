//! 🔎 Checks that every command in the build catalogue has an MCP exposure decision.

use std::collections::BTreeSet;

pub(super) fn missing<'a, S: IntoIterator<Item = &'a str>>(
    operations: impl IntoIterator<Item = (&'a str, S)>, covered: &BTreeSet<(&str, &str)>,
) -> Vec<String> {
    let mut missing = Vec::new();
    for (name, children) in operations {
        if covered.contains(&(name, "")) { continue; }
        let mut children = children.into_iter().peekable();
        if children.peek().is_none() { missing.push(name.to_owned()); }
        for child in children {
            if !covered.contains(&(name, child)) { missing.push(format!("{name} {child}")); }
        }
    }
    missing
}

#[cfg(test)]
#[path = "documents.rs"]
mod documents;
