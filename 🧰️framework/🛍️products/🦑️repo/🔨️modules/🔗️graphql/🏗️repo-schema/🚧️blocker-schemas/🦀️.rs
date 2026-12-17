//! 🚧️ Blocker schemas of the repo GraphQL schema: the blocker enums, the blocker, its suggestion, the warning and the report outcome. The closed sets come from the `🚧️blockers` model and the members of `Blocker` follow the `Blocker` definition of `🚧️blockers/🧬️schema/🔣️.json`. See [`super`].

use super::*;
use semio_framework_repo_blockers::{Category, Decision, Priority, Severity, Status, SuggestionKind, SuggestionScope};

//#region 🏗️SchemaBlocker
/// 🔢️ The closed sets of the blocker domain, the wire spelling and the order of the blocker model.
pub(super) fn schema_blocker_enums() -> Vec<NamedType> {
    let enumeration = |name: &str, wires: &[&str]| NamedType::Enum(EnumType { name: name.to_string(), values: wires.iter().map(|wire| (wire.to_uppercase(), (*wire).to_string())).collect() });
    vec![
        enumeration("BlockerStatus", Status::NAMES),
        enumeration("BlockerCategory", Category::NAMES),
        enumeration("BlockerSeverity", Severity::NAMES),
        enumeration("BlockerSuggestionKind", SuggestionKind::NAMES),
        enumeration("BlockerSuggestionScope", SuggestionScope::NAMES),
        enumeration("BlockerDecision", Decision::NAMES),
        enumeration("BlockerPriority", Priority::NAMES),
    ]
}

/// 🧲️ The selection set of an object type of the blocker schema with every member, nested objects included, derived from the type so a new member reaches every surface without retyping it.
pub fn blocker_selection(type_name: &str) -> String {
    let declared = schema_blocker();
    fn walk(declared: &[NamedType], name: &str) -> String {
        let Some(NamedType::Object(object)) = declared.iter().find(|candidate| candidate.name() == name) else { return String::new() };
        object.fields.iter().map(|field| match declared.iter().any(|candidate| candidate.name() == field.ty.type_name() && matches!(candidate, NamedType::Object(_))) {
            true => format!("{} {{ {} }}", field.name, walk(declared, field.ty.type_name())),
            false => field.name.clone(),
        }).collect::<Vec<_>>().join(" ")
    }
    walk(&declared, type_name)
}

/// 🚧️ The blocker, its suggestion, a warning and the outcome of a report.
pub(super) fn schema_blocker() -> Vec<NamedType> {
    let object = |name: &str, fields: Vec<Field>| NamedType::Object(ObjectType { name: name.to_string(), interfaces: Vec::new(), fields });
    vec![
        object("BlockerSuggestion", vec![Field::new("summary", nn(ty("String"))), Field::new("kind", nn(ty("BlockerSuggestionKind"))), Field::new("scope", nn(ty("BlockerSuggestionScope")))]),
        object("Blocker", vec![
            Field::new("id", nn(ty("ID"))),
            Field::new("status", nn(ty("BlockerStatus"))),
            Field::new("summary", nn(ty("String"))),
            Field::new("detail", ty("String")),
            Field::new("category", nn(ty("BlockerCategory"))),
            Field::new("severity", nn(ty("BlockerSeverity"))),
            Field::new("area", ty("String")),
            Field::new("suggestion", nn(ty("BlockerSuggestion"))),
            Field::new("evidence", nn_list(ty("String"))),
            Field::new("ticket", ty("String")),
            Field::new("goal", ty("String")),
            Field::new("fingerprint", nn(ty("String"))),
            Field::new("reporters", nn_list(ty("String"))),
            Field::new("origins", nn_list(ty("String"))),
            Field::new("confirmations", nn(ty("Int"))),
            Field::new("firstAt", nn(ty("Long"))),
            Field::new("lastAt", nn(ty("Long"))),
            Field::new("decision", ty("BlockerDecision")),
            Field::new("priority", ty("BlockerPriority")),
            Field::new("duplicateOf", ty("String")),
            Field::new("triageTicket", ty("String")),
            Field::new("resolution", ty("String")),
            Field::new("score", nn(ty("Float"))),
        ]),
        object("BlockerWarning", vec![
            Field::new("origin", nn(ty("String"))),
            Field::new("sequence", nn(ty("Long"))),
            Field::new("kind", nn(ty("String"))),
            Field::new("key", nn(ty("String"))),
            Field::new("message", nn(ty("String"))),
        ]),
        object("BlockerReport", vec![Field::new("blocker", nn(ty("Blocker"))), Field::new("confirmedExisting", nn(ty("Boolean"))), Field::new("similar", nn_list(ty("Blocker")))]),
    ]
}
//#endregion 🏗️SchemaBlocker
