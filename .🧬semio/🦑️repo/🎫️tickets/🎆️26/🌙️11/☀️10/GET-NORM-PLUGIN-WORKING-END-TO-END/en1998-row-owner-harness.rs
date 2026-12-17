extern crate self as semio_s_artifact_norm_en1998_model;
extern crate self as protocol;
#[derive(Clone, Debug, Default, PartialEq)] pub struct En1998TankShellSection { pub id: String }
#[derive(Clone, Debug, Default, PartialEq)] pub struct En1998TankShellAssessment { pub id: String, pub tank_id: String, pub scope: String, pub height_m: f64, pub roster_source: String, pub sections: Vec<En1998TankShellSection> }
pub mod list_delta { pub trait KeyOf<T> { type Key; fn key_of(row: &T) -> Self::Key; } }
#[macro_export] macro_rules! row_patch { ($(#[$meta:meta])* $vis:vis $patch:ident of $row:ty { set { $($field:ident : $ty:ty),* $(,)? } }) => { #[derive(Default)] $vis struct $patch { $(pub $field: Option<$ty>),* } impl $patch { pub fn apply(&self, row: &mut $row) { $(if let Some(value) = &self.$field { row.$field = value.clone(); })* } } }; }
#[macro_export] macro_rules! list_delta { ($(#[$meta:meta])* $vis:vis $delta:ident { removal: $rem:ident, insertion: $ins:ident, relocation: $rel:ident, modification: $mod:ident, row: $row:ty, patch: $patch:ty, list: $list:ty, key: $key:ty = by $extractor:ty }) => { $vis struct $delta; fn check_key(row: &$row) -> $key { <$extractor as list_delta::KeyOf<$row>>::key_of(row) } fn check_patch(_: &$patch, _: &$list) {} }; }
/// 🔑️ Key extractor of the foreign `En1998TankShellAssessment` rows (`id`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct En1998TankShellAssessmentKey;
impl protocol::list_delta::KeyOf<semio_s_artifact_norm_en1998_model::En1998TankShellAssessment> for En1998TankShellAssessmentKey {
    type Key = String;
    fn key_of(row: &semio_s_artifact_norm_en1998_model::En1998TankShellAssessment) -> String {
        row.id.clone()
    }
}
protocol::row_patch! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 🩹 Sparse field patch of one `En1998TankShellAssessment`.
    pub En1998TankShellAssessmentPatch of semio_s_artifact_norm_en1998_model::En1998TankShellAssessment { set { tank_id: String, scope: String, height_m: f64, roster_source: String, sections: Vec<semio_s_artifact_norm_en1998_model::En1998TankShellSection> } }
}
protocol::list_delta! {
    #[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
    /// 📋️ Keyed row delta of one `En1998TankShellAssessment` list.
    pub En1998TankShellAssessmentDelta { removal: En1998TankShellAssessmentRemoval, insertion: En1998TankShellAssessmentInsertion, relocation: En1998TankShellAssessmentRelocation, modification: En1998TankShellAssessmentModification, row: semio_s_artifact_norm_en1998_model::En1998TankShellAssessment, patch: En1998TankShellAssessmentPatch, list: Vec<semio_s_artifact_norm_en1998_model::En1998TankShellAssessment>, key: String = by En1998TankShellAssessmentKey }
}

#[test] fn shell_owner_types_and_patch_fields() { let mut row = En1998TankShellAssessment { id: "A".into(), ..Default::default() }; let patch = En1998TankShellAssessmentPatch { scope: Some("cylindrical-steel".into()), sections: Some(vec![En1998TankShellSection { id: "base".into() }]), ..Default::default() }; patch.apply(&mut row); assert_eq!(check_key(&row), "A"); assert_eq!(row.scope, "cylindrical-steel"); assert_eq!(row.sections[0].id, "base"); check_patch(&patch, &vec![row]); }

#[test] fn section_patch_none_keeps_empty_clears_and_values_replace() {
    let mut row = En1998TankShellAssessment { sections: vec![En1998TankShellSection { id: "base".into() }], ..Default::default() };
    En1998TankShellAssessmentPatch::default().apply(&mut row);
    assert_eq!(row.sections[0].id, "base");
    En1998TankShellAssessmentPatch { sections: Some(vec![]), ..Default::default() }.apply(&mut row);
    assert!(row.sections.is_empty());
    En1998TankShellAssessmentPatch { sections: Some(vec![En1998TankShellSection { id: "upper".into() }]), ..Default::default() }.apply(&mut row);
    assert_eq!(row.sections[0].id, "upper");
}
