//! 🗃️ Representation tags, authors, attributes, the meta description and compatibility rules as one editable line each.

use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_plugin_block::{BlockAttribute, BlockAuthor, BlockCompatibilityRule};

/// 🎛️ The metadata field names `patch-metadata` takes.
pub const TAG: &str = "tag";
pub const AUTHOR: &str = "author";
pub const ATTRIBUTE: &str = "attribute";
pub const META_DESCRIPTION: &str = "metaDescription";
pub const RULE: &str = "rule";

/// 👤️ `Name <email>`, or the name alone.
pub fn author_line(author: &BlockAuthor) -> String {
    author.email.as_ref().map_or_else(|| author.name.clone(), |email| format!("{} <{email}>", author.name))
}

/// 🔖️ `key=value`.
pub fn attribute_line(attribute: &BlockAttribute) -> String {
    format!("{}={}", attribute.key, attribute.value)
}

/// 🔗️ `source > target`, or `source <> target` when both ways.
pub fn rule_line(rule: &BlockCompatibilityRule) -> String {
    format!("{} {} {}", rule.source, if rule.bidirectional { "<>" } else { ">" }, rule.target)
}

fn parse_author(line: &str) -> Option<(String, Option<String>)> {
    let (name, email) = match line.split_once('<') {
        Some((name, rest)) => (name.trim(), Some(rest.trim().strip_suffix('>')?.trim())),
        None => (line, None),
    };
    (!name.is_empty()).then(|| (name.to_string(), email.filter(|email| !email.is_empty()).map(str::to_string)))
}

fn parse_attribute(line: &str) -> Option<(String, String)> {
    let (key, value) = line.split_once('=')?;
    (!key.trim().is_empty()).then(|| (key.trim().to_string(), value.trim().to_string()))
}

fn parse_rule(line: &str) -> Option<(String, String, bool)> {
    let (source, target, bidirectional) = match line.split_once("<>") {
        Some((source, target)) => (source, target, true),
        None => line.split_once('>').map(|(source, target)| (source, target, false))?,
    };
    let (source, target) = (source.trim(), target.trim());
    (!source.is_empty() && !target.is_empty() && !target.contains(['<', '>'])).then(|| (source.to_string(), target.to_string(), bidirectional))
}

/// 🩺️ Adds (`key` empty), replaces or removes (`value` empty) one row; `id` names the representation of a tag. `None` when the line cannot be read.
pub fn metadata_mutations(snapshot: &Block3dSnapshot, field: &str, id: &str, key: &str, value: &str) -> Option<Vec<Block3dMutation>> {
    let value = value.trim();
    match field {
        TAG => {
            use semio_s_artifact_block_3d_mut_representations_2::{add_representation_tag::add_representation_tag_at, remove_representation_tag::remove_representation_tag};
            let Some(representation) = snapshot.representations.iter().find(|representation| representation.id == id) else { return Some(Vec::new()) };
            let held = representation.tags.iter().position(|tag| tag == key);
            if value == key || (!value.is_empty() && representation.tags.iter().any(|tag| tag == value)) {
                return Some(Vec::new());
            }
            let removed = held.map(|_| remove_representation_tag(id.to_string(), key.to_string()));
            let at = u32::try_from(held.unwrap_or(representation.tags.len())).ok()?;
            let added = (!value.is_empty()).then(|| add_representation_tag_at(id.to_string(), value.to_string(), at));
            Some(removed.into_iter().chain(added).collect())
        }
        META_DESCRIPTION => Some((snapshot.meta.description != value).then(|| semio_s_artifact_block_3d_mut_meta::change_meta_description::change_meta_description(value.to_string())).into_iter().collect()),
        AUTHOR => {
            use semio_s_artifact_block_3d_mut_meta::{add_author::add_author_at, remove_author::remove_author};
            let held = snapshot.authors.iter().position(|author| author.id == key);
            let parsed = if value.is_empty() { None } else { Some(parse_author(value)?) };
            if held.is_some_and(|index| parsed.as_ref().is_some_and(|(name, email)| snapshot.authors[index].name == *name && snapshot.authors[index].email == *email)) {
                return Some(Vec::new());
            }
            let added = match parsed {
                Some((name, email)) => {
                    let id = held.map_or_else(|| semio_s_artifact_block_3d_schema::next_id(snapshot.authors.iter().map(|author| author.id.as_str()), "author-"), |_| key.to_string());
                    Some(add_author_at(BlockAuthor { id, name, email }, u32::try_from(held.unwrap_or(snapshot.authors.len())).ok()?))
                }
                None => None,
            };
            Some(held.map(|_| remove_author(key.to_string())).into_iter().chain(added).collect())
        }
        ATTRIBUTE => {
            use semio_s_artifact_block_3d_mut_meta::{add_attribute::add_attribute_at, remove_attribute::remove_attribute};
            let parsed = if value.is_empty() { None } else { Some(parse_attribute(value)?) };
            let target = if key.is_empty() { parsed.as_ref().map(|(name, _)| name.clone()).unwrap_or_default() } else { key.to_string() };
            let held = snapshot.attributes.iter().position(|attribute| attribute.key == target);
            if parsed.as_ref().is_some_and(|(name, _)| *name != target && snapshot.attributes.iter().any(|attribute| attribute.key == *name)) {
                return None;
            }
            if held.is_some_and(|index| parsed.as_ref().is_some_and(|(name, value)| snapshot.attributes[index].key == *name && snapshot.attributes[index].value == *value)) {
                return Some(Vec::new());
            }
            let added = match parsed {
                Some((name, value)) => Some(add_attribute_at(BlockAttribute { key: name, value, definition: held.and_then(|index| snapshot.attributes[index].definition.clone()) }, u32::try_from(held.unwrap_or(snapshot.attributes.len())).ok()?)),
                None => None,
            };
            Some(held.map(|_| remove_attribute(target)).into_iter().chain(added).collect())
        }
        RULE => {
            use semio_s_artifact_block_3d_mut_meta::{add_compatibility_rule::add_compatibility_rule_at, remove_compatibility_rule::remove_compatibility_rule};
            let held = snapshot.compatibility.iter().position(|rule| rule.id == key);
            let parsed = if value.is_empty() { None } else { Some(parse_rule(value)?) };
            if held.is_some_and(|index| parsed.as_ref().is_some_and(|(source, target, both)| { let rule = &snapshot.compatibility[index]; rule.source == *source && rule.target == *target && rule.bidirectional == *both })) {
                return Some(Vec::new());
            }
            let added = match parsed {
                Some((source, target, bidirectional)) => {
                    let id = held.map_or_else(|| semio_s_artifact_block_3d_schema::next_id(snapshot.compatibility.iter().map(|rule| rule.id.as_str()), "rule-"), |_| key.to_string());
                    Some(add_compatibility_rule_at(BlockCompatibilityRule { id, source, target, bidirectional }, u32::try_from(held.unwrap_or(snapshot.compatibility.len())).ok()?))
                }
                None => None,
            };
            Some(held.map(|_| remove_compatibility_rule(key.to_string())).into_iter().chain(added).collect())
        }
        _ => None,
    }
}
