//! 🧱️ EN 1998 diff rows (loads): the sparse field patch, key extractor and keyed row delta of 1 document row lists.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

/// 🔑️ Key extractor of the foreign `En1998VariableAction` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998VariableActionKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998VariableAction> for En1998VariableActionKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998VariableAction) -> String {
        row.id.clone()
    }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998VariableAction`.
    pub En1998VariableActionPatch of semio_s_artifact_norm_en1998_model::En1998VariableAction { set { category: semio_s_artifact_norm_en1998_model::ImposedCategory, qk_n: f64 } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of the `variables` list of a storey, bridge or tower.
    pub En1998VariableActionDelta { removal: En1998VariableActionRemoval, insertion: En1998VariableActionInsertion, relocation: En1998VariableActionRelocation, modification: En1998VariableActionModification, row: semio_s_artifact_norm_en1998_model::En1998VariableAction, patch: En1998VariableActionPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998VariableAction>, key: String = by En1998VariableActionKey }
}
