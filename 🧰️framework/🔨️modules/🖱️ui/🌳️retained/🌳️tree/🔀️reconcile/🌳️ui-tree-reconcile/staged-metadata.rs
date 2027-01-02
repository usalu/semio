use super::*;

/// 🧾️ Identifies the leaf metadata owned directly by an authored staged form.
pub fn is_nonvisual_staged_status(document: &UiDocumentTree, record: &UiNodeRecord) -> bool {
    document.record(document.root_id())
        .is_some_and(|root| ui_contract::staged_form_status_metadata(root, record).is_some())
}
