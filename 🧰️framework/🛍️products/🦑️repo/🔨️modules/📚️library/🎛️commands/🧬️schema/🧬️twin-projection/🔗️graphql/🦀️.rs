//! 🔗️ Renders the GraphQL twin of a schema module by extending the framework's type renderer: one type per record the schema keeps in GraphQL and the `JSON` scalar once.
//! @see 🔗️graphql/🟦️.ts

use crate::json::{is_space, is_word, Json};
use crate::model::{aggregate_members, without_meta_properties, without_tag, Index, SchemaModule};
use crate::type_render::render_graphql;
use std::collections::HashSet;

/// 🏷️ True when the schema keeps a record out of GraphQL (`x-semio-formats` without `🔗️graphql`).
pub fn kept_in_graphql(node: &Json) -> bool {
    node.get("x-semio-formats").and_then(Json::as_array).is_none_or(|formats| formats.iter().any(|format| format.as_str() == Some("🔗️graphql")))
}

fn without_json_scalar(text: &str) -> &str {
    match text.strip_prefix("scalar JSON\n") { Some(rest) => rest.trim_start_matches('\n'), None => text }
}

fn contains_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| !text[..at].chars().next_back().is_some_and(is_word) && !text[at + word.len()..].chars().next().is_some_and(is_word))
}

fn take_scalars(block: &str, scalars: &mut Vec<String>) -> String {
    let mut rest = block;
    let mut line_start = true;
    let mut output = String::with_capacity(block.len());
    while !rest.is_empty() {
        if line_start {
            if let Some(name) = ["UInt32", "UInt64", "Int64"].iter().find(|name| rest.starts_with(&format!("scalar {name}"))) {
                if !scalars.iter().any(|known| known == name) { scalars.push((*name).to_owned()); }
                let after = &rest[7 + name.len()..];
                let trimmed = after.trim_start_matches('\n');
                line_start = trimmed.len() != after.len();
                rest = trimmed;
                continue;
            }
        }
        let character = rest.chars().next().unwrap_or('\n');
        output.push(character);
        line_start = crate::json::is_line_end(character);
        rest = &rest[character.len_utf8()..];
    }
    output
}

/// 📝️ The generated GraphQL text of one module.
pub fn render_graphql_twin(module: &SchemaModule, index: &Index<'_>) -> String {
    let root = module.root_name();
    let taken: HashSet<String> = std::iter::once(root.clone()).chain(module.definitions.keys().cloned()).collect();
    let entries: Vec<(&str, &Json, bool)> = std::iter::once((root.as_str(), &module.schema, true)).chain(module.definitions.iter().filter(|(_, node)| kept_in_graphql(node)).map(|(key, node)| (key.as_str(), node, false))).collect();
    let aggregate = aggregate_members(module, index);
    let mut blocks: Vec<String> = Vec::new();
    for (name, node, is_root) in entries {
        if let (Some(members), true) = (&aggregate, is_root) {
            blocks.push(format!("union {name} = {}", members.iter().map(|member| member.type_name.as_str()).collect::<Vec<_>>().join(" | ")));
            for member in members {
                let prepared = without_meta_properties(&without_tag(&member.payload.schema));
                if let Some(text) = render_graphql(&member.type_name, &prepared, &|_| false) { blocks.push(without_json_scalar(&text).trim_end_matches(is_space).to_owned()); }
            }
            continue;
        }
        let prepared = without_meta_properties(node);
        if let Some(text) = render_graphql(name, &prepared, &|candidate| taken.contains(candidate) && candidate != name) { blocks.push(without_json_scalar(&text).trim_end_matches(is_space).to_owned()); }
    }
    let mut scalars: Vec<String> = Vec::new();
    let bodies: Vec<String> = blocks.iter().map(|block| take_scalars(block, &mut scalars)).collect();
    if bodies.iter().any(|block| contains_word(block, "JSON")) && !scalars.iter().any(|known| known == "JSON") { scalars.push("JSON".to_owned()); }
    let mut lines: Vec<String> = scalars.iter().flat_map(|name| [format!("scalar {name}"), String::new()]).collect();
    lines.extend(bodies);
    lines.push(String::new());
    lines.join("\n")
}
