//! 📸️ the captured BASE row. Missing target ⇒ `Vec::new()`.
//! ↩️ Inverse for `DisconnectKindCompatibility` — reconstructs a `connect-kind-compatibility` of
use crate::standards::v1::subsets::any::schema::mutations::connect_kind_compatibility::ConnectKindCompatibility;
use crate::Puzzle2dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::disconnect_kind_compatibility::component::DisconnectKindCompatibility;

//#region 🔖️Inverse
pub fn inverse<Op: From<DisconnectKindCompatibility> + From<ConnectKindCompatibility>>(payload: &super::DisconnectKindCompatibility, base: &Puzzle2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if payload.ownership_error().is_some() {
        return Ok(Vec::new());
    }
    Ok((|| {
    let Some(at) = base.meta.kind_compatibility.iter().position(|row| row.identity() == payload.identity()) else {
        return Vec::new();
    };
    let row = &base.meta.kind_compatibility[at];
    vec![crate::standards::v1::subsets::any::schema::mutations::connect_kind_compatibility::connect_kind_compatibility(row.clone(), Some(at))]

    })())
}
//#endregion 🔖️Inverse
