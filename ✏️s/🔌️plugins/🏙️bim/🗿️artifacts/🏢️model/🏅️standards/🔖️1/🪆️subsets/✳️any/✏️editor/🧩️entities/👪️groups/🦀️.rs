//! 👪️ The fields of an element group.

use semio_s_artifact_bim_model_viewer::editor::bim::entities::row_types::FieldRow;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::leaves::set_group::SetGroup;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;

/// ✏️ Renames a group.
pub fn rename_group(_: &ModelSnapshot, id: &str, name: &str) -> Option<ModelMutation> {
    Some(ModelMutation::SetGroup(SetGroup { id: id.into(), name: Some(name.into()), add: Vec::new(), remove: Vec::new() }))
}

/// 🧾️ The authored parameters of a group.
pub static GROUP_FIELDS: &[FieldRow] = &[
    field!("name", field_name, Text, |s, id| s.groups.get(id).map(|row| row.name.clone()), |s, id, value| rename_group(s, id, value)),
    field!("members", field_members, Number, |s, id| s.groups.get(id).map(|row| row.members.len().to_string())),
];
