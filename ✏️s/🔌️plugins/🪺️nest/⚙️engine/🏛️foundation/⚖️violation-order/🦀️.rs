//! ⚖️ Budgetable stable ordering for audit violations.

use crate::Violation;

enum AuditOrderStage { Indices, Merge, Ranks, MapRanks, Permute, Done }

/// 📊️ Retained stable ordering of audit violations.
pub struct AuditOrdering {
    stage: AuditOrderStage,
    source: Vec<usize>,
    target: Vec<usize>,
    rank: Vec<usize>,
    width: usize,
    offset: usize,
    left: usize,
    left_end: usize,
    right: usize,
    right_end: usize,
    merging: bool,
    position: usize,
}

impl Default for AuditOrdering {
    fn default() -> Self { Self::new() }
}

impl AuditOrdering {
    /// 🌱️ Starts an empty ordering cursor.
    pub fn new() -> Self {
        Self { stage: AuditOrderStage::Indices, source: Vec::new(), target: Vec::new(), rank: Vec::new(), width: 1, offset: 0, left: 0, left_end: 0, right: 0, right_end: 0, merging: false, position: 0 }
    }

    /// ⏱️ Advances one comparison, move or transition; keep the same violation slice between calls.
    pub fn step(&mut self, violations: &mut [Violation]) -> bool {
        let len = violations.len();
        match self.stage {
            AuditOrderStage::Indices => {
                if self.source.len() < len { self.source.push(self.source.len()); } else { self.stage = AuditOrderStage::Merge; }
            }
            AuditOrderStage::Merge => {
                if self.width >= len {
                    self.stage = AuditOrderStage::Ranks;
                } else if self.offset >= len {
                    std::mem::swap(&mut self.source, &mut self.target);
                    self.target.clear();
                    self.width = self.width.saturating_mul(2);
                    self.offset = 0;
                } else if !self.merging {
                    self.left = self.offset;
                    self.left_end = self.offset.saturating_add(self.width).min(len);
                    self.right = self.left_end;
                    self.right_end = self.left_end.saturating_add(self.width).min(len);
                    self.merging = true;
                } else if self.left < self.left_end || self.right < self.right_end {
                    let left_first = self.right == self.right_end || (self.left < self.left_end && {
                        let a = &violations[self.source[self.left]];
                        let b = &violations[self.source[self.right]];
                        a.kind.cmp(&b.kind).then_with(|| a.instances.cmp(&b.instances)).is_le()
                    });
                    let next = if left_first { let i = self.left; self.left += 1; i } else { let i = self.right; self.right += 1; i };
                    self.target.push(self.source[next]);
                } else {
                    self.offset = self.right_end;
                    self.merging = false;
                }
            }
            AuditOrderStage::Ranks => {
                if self.rank.len() < len { self.rank.push(0); } else { self.position = 0; self.stage = AuditOrderStage::MapRanks; }
            }
            AuditOrderStage::MapRanks => {
                if self.position < len {
                    self.rank[self.source[self.position]] = self.position;
                    self.position += 1;
                } else { self.position = 0; self.stage = AuditOrderStage::Permute; }
            }
            AuditOrderStage::Permute => {
                if self.position == len {
                    self.stage = AuditOrderStage::Done;
                } else if self.rank[self.position] == self.position {
                    self.position += 1;
                } else {
                    let target = self.rank[self.position];
                    violations.swap(self.position, target);
                    self.rank.swap(self.position, target);
                }
            }
            AuditOrderStage::Done => {}
        }
        matches!(self.stage, AuditOrderStage::Done)
    }
}

