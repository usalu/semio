//! 🔎️ Structural post-apply edge query vocabulary; values do not issue authority.
use super::ChildRefFields;

/// 🧷️ Exact post-apply source values, compared against a trusted held source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PostApplySourceRef<'a> {
    pub parent_artifact_id: &'a str, pub snapshot_sha256: &'a [u8; 32], pub spr_sha256: &'a [u8; 32], pub source_generation: u64, pub operation_id: &'a str,
}

/// 🪆️ One exact edge borrowed from the parent value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PostApplyEdgeRef<'a> {
    pub owner: &'a str, pub slot: &'a str, pub entry_id: &'a str, pub entry_index: u32, pub child: ChildRefFields<'a>,
}

/// 🎯️ Expected values to compare with the producer-owned source and edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PostApplyEdgeQueryRef<'a> { pub source: PostApplySourceRef<'a>, pub edge: PostApplyEdgeRef<'a> }
impl PostApplyEdgeQueryRef<'_> {
    /// ⚖️ Compares bounded values only; the caller must retain and authenticate the producer.
    pub fn matches(&self, source: &PostApplySourceRef<'_>, edge: &PostApplyEdgeRef<'_>) -> bool {
        let fields = [self.source.parent_artifact_id, self.source.operation_id, self.edge.slot, self.edge.entry_id, self.edge.child.child_id, self.edge.child.artifact_id, self.edge.child.artifact_kind, self.edge.child.standard, self.edge.child.subset];
        self.source.source_generation <= 9_007_199_254_740_991 && self.edge.owner.len() <= 256 && fields.iter().all(|field| !field.is_empty() && field.len() <= 256) && self.source == *source && self.edge == *edge
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
