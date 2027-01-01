//! 📤️ Exact-source transfer of a completed indexed preview into one session-owned UI text.
use super::*;
use semio_framework_ui_row_thumbnail::IndexedWork;
use semio_plugin::UiText;
use std::fmt::Write;

impl RasterThumbnailSession {
    /// 🔐️ Borrows matching ready cells.
    pub fn encoding_cells(&self, operation: u64, key: &str, version: RasterThumbnailVersion, image: &SemioImageSnapshot) -> Option<&Cells> {
        if self.committed.is_some() { return None; }
        let pending = self.pending.as_ref()?;
        let ready = self.ready.as_ref()?;
        (pending.operation == operation && pending.key[..pending.length] == *key.as_bytes() && ready.version() == version && std::ptr::eq(ready.image(), image)).then(|| ready.cells())
    }

    /// 📏️ Quotes the next text transfer.
    pub fn uri_demands(&self) -> RetirementDemand {
        let bytes = if self.text.is_none() { std::mem::size_of::<Option<UiText>>() + std::mem::size_of::<usize>() } else { 3 };
        RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }
    }

    /// 📬️ Copies a byte from the source-bound cursor.
    pub fn transfer_uri(&mut self, operation: u64, key: &str, version: RasterThumbnailVersion, image: &SemioImageSnapshot, encoder: &IndexedWork, grant: RetainedCloneGrant) -> RetainedWorkOutcome<Option<(bool, RetainedCloneProgress)>, ()> {
        let Some(cells) = self.encoding_cells(operation, key, version, image) else { return RetainedWorkOutcome { result: Ok(None), work: 0 } };
        if !encoder.matches_source(cells) { return RetainedWorkOutcome { result: Ok(None), work: 0 }; }
        let Some(uri) = encoder.result() else { return RetainedWorkOutcome { result: Ok(None), work: 0 } };
        let source = cells as *const Cells as usize;
        if self.text.is_some() && self.text_source != source { return RetainedWorkOutcome { result: Ok(None), work: 0 }; }
        if self.text_done { return RetainedWorkOutcome { result: Ok(Some((true, RetainedCloneProgress::default()))), work: 0 }; }
        let demand = self.uri_demands();
        if !retained_clone_grant_admits(grant, demand) { return RetainedWorkOutcome { result: Err(()), work: 0 }; }
        if self.text.is_none() {
            self.text = Some(UiText::default());
            self.text_source = source;
        } else {
            if self.text_source != source { return RetainedWorkOutcome { result: Ok(None), work: 0 }; }
            let target = self.text.as_mut().expect("text was admitted");
            if target.len() < uri.len() {
                let at = target.len();
                target.write_str(&uri[at..at + 1]).expect("ASCII URI fits its admitted text");
            } else {
                self.text_done = true;
            }
        }
        RetainedWorkOutcome { result: Ok(Some((self.text_done, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))), work: 1 }
    }

    /// 🪪️ Checks the complete sealed generation, revision and incarnation.
    pub fn frontier_matches(&self, generation: u64, revision: &[u8; 32], incarnation: u64) -> bool {
        self.committed.as_ref().is_some_and(|committed| committed.generation == generation && committed.revision == *revision && committed.incarnation == incarnation)
    }

    /// 📏️ Quotes the original committed-result invalidation handoff.
    pub fn replacement_demands() -> RetirementDemand {
        let mut demand = Self::commit_demands(true);
        demand.copy_bytes += std::mem::size_of::<Option<Committed>>();
        demand
    }

    /// ♻️ Retires a result from a different frontier.
    pub fn begin_replacement(&mut self, generation: u64, revision: &[u8; 32], incarnation: u64, grant: RetainedCloneGrant) -> RetainedWorkOutcome<(SessionStep, RetainedCloneProgress), ()> {
        if self.cleanup.is_some() || self.work_cleanup.is_some() || self.text_cleanup.is_some() {
            return RetainedWorkOutcome { result: Ok((SessionStep::CleanupPending, RetainedCloneProgress::default())), work: 0 };
        }
        let Some(committed) = self.committed.as_ref() else { return RetainedWorkOutcome { result: Ok((SessionStep::Noop, RetainedCloneProgress::default())), work: 0 } };
        if committed.generation == generation && committed.revision == *revision && committed.incarnation == incarnation {
            return RetainedWorkOutcome { result: Ok((SessionStep::Noop, RetainedCloneProgress::default())), work: 0 };
        }
        if self.ready.is_none() || self.work.is_some() { return RetainedWorkOutcome { result: Err(()), work: 0 }; }
        let demand = Self::replacement_demands();
        if !retained_clone_grant_admits(grant, demand) { return RetainedWorkOutcome { result: Err(()), work: 0 }; }
        self.cleanup = self.ready.take().map(ControlledRetirement::retain);
        self.text_cleanup = self.text.take().map(ControlledRetirement::retain);
        self.committed = None;
        RetainedWorkOutcome { result: Ok((SessionStep::CleanupPending, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
    }

    /// 🔁️ Retires a different image or key even when the committed document frontier is unchanged.
    pub fn begin_candidate_replacement(&mut self, key: &str, generation: u64, revision: &[u8; 32], incarnation: u64, image: &SemioImageSnapshot, grant: RetainedCloneGrant) -> RetainedWorkOutcome<(SessionStep, RetainedCloneProgress), ()> {
        if self.cleanup.is_some() || self.work_cleanup.is_some() || self.text_cleanup.is_some() {
            return RetainedWorkOutcome { result: Ok((SessionStep::CleanupPending, RetainedCloneProgress::default())), work: 0 };
        }
        if self.committed.is_none() { return RetainedWorkOutcome { result: Ok((SessionStep::Noop, RetainedCloneProgress::default())), work: 0 }; }
        if key.len() > MAX_KEY_BYTES { return RetainedWorkOutcome { result: Err(()), work: 0 }; }
        let work = key.len() as u128 + 34;
        if self.read(key, generation, revision, incarnation, image).is_some() {
            return RetainedWorkOutcome { result: Ok((SessionStep::Noop, RetainedCloneProgress::default())), work };
        }
        if self.ready.is_none() || self.work.is_some() { return RetainedWorkOutcome { result: Err(()), work }; }
        let demand = Self::replacement_demands();
        if !retained_clone_grant_admits(grant, demand) { return RetainedWorkOutcome { result: Err(()), work }; }
        self.cleanup = self.ready.take().map(ControlledRetirement::retain);
        self.text_cleanup = self.text.take().map(ControlledRetirement::retain);
        self.committed = None;
        RetainedWorkOutcome { result: Ok((SessionStep::CleanupPending, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: work + 1 }
    }

    /// 🖼️ Borrows an exact committed URI.
    pub fn read_uri(&self, key: &str, generation: u64, revision: &[u8; 32], incarnation: u64, image: &SemioImageSnapshot) -> Option<&UiText> {
        self.read(key, generation, revision, incarnation, image)?;
        self.text_done.then(|| self.text.as_ref()).flatten()
    }
}
