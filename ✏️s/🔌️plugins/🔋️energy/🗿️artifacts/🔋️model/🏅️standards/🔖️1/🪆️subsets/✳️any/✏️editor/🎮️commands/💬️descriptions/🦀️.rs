//! 💬️ What each native mutation does, in both authored languages, read from its own input schema: the operation's label
//! followed by what its first described input names.

use semio_framework_value::DslValue;

/// 💬️ `(en, de)` of the mutation whose input schema is `schema`, `None` when the schema declares no operation labels and the action's own label describes it.
pub(super) fn description(schema: &str) -> Option<(String, String)> {
    let schema: DslValue = semio_framework_pack_json::from_json_str(schema, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    let labels = schema.get("x-semio-energy-operation")?.get("labels")?;
    let detail = schema.get("properties").and_then(DslValue::as_object).and_then(|properties| properties.iter().find_map(|(_, property)| property.get("x-semio-ui")?.get("description")));
    let worded = |language: &str| {
        let label = labels.get(language).and_then(DslValue::as_str)?;
        Some(match detail.and_then(|detail| detail.get(language)).and_then(DslValue::as_str) {
            Some(detail) => format!("{label}. {detail}"),
            None => format!("{label}."),
        })
    };
    Some((worded("en")?, worded("de")?))
}
