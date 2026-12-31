//! 🔺️ Diff for `AppendContent`. Refusals: no leaves or an undecodable/oversized leaf ⇒
//! `mutation.invariant`; a leaf index past the stored length ⇒ `mutation.target-mismatch`; an
//! entry of another kind or presentation ⇒ `mutation.target-mismatch`; overlapping leaves that
//! differ ⇒ `mutation.target-mismatch`; a result beyond the kind's envelope ⇒ `mutation.target-mismatch`.
//! Leaves that are already stored byte for byte ⇒ Warning `mutation.no-op`, so an identical reconstruction
//! re-lands on the same content-addressed entry without rewriting it.
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingContentHeader;
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingContentRow;
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::RemodelingDiff;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::remodeling_durable_chunk;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{ByteBuffer, REMODELING_DURABLE_CHUNK_RAW_BYTES};

//#region 🔖️Diff
fn prefix_fits(stored: &[ByteBuffer], appended: usize, maximum: usize) -> bool {
    if stored.len().checked_mul(REMODELING_DURABLE_CHUNK_RAW_BYTES).and_then(|bound| bound.checked_add(appended)).is_some_and(|bound| bound <= maximum) {
        return true;
    }
    stored.iter().filter_map(remodeling_durable_chunk).try_fold(appended, |total, chunk| total.checked_add(chunk.len())).is_some_and(|total| total <= maximum)
}

pub fn diff(payload: &crate::standards::v1::subsets::any::schema::mutations::append_content::component::AppendContent, base: &RemodelingSnapshot) -> protocol::MutationOutcome<RemodelingDiff> {
    let target = [payload.content_id.clone()];
    let mut appended_bytes = 0usize;
    for chunk in &payload.chunks {
        match remodeling_durable_chunk(chunk) {
            Some(bytes) => appended_bytes += bytes.len(),
            None => return protocol::MutationOutcome::fatal("mutation.invariant", "A content leaf is not base64 or exceeds the 4 KiB leaf envelope.", target),
        }
    }
    if payload.chunks.is_empty() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "An append carries no content leaves.", target);
    }
    let existing = base.durable_artifacts.get(&payload.content_id);
    let stored = existing.map_or(&[][..], |artifact| artifact.chunks.as_slice());
    let Ok(first) = usize::try_from(payload.first) else { return protocol::MutationOutcome::error("mutation.target-mismatch", "The first leaf index is out of range.", target) };
    if first > stored.len() {
        return protocol::MutationOutcome::error("mutation.target-mismatch", format!("Leaf {first} would leave a gap after {} stored leaves.", stored.len()), target);
    }
    if let Some(artifact) = existing {
        if artifact.kind != payload.kind.wire() || artifact.mime != payload.mime || artifact.width != payload.width || artifact.height != payload.height {
            return protocol::MutationOutcome::error("mutation.target-mismatch", format!("Content \"{}\" is stored as another kind or presentation.", payload.content_id), target);
        }
    }
    let overlap = stored.len().saturating_sub(first).min(payload.chunks.len());
    if stored[first..first + overlap] != payload.chunks[..overlap] {
        return protocol::MutationOutcome::error("mutation.target-mismatch", "An appended leaf differs from the leaf already stored at its index.", target);
    }
    if overlap == payload.chunks.len() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Content \"{}\" already stores these leaves.", payload.content_id));
    }
    let total_chunks = first + payload.chunks.len();
    if total_chunks > payload.kind.max_chunks() || !prefix_fits(&stored[..first], appended_bytes, payload.kind.max_bytes()) {
        return protocol::MutationOutcome::error("mutation.target-mismatch", format!("Content \"{}\" would exceed its {} envelope.", payload.content_id, payload.kind.wire()), target);
    }
    let header = existing.is_none().then(|| RemodelingContentHeader { kind: payload.kind.wire().into(), mime: payload.mime.clone(), width: payload.width, height: payload.height });
    protocol::MutationOutcome::new(RemodelingDiff::content_rows(vec![RemodelingContentRow::Append { id: payload.content_id.clone(), header, chunks: payload.chunks[overlap..].to_vec() }]))
}
//#endregion 🔖️Diff

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::v1::subsets::any::schema::mutations::append_content::component::AppendContent;
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{
        RemodelingContentKind, RemodelingDurableArtifact,
    };

    #[test]
    fn prefix_bound_matches_neutral_extent_cases() {
        for row in include_str!("🧫️.csv").lines() {
            let fields: Vec<_> = row.split(',').collect();
            let maximum: usize = fields[0].parse().unwrap();
            let appended: usize = fields[1].parse().unwrap();
            let chunks: Vec<ByteBuffer> = fields[2].split('|').map(|n| ByteBuffer(vec![0; n.parse().unwrap()])).collect();
            let expected: bool = fields[3].parse().unwrap();
            assert_eq!(prefix_fits(&chunks, appended, maximum), expected, "{row}");
        }
    }

    #[test]
    fn partial_retry_spends_only_new_extent() {
        let kind = RemodelingContentKind::Sparse;
        let stored_count = kind.max_chunks() - 1;
        let original = ByteBuffer(vec![1; REMODELING_DURABLE_CHUNK_RAW_BYTES]);
        let added = ByteBuffer(vec![2; REMODELING_DURABLE_CHUNK_RAW_BYTES]);
        let id = String::from("capacity-retry");
        let mut snapshot = RemodelingSnapshot::default();
        snapshot.durable_artifacts.cold_insert(id.clone(), RemodelingDurableArtifact {
            kind: kind.wire().into(),
            chunks: vec![original.clone(); stored_count],
            ..Default::default()
        });
        let payload = AppendContent {
            content_id: id.clone(), kind, mime: None, width: 0, height: 0,
            first: (stored_count - 1) as u64,
            chunks: vec![original, added.clone()],
        };
        let outcome = diff(&payload, &snapshot);
        assert!(outcome.messages().is_empty());
        assert_eq!(outcome.diff(), &RemodelingDiff::content_rows(vec![
            RemodelingContentRow::Append { id, header: None, chunks: vec![added] },
        ]));
    }
}
