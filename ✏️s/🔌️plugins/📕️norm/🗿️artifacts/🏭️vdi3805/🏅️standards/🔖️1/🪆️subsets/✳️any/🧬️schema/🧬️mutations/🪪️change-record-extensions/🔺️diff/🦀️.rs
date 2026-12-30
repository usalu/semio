//! 🔺️ `change-record-extensions` — sparse diff construction; the record keeps its fields.

use crate::change_record_extensions::ChangeRecordExtensions;
use semio_s_artifact_norm_vdi3805_diff::{Vdi3805Diff, Vdi3805ProductsPatch, Vdi3805ProductsRows};
use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;

pub fn diff(payload: &ChangeRecordExtensions, base: &Vdi3805Snapshot) -> protocol::MutationOutcome<Vdi3805Diff> {
    let products = &base.catalog.products;
    let Some(product) = products.iter().find(|product| product.identity.article_number == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Product {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if product.id != payload.id || products.iter().filter(|other| other.id == payload.id || other.identity.article_number == payload.id).count() != 1 {
        return protocol::MutationOutcome::error("mutation.invariant", "Source record product identity is ambiguous.", [payload.id.clone()]);
    }
    let Some(record) = product.records.get(payload.record_index) else {
        return protocol::MutationOutcome::error("mutation.target-missing", "Source record does not exist.", [payload.id.clone()]);
    };
    if record.extensions == payload.new_extensions {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Source record already has these extension fields.");
    }
    let mut records = product.records.clone();
    records[payload.record_index].extensions = payload.new_extensions.clone();
    protocol::MutationOutcome::new(Vdi3805Diff { products: Some(Vdi3805ProductsRows::modification(&payload.id, Vdi3805ProductsPatch { records: Some(records), ..Default::default() })), ..Default::default() })
}
