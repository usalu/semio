//! 📐️ What an artifact's declared schemas say about it: the members of its snapshot and the typed mutations it takes.
//! Nothing is read from a document's content.
//! @see `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗿️artifact-access`

use semio_framework_value::{DslValue, ToValue};

const MAXIMUM_REFERENCES: usize = 8;

fn parse(source: &str) -> Option<DslValue> {
    semio_framework_pack_json::from_json_str(source, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()
}

fn text(value: &str) -> DslValue {
    DslValue::String(value.to_string())
}

fn object<const N: usize>(entries: [(&str, DslValue); N]) -> DslValue {
    DslValue::object(entries.into_iter().map(|(key, value)| (key.to_string(), value)))
}

fn member_type(mut property: DslValue, resolve: &dyn Fn(&str) -> Option<DslValue>) -> String {
    for _ in 0..MAXIMUM_REFERENCES {
        let Some(reference) = property.get("$ref").and_then(DslValue::as_str).map(str::to_string) else { break };
        let (document, pointer) = reference.split_once('#').unwrap_or((reference.as_str(), ""));
        let target = pointer.split('/').filter(|segment| !segment.is_empty()).try_fold(resolve(document), |node, segment| Some(node?.get(segment).cloned()));
        let Some(Some(target)) = target else { break };
        property = target;
    }
    let declared = property.get("type");
    let named = declared.and_then(DslValue::as_str).or_else(|| declared.and_then(DslValue::as_array).and_then(|types| types.iter().filter_map(DslValue::as_str).find(|name| *name != "null")));
    named.unwrap_or(if property.get("enum").is_some() || property.get("const").is_some() { "string" } else { "any" }).to_string()
}

/// 🧾️ `[{name, type}]` for the properties of a declared snapshot schema, following `$ref` through `resolve`.
pub fn snapshot_members_v1(snapshot_schema: &str, resolve: &dyn Fn(&str) -> Option<DslValue>) -> DslValue {
    let properties = parse(snapshot_schema).and_then(|schema| schema.get("properties").cloned());
    let members = properties.as_ref().and_then(DslValue::as_object).map(|entries| entries.iter().map(|(name, property)| object([("name", text(name)), ("type", text(&member_type(property.clone(), resolve)))])).collect()).unwrap_or_default();
    DslValue::Array(members)
}

/// 🌍️ The label a mutation declares under its payload schema's `x-semio-ui.label`, else its `en` display name.
pub fn mutation_label_v1(payload_schema: Option<&str>, display_name: &str) -> DslValue {
    payload_schema.and_then(parse).and_then(|schema| schema.get("x-semio-ui").and_then(|ui| ui.get("label")).cloned()).unwrap_or_else(|| object([("en", text(display_name))]))
}

/// 🌱️ `[{name, type, mutation, argument}]` for the members a snapshot schema declares settable at creation under
/// `x-semio-create`, typed like `snapshot_members_v1`.
pub fn creatable_members_v1(snapshot_schema: &str, resolve: &dyn Fn(&str) -> Option<DslValue>) -> DslValue {
    let properties = parse(snapshot_schema).and_then(|schema| schema.get("properties").cloned());
    let initial = properties.as_ref().and_then(DslValue::as_object).map(|entries| {
        entries
            .iter()
            .filter_map(|(name, property)| {
                let create = property.get("x-semio-create")?;
                Some(object([("name", text(name)), ("type", text(&member_type(property.clone(), resolve))), ("mutation", create.get("mutation")?.clone()), ("argument", create.get("argument")?.clone())]))
            })
            .collect()
    });
    DslValue::Array(initial.unwrap_or_default())
}

/// 🪆️ One composed child a description lists: its address in the parent, its kind and its mutation vocabulary.
pub struct ComposedMemberV1 {
    pub address: String,
    pub kind: String,
    pub descriptors: &'static [protocol::MutationLeafDescriptor],
    pub inputs: &'static [&'static str],
}

fn declared_members(kind: &str) -> (Vec<DslValue>, Vec<DslValue>) {
    let facets = semio_framework_schema_registry::with_artifact_schema_catalog(|all| all.iter().find(|descriptor| descriptor.id == kind).map(|descriptor| (descriptor.artifact.json_schema, descriptor.snapshot.json_schema)));
    let rows = |value: DslValue| value.as_array().map(<[DslValue]>::to_vec).unwrap_or_default();
    facets.map_or_else(Default::default, |(artifact, snapshot)| {
        let owner = parse(artifact);
        let resolve = |id: &str| owner.clone().filter(|owner| owner.get("$id").and_then(DslValue::as_str) == Some(id)).or_else(|| semio_framework::registered_input_schema_document(id));
        (rows(snapshot_members_v1(snapshot, &resolve)), rows(creatable_members_v1(snapshot, &resolve)))
    })
}

fn mutation_row(id: &str, display_name: &str, schema: Option<&str>) -> DslValue {
    let args = schema.and_then(|schema| semio_framework::mutation_input_defs(schema, &semio_framework::registered_input_schema_document).ok()).unwrap_or_default();
    let mut sources = Vec::new();
    if let Some(root) = schema.and_then(parse) {
        value_sources(&root, &mut sources);
    }
    let mut row = vec![("id".to_string(), text(id)), ("label".to_string(), mutation_label_v1(schema, display_name)), ("args".to_string(), ToValue::to_value(&args))];
    if !sources.is_empty() {
        row.push(("valueSources".to_string(), DslValue::object(sources)));
    }
    DslValue::object(row)
}

/// 📸️ Every `x-semio-ui.valueSource` below `node` as argument name and snapshot pointer: the document value a command form shows.
fn value_sources(node: &DslValue, sources: &mut Vec<(String, DslValue)>) {
    for (key, property) in node.get("properties").and_then(DslValue::as_object).unwrap_or_default() {
        if let Some(source) = property.get("x-semio-ui").and_then(|ui| ui.get("valueSource")) {
            if let Some(pointer) = source.get("snapshot") {
                sources.push((source.get("argument").and_then(DslValue::as_str).unwrap_or(key).to_string(), pointer.clone()));
            }
        }
        value_sources(property, sources);
    }
    for branch in node.get("oneOf").and_then(DslValue::as_array).unwrap_or_default() {
        value_sources(branch, sources);
    }
}

fn addressed(row: DslValue, address: &str, keys: &[&str]) -> DslValue {
    let entries = row.as_object().unwrap_or_default().iter().map(|(key, value)| match value.as_str().filter(|_| keys.contains(&key.as_str())) {
        Some(value) => (key.clone(), text(&format!("{address}/{value}"))),
        None => (key.clone(), value.clone()),
    });
    DslValue::object(entries)
}

/// 📖️ The description of the artifact kind `kind` whose program takes `Mu`, with every composed child's snapshot members
/// and mutations listed under its address.
pub fn describe_artifact_v1<P, Mu: protocol::SemanticMutation<P>>(kind: &str, composed: &[ComposedMemberV1]) -> DslValue {
    let (mut members, mut initial) = declared_members(kind);
    let mut mutations: Vec<DslValue> = Mu::kinds()
        .iter()
        .enumerate()
        .map(|(index, semantics)| {
            let name = Mu::DESCRIPTORS.iter().find(|descriptor| descriptor.semantic_kind == semantics.kind).map_or(semantics.kind, |descriptor| descriptor.display_name);
            mutation_row(semantics.kind, name, Mu::INPUT_SCHEMAS.get(index).copied())
        })
        .collect();
    for child in composed {
        let (child_members, child_initial) = declared_members(&child.kind);
        members.extend(child_members.into_iter().map(|row| addressed(row, &child.address, &["name"])));
        initial.extend(child_initial.into_iter().map(|row| addressed(row, &child.address, &["name", "mutation"])));
        mutations.extend(child.descriptors.iter().enumerate().map(|(index, descriptor)| mutation_row(&format!("{}/{}", child.address, descriptor.semantic_kind), descriptor.display_name, child.inputs.get(index).copied())));
    }
    object([("members", DslValue::Array(members)), ("initial", DslValue::Array(initial)), ("mutations", DslValue::Array(mutations))])
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
