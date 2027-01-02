//! 🧾️ Canonical nonvisual owner metadata of a retained staged form.
use super::{Component, ContainerRole, UiNodeRecord, UiValue};

/// 🪪️ Retained root key of the authored staged form.
pub const STAGED_FORM_ROOT_KEY: &str = "stage.form";
/// 🧾️ Exact stable record key of its nonvisual status leaf.
pub const STAGED_FORM_STATUS_KEY: &str = "stage.control.18446744073709551615";
/// 🔐️ Reserved extension holding the resident status and optional commit arguments.
pub const STAGED_FORM_STATUS_EXTENSION: &str = "framework.stagedFormStatus";

fn matches_status(root_key: &str, root_form: bool, direct: bool, key: &str, extension: &str, leaf: bool, inert: bool) -> bool {
    root_key == STAGED_FORM_ROOT_KEY
        && root_form
        && direct
        && key == STAGED_FORM_STATUS_KEY
        && extension == STAGED_FORM_STATUS_EXTENSION
        && leaf
        && inert
}

/// 🔎️ Borrows status only from the direct inert metadata leaf of its authored form.
pub fn staged_form_status_metadata<'a>(root: &UiNodeRecord, record: &'a UiNodeRecord) -> Option<&'a UiValue> {
    let Component::Extension(extension) = &record.component else { return None };
    matches_status(
        root.key.as_str(),
        matches!(&root.component, Component::Container(container) if container.role == ContainerRole::Form),
        root.children.iter().any(|id| *id == record.id),
        record.key.as_str(),
        extension.extension.as_str(),
        record.children.is_empty(),
        record.bindings.is_empty(),
    ).then_some(&extension.props)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neutral_vectors_match_the_scoped_status_contract() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("staged-metadata.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let actual = matches_status(
                row["rootKey"].as_str().unwrap(),
                row["rootRole"].as_str().unwrap() == "form",
                row["direct"].as_bool().unwrap(),
                row["key"].as_str().unwrap(),
                row["extension"].as_str().unwrap(),
                row["children"].as_u64().unwrap() == 0,
                row["bindings"].as_u64().unwrap() == 0,
            );
            assert_eq!(actual, row["hidden"].as_bool().unwrap(), "{}", row["id"]);
        }
    }
}
