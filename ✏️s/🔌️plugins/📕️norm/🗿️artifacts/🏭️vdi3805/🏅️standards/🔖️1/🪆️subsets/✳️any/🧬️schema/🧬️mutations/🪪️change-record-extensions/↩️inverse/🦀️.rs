//! ↩️ `change-record-extensions` — undo restores the extension fields the record had.

use crate::change_record_extensions::ChangeRecordExtensions;
use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;

pub fn inverse<Op>(payload: &ChangeRecordExtensions, base: &Vdi3805Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<ChangeRecordExtensions> {
    let record = base.catalog.products.iter().find(|product| product.identity.article_number == payload.id).and_then(|product| product.records.get(payload.record_index));
    Ok(record.map(|record| Op::from(ChangeRecordExtensions { id: payload.id.clone(), record_index: payload.record_index, new_extensions: record.extensions.clone() })).into_iter().collect())
}
