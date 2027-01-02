//! 🕳️ Source owners of the stable labels issued by through-bore publication.
use super::{BrepRegistry, SolidId, SolidProvenance};

impl BrepRegistry {
    fn multi_bore_identity(&self, handle: &str) -> Option<(SolidId, u64, usize)> {
        let (id, SolidProvenance::MultiBore { first_label, count, .. }) = self.preview_provenance(handle)? else { return None; };
        (2..=64).contains(count).then_some((id, *first_label, *count))
    }

    /// 🧱️ Confirms the live solid and its ordered through-bore count.
    pub fn live_multi_bore_preview(&self, handle: &str) -> Option<(SolidId, u8)> {
        let (id, _, count) = self.multi_bore_identity(handle)?;
        Some((id, count as u8))
    }

    /// 🎨️ Reads the stock or cutter ordinal of a published face label.
    pub fn live_multi_bore_face_source(&self, handle: &str, label: u64) -> Option<u8> {
        let (_, first, count) = self.multi_bore_identity(handle)?;
        let ordinal = label.checked_sub(first)?.checked_sub((20 + 5 * count) as u64)?;
        (ordinal < (6 + count) as u64).then(|| if ordinal < 6 { 0 } else { (ordinal - 5) as u8 })
    }

    /// 📐️ Reads a published edge owner and whether it is a feature rather than a cylindrical seam.
    pub fn live_multi_bore_edge_roles(&self, handle: &str, label: u64) -> Option<(u8, bool)> {
        let (_, first, count) = self.multi_bore_identity(handle)?;
        let ordinal = label.checked_sub(first)?.checked_sub((8 + 2 * count) as u64)?;
        if ordinal < 12 { return Some((0, true)); }
        let bore_edge = ordinal - 12;
        (bore_edge < (3 * count) as u64).then(|| ((bore_edge / 3 + 1) as u8, bore_edge % 3 != 2))
    }
}
