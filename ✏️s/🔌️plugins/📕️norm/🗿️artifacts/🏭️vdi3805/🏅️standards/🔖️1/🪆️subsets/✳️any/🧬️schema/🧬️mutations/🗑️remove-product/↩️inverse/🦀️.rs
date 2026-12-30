//! ↩️ `remove-product` — undo re-`create`s the product from BASE state, at its original index, and then states its zeros again
//! (the steps run from last to first); missing article number ⇒ `Vec::new()`.

use crate::remove_product::RemoveProduct;
use crate::add_product;
use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;

//#region 🔖️Inverse
pub fn inverse<Op>(payload: &RemoveProduct, base: &Vdi3805Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::add_product::AddProduct> + From<semio_s_artifact_norm_vdi3805_mut_file::change_stated_zero::ChangeStatedZero> {
    let Some(position) = base.catalog.products.iter().position(|p| p.identity.article_number == payload.id) else { return Ok(Vec::new()) };
    let restored = Op::from(add_product::AddProduct { product: base.catalog.products[position].clone(), index: Some(position) });
    Ok(semio_s_artifact_norm_vdi3805_mut_file::change_stated_zero::restating(crate::remove_product::diff::diff(payload, base).diff(), base).chain([restored]).collect())
}
//#endregion 🔖️Inverse
