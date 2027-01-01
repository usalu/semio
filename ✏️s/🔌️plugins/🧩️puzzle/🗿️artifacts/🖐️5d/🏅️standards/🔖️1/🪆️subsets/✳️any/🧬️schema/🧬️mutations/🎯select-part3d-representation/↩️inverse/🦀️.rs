//! ↩️ Inverse for `SelectPart3dRepresentation` — restores the BASE field value. Missing target ⇒ `Vec::new()`.
use crate::Puzzle5dSnapshot;

//#region 🔖️Inverse
pub fn inverse<Op>(payload: &super::SelectPart3dRepresentation, base: &Puzzle5dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::select_part_3d_representation::SelectPart3dRepresentation>,
{
    Ok((|| {
    let Some(item) = base.parts.iter().find(|entry| entry.id == payload.id) else {
        return Vec::new();
    };
    vec![crate::standards::v1::subsets::any::schema::mutations::select_part_3d_representation::select_part_3d_representation(item.id.clone(), item.part_3d.representation_id.clone())]

    })())
}
//#endregion 🔖️Inverse
