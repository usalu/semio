//! ↩️ Inverse of `CopyElementsToStoreys`: one `DeleteElements` of the copied elements per target, so that each stays within what one delete restores. Empty when the copy is refused.

use semio_s_artifact_bim_model_mut_any_85::standards::v1::subsets::any::schema::mutations::delete_elements::DeleteElements;
use crate::standards::v1::subsets::any::schema::mutations::copy_elements_to_storeys::CopyElementsToStoreys;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;

pub fn inverse<Op>(payload: &CopyElementsToStoreys, base: &ModelSnapshot) -> Vec<Op>
where
    Op: From<DeleteElements>,
{
    crate::standards::v1::subsets::any::schema::mutations::copy_elements_to_storeys::diff::parts(payload, base).map_or_else(|_| Vec::new(), |built| built.parts.into_iter().map(|part| Op::from(DeleteElements { ids: part.roots })).collect())
}
