//! ⚖️ A caller-owned lower bound on encoded replay payload bytes.

/// 📏️ Charges only selected envelope payloads without allowing arithmetic overflow.
pub(super) struct TailPayloadBudget { limit: Option<usize>, used: usize }

impl TailPayloadBudget {
    pub(super) fn new(limit: Option<usize>) -> Self { Self { limit, used: 0 } }

    pub(super) fn charge(&mut self, selected: bool, forward: usize, inverse: usize) -> Result<(), ()> {
        let Some(limit) = self.limit.filter(|_| selected) else { return Ok(()); };
        let next = self.used.checked_add(forward).and_then(|n| n.checked_add(inverse)).ok_or(())?;
        if next > limit { return Err(()); }
        self.used = next;
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn used(&self) -> usize { self.used }
}
