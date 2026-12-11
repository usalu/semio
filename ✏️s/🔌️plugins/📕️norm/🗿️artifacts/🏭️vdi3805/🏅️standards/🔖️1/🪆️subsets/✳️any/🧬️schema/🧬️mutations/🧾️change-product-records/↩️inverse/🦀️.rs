//! ↩️ Restore the previous product native record fields or undo an append.
use crate::change_product_records::ChangeProductRecords;
use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;

pub fn inverse<Op>(payload: &ChangeProductRecords, base: &Vdi3805Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<ChangeProductRecords> {
    let Some(product) = base.catalog.products.iter().find(|p| p.identity.article_number == payload.id) else { return Ok(Vec::new()); };
    if product.id != payload.id || base.catalog.products.iter().filter(|p| p.id == payload.id).count() != 1 || base.catalog.products.iter().filter(|p| p.identity.article_number == payload.id).count() != 1 { return Ok(Vec::new()); }
    let new_fields = match product.records.get(payload.record_index) {
        Some(record) => record.fields.clone(),
        None if payload.record_index == product.records.len() && !payload.new_fields.is_empty() => Vec::new(),
        None => return Ok(Vec::new()),
    };
    Ok(vec![Op::from(ChangeProductRecords { id: payload.id.clone(), record_index: payload.record_index, new_fields })])
}
