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

/// 📖️ The description of the artifact kind `kind` whose program takes `Mu`.
pub fn describe_artifact_v1<P, Mu: protocol::SemanticMutation<P>>(kind: &str) -> DslValue {
    let facets = semio_framework_schema_registry::with_artifact_schema_catalog(|all| all.iter().find(|descriptor| descriptor.id == kind).map(|descriptor| (descriptor.artifact.json_schema, descriptor.snapshot.json_schema)));
    let (members, initial) = facets.map_or((DslValue::Array(Vec::new()), DslValue::Array(Vec::new())), |(artifact, snapshot)| {
        let owner = parse(artifact);
        let resolve = |id: &str| owner.clone().filter(|owner| owner.get("$id").and_then(DslValue::as_str) == Some(id)).or_else(|| semio_framework::registered_input_schema_document(id));
        (snapshot_members_v1(snapshot, &resolve), creatable_members_v1(snapshot, &resolve))
    });
    let mutations = Mu::kinds()
        .iter()
        .enumerate()
        .map(|(index, semantics)| {
            let name = Mu::DESCRIPTORS.iter().find(|descriptor| descriptor.semantic_kind == semantics.kind).map_or(semantics.kind, |descriptor| descriptor.display_name);
            let schema = Mu::INPUT_SCHEMAS.get(index).copied();
            let args = schema.and_then(|schema| semio_framework::mutation_input_defs(schema, &semio_framework::registered_input_schema_document).ok()).unwrap_or_default();
            object([("id", text(semantics.kind)), ("label", mutation_label_v1(schema, name)), ("args", ToValue::to_value(&args))])
        })
        .collect();
    object([("members", members), ("initial", initial), ("mutations", DslValue::Array(mutations))])
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
