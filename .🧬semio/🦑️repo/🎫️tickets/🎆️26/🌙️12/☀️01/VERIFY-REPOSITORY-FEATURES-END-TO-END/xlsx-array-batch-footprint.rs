//! 📏 Staged incremental footprint for array creation and its cache updates.
use super::{XlsxMutation, XlsxSnapshot};
use store::os_store::one_item::{ARTIFACT_STORE_ONE_ITEM_MAXIMUM_WORK_ITEMS, ArtifactStoreOneItemFootprint};

/// 🧮 Tracks exactly the Store's declared rows while the worker builds the mutation pages.
pub struct ArrayBatchFootprint {
    admitted: ArtifactStoreOneItemFootprint,
}

impl Default for ArrayBatchFootprint {
    fn default() -> Self {
        Self { admitted: ArtifactStoreOneItemFootprint { work_items: 0, retained_bytes: 0 } }
    }
}

impl ArrayBatchFootprint {
    /// 📏 Quotes a complete gesture using the Store's existing upper bound.
    pub const MAXIMUM_WORK_ITEMS: usize = ARTIFACT_STORE_ONE_ITEM_MAXIMUM_WORK_ITEMS;

    /// 📥 Admits one item and leaves prior counts available if the next item exceeds the bound.
    pub fn admit_next(&mut self, mutation: &XlsxMutation, retained_bytes: usize) -> Result<(), ArtifactStoreOneItemFootprint> {
        let item = ArtifactStoreOneItemFootprint::for_leaf::<XlsxSnapshot, XlsxMutation>(mutation, retained_bytes);
        let candidate = self.admitted.merged(item);
        if !candidate.is_admissible() { return Err(candidate); }
        self.admitted = candidate;
        Ok(())
    }

    /// 🧾 Provides the Store row count without traversing already emitted mutations.
    pub fn footprint(&self) -> ArtifactStoreOneItemFootprint { self.admitted }
}
