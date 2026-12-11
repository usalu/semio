//! 🔺️ Change one product native record or append/remove the last record.
use crate::change_product_records::ChangeProductRecords;
use semio_s_artifact_norm_vdi3805_model::{NativeRecord, RecordFamilyId, Vdi3805Snapshot};
use semio_s_artifact_norm_vdi3805_diff::{Vdi3805Diff, Vdi3805ManufacturerFilePatch, Vdi3805ProductsRows, Vdi3805ProductsPatch};

pub fn diff(payload: &ChangeProductRecords, base: &Vdi3805Snapshot) -> protocol::MutationOutcome<Vdi3805Diff> {
    let Some(product) = base.catalog.products.iter().find(|p| p.identity.article_number == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Product {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if product.id != payload.id || base.catalog.products.iter().filter(|p| p.id == payload.id).count() != 1 || base.catalog.products.iter().filter(|p| p.identity.article_number == payload.id).count() != 1 {
        return protocol::MutationOutcome::error("mutation.invariant", "Source record product identity is ambiguous.", [payload.id.clone()]);
    }
    let index = payload.record_index;
    if payload.new_fields.iter().any(|field| field.contains([';', '\n', '\r'])) {
        return protocol::MutationOutcome::error("mutation.invariant", "Source fields cannot contain record delimiters.", [payload.id.clone()]);
    }
    let mut records = product.records.clone();
    let count = if index == records.len() && !payload.new_fields.is_empty() {
        let family = payload.new_fields[0].trim();
        if family.is_empty() || family != payload.new_fields[0] || family.contains([';', '\n', '\r']) { return protocol::MutationOutcome::error("mutation.invariant", "The source record family is invalid.", [payload.id.clone()]); }
        records.push(NativeRecord { family: RecordFamilyId(family.into()), fields: payload.new_fields.clone(), extensions: Default::default() });
        base.catalog.file.record_count.checked_add(1)
    } else if let Some(record) = records.get(index) {
        if payload.new_fields.is_empty() {
            if index + 1 != records.len() || record.extensions != Default::default() { return protocol::MutationOutcome::error("mutation.invariant", "Only a last record without extensions may be removed.", [payload.id.clone()]); }
            records.pop();
            base.catalog.file.record_count.checked_sub(1)
        } else {
            if payload.new_fields.first() != record.fields.first() { return protocol::MutationOutcome::error("mutation.invariant", "The source record family cannot be changed by a field edit.", [payload.id.clone()]); }
            if record.fields == payload.new_fields { return protocol::MutationOutcome::empty().warning("mutation.no-op", "Source record already has these fields."); }
            records[index].fields = payload.new_fields.clone();
            None
        }
    } else {
        return protocol::MutationOutcome::error("mutation.target-missing", "Source record does not exist.", [payload.id.clone()]);
    };
    if index == product.records.len() && count.is_none() { return protocol::MutationOutcome::error("mutation.invariant", "Source record count overflow.", [payload.id.clone()]); }
    if payload.new_fields.is_empty() && count.is_none() { return protocol::MutationOutcome::error("mutation.invariant", "Source record count underflow.", [payload.id.clone()]); }
    protocol::MutationOutcome::new(Vdi3805Diff { manufacturer_file: count.map(|record_count| Vdi3805ManufacturerFilePatch { record_count: Some(record_count), ..Default::default() }), products: Some(Vdi3805ProductsRows::modification(&payload.id, Vdi3805ProductsPatch { records: Some(records), ..Default::default() })), ..Default::default() })
}
