//! ↩️ Inverse of `SetRoofTypeOf`: an absolute `SetRoofTypeOf` back to the base roof type, none when the roof is absent.

use crate::standards::v1::subsets::any::schema::mutations::set_roof_type_of::SetRoofTypeOf;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;

pub fn inverse<Op>(payload: &SetRoofTypeOf, base: &ModelSnapshot) -> Vec<Op>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_roof_type_of::SetRoofTypeOf>,
{
    match base.roofs.get(&payload.id) {
        Some(roof) => vec![Op::from(SetRoofTypeOf { id: payload.id.clone(), roof_type: roof.roof_type.clone() })],
        None => Vec::new(),
    }
}
