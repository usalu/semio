//! 🧵️ Bounded label remapping for assembled native preview parts.

use super::ComponentReferenceTable;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;

const DOMAINS: [&str; 3] = ["face", "edge", "vertex"];
const MAX_LABELS: usize = 256;

/// 🧵️ Owns bounded native label ordinals across ordered mesh parts without heap allocation.
pub struct PreviewComponentRemap {
    labels: [[u64; MAX_LABELS]; 3],
    lengths: [usize; 3],
    prior_edges: usize,
    source: usize,
    revision: u64,
    domain: usize,
    cursor: usize,
    active: bool,
}
semio_framework_value::artifact_retire_leaf!(PreviewComponentRemap);

fn invalid() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, "preview component labels or source are invalid")
}

impl Default for PreviewComponentRemap {
    fn default() -> Self {
        Self { labels: [[0; MAX_LABELS]; 3], lengths: [0; 3], prior_edges: 0, source: 0, revision: 0, domain: 0, cursor: 0, active: false }
    }
}

impl PreviewComponentRemap {
    /// 📥️ Binds one owned source table and its revision until every label has been visited.
    pub fn begin(&mut self, source: &ComponentReferenceTable, revision: u64) -> Result<(), ValueError> {
        if self.active { return Err(invalid()); }
        self.source = std::ptr::from_ref(source) as usize;
        self.revision = revision;
        self.prior_edges = self.lengths[1];
        self.domain = 0;
        self.cursor = 0;
        self.active = true;
        Ok(())
    }

    /// 📏️ Quotes the next bounded native-label visit.
    pub fn demand(&self) -> RetirementDemand {
        if self.active { RetirementDemand { copy_bytes: std::mem::size_of::<u64>(), depth: 1, ..Default::default() } } else { RetirementDemand::default() }
    }

    /// 🧭️ Visits at most one label or one domain boundary under the supplied grant.
    pub fn step(&mut self, source: &ComponentReferenceTable, revision: u64, grant: RetainedCloneGrant) -> Result<RetainedCloneProgress, ValueError> {
        if !self.active || self.source != std::ptr::from_ref(source) as usize || self.revision != revision { return Err(invalid()); }
        if !retained_clone_grant_admits(grant, self.demand()) { return Ok(Default::default()); }
        let values = source.get(DOMAINS[self.domain]).ok_or_else(invalid)?;
        let mut receipt = RetainedCloneProgress { copied_items: 1, ..Default::default() };
        if let Some(value) = values.get(self.cursor) {
            if value.len() > 20 { return Err(invalid()); }
            let label = value.parse::<u64>().map_err(|_| invalid())?;
            if !self.labels[self.domain][..self.lengths[self.domain]].contains(&label) {
                let slot = self.lengths[self.domain];
                if slot == MAX_LABELS { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "preview component label limit exceeded")); }
                self.labels[self.domain][slot] = label;
                self.lengths[self.domain] += 1;
                receipt.copied_bytes = std::mem::size_of::<u64>();
            }
            self.cursor += 1;
        } else {
            self.cursor = 0;
            self.domain += 1;
            if self.domain == DOMAINS.len() { self.active = false; }
        }
        Ok(receipt)
    }

    /// ✅️ Reports whether the bound source has been fully indexed.
    pub fn part_complete(&self) -> bool { !self.active }

    /// 🏷️ Maps a native persistent label to its stable assembled pick ordinal.
    pub fn ordinal(&self, domain: &str, label: u64) -> Option<u32> {
        let domain = DOMAINS.iter().position(|name| *name == domain)?;
        self.labels[domain][..self.lengths[domain]].iter().position(|value| *value == label).and_then(|index| u32::try_from(index).ok())
    }

    /// 🧵️ Identifies an edge already emitted by an earlier part of the assembly.
    pub fn edge_already_emitted(&self, label: u64) -> bool {
        self.labels[1][..self.prior_edges].contains(&label)
    }

    /// 🔢️ Borrows the ordered native labels for one assembled component domain.
    pub fn labels(&self, domain: &str) -> Option<&[u64]> {
        let domain = DOMAINS.iter().position(|name| *name == domain)?;
        Some(&self.labels[domain][..self.lengths[domain]])
    }
}
