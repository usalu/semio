//! ↩️ `change-product-configuration` — undo restores BASE's configuration, its 210 record and its stated zeros; missing id ⇒
//! `Vec::new()`.

use crate::add_product::AddProduct;
use crate::change_product_configuration::{diff::mirrored_records, ChangeProductConfiguration};
use crate::change_product_records::ChangeProductRecords;
use crate::remove_product::RemoveProduct;
use semio_s_artifact_norm_vdi3805_model::{CatalogueProduct, RecordFamilyId, Vdi3805Snapshot};
use semio_s_artifact_norm_vdi3805_mut_file::change_stated_zero::{restating, ChangeStatedZero};

//#region 🔖️Inverse
/// 🧾️ The edit that writes the 210 record of `product` back as BASE holds it; `None` where `change-product-records` refuses the product or the record.
fn held_record(product: &CatalogueProduct, base: &Vdi3805Snapshot) -> Option<ChangeProductRecords> {
    let record_index = product.records.iter().position(|record| record.family.0 == RecordFamilyId::R210)?;
    let held = ChangeProductRecords { id: product.identity.article_number.clone(), record_index, new_fields: product.records[record_index].fields.clone() };
    let same_family = held.new_fields.first().is_some_and(|family| family == RecordFamilyId::R210);
    (same_family && crate::change_product_records::diff::diff(&held, base).messages().iter().all(|message| message.code.0 == "mutation.no-op")).then_some(held)
}

/// ↩️ Undo applies these steps from last to first. It is the same kind with BASE's configuration; where BASE's 210 record diverged from its configuration, that kind rewrites the record, so the held record follows it. A product whose records cannot be addressed is replaced as a whole. The zeros the edit withdraws are stated again at the end.
pub fn inverse<Op>(payload: &ChangeProductConfiguration, base: &Vdi3805Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<ChangeProductConfiguration> + From<ChangeProductRecords> + From<RemoveProduct> + From<AddProduct> + From<ChangeStatedZero>,
{
    let Some(position) = base.catalog.products.iter().position(|p| p.identity.article_number == payload.id) else {
        return Ok(Vec::new());
    };
    let product = &base.catalog.products[position];
    let mut changed = product.clone();
    if let Some(records) = mirrored_records(product, &payload.new_configuration) {
        changed.records = records;
    }
    changed.configuration = payload.new_configuration.clone();
    let undone = mirrored_records(&changed, &product.configuration).unwrap_or(changed.records);
    let restored = Op::from(ChangeProductConfiguration { id: payload.id.clone(), new_configuration: product.configuration.clone() });
    let withdrawing = crate::change_product_configuration::diff::diff(payload, base);
    if undone == product.records {
        return Ok(restating(withdrawing.diff(), base).chain([restored]).collect());
    }
    if let Some(held) = held_record(product, base) {
        return Ok(restating(withdrawing.diff(), base).chain([Op::from(held), restored]).collect());
    }
    let removal = RemoveProduct { id: payload.id.clone() };
    let withdrawing = crate::remove_product::diff::diff(&removal, base);
    Ok(restating(withdrawing.diff(), base).chain([Op::from(AddProduct { product: product.clone(), index: Some(position) }), Op::from(removal)]).collect())
}
//#endregion 🔖️Inverse
