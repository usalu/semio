//! 🗂️ Collects one original file table into a shared package before electing a document.
use super::{Files, SourceArchive, StableSource, ValueError, invalid, no_document};
use super::super::{Capture, grant};
use super::super::super::direct_member::DirectMember;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand};
use std::mem::size_of;

#[derive(Clone, Copy, Default)]
enum Phase {
    #[default]
    Classify,
    Direct,
    BindArchive,
    Archive,
    RetireArchive,
    Next { reset_direct: bool },
    Finalize,
    Elect,
    Ready(usize),
}

/// 📦️ Holds the source-wide collection, current input and elected member in their retirement order.
#[derive(Default)]
pub struct SourceArchiveSet {
    reader: SourceArchive,
    direct: DirectMember,
    ordinal: usize,
    phase: Phase,
}

impl SourceArchiveSet {
    /// ⏭️ Advances one original input or the post-collection election.
    pub fn select(
        &mut self, source: &StableSource<Files>, cx: &mut StepContext<'_>,
    ) -> Result<Option<usize>, OriginalTurnFailure> {
        if let Some(capture) = self.reader.package.capture { capture.validate(source, capture.ordinal, cx)?; }
        if let Phase::Ready(member) = self.phase { return Ok(Some(member)); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(None); }
        if self.reader.package.collection.is_none() || !self.reader.package.admission.terminal_is_empty() {
            let Some(files) = source.source(cx)? else { return Ok(None); };
            if files.is_empty() { return Err(no_document().into()); }
            self.reader.package.admit(source, 0, &mut self.reader.original, cx)?;
            return Ok(None);
        }
        let anchor = self.anchor().ok_or_else(|| invalid("package set source is absent"))?;
        let next = match self.phase {
            Phase::Classify => {
                let Some(files) = source.source(cx)? else { return Ok(None); };
                match files.get(self.ordinal) {
                    None => Phase::Finalize,
                    Some((name, _)) if archive_name(name) => Phase::BindArchive,
                    Some(_) => Phase::Direct,
                }
            }
            Phase::Direct => {
                let collection = self.reader.package.collection.as_mut().ok_or_else(|| invalid("package set collection is absent"))?;
                if !self.direct.advance(source, self.ordinal, collection, cx)? { return Ok(None); }
                Phase::Next { reset_direct: true }
            }
            Phase::BindArchive => {
                if !self.bind_archive(source, anchor, cx)? { return Ok(None); }
                Phase::Archive
            }
            Phase::Archive => {
                if !self.reader.package.archive_finished { self.reader.advance_collection(source, self.ordinal, cx)?; }
                if !self.reader.package.archive_finished { return Ok(None); }
                Phase::RetireArchive
            }
            Phase::RetireArchive => {
                if !self.reader.package.envelope.close(source, self.ordinal, cx)? { return Ok(None); }
                Phase::Next { reset_direct: false }
            }
            Phase::Next { reset_direct } => {
                let ordinal = self.ordinal.checked_add(1).ok_or_else(|| invalid("package set ordinal overflow"))?;
                let direct = if reset_direct { size_of::<DirectMember>() } else { 0 };
                if !pay(size_of::<Phase>() + size_of::<usize>() + direct, cx)? { return Ok(None); }
                if reset_direct { self.direct = DirectMember::default(); }
                self.ordinal = ordinal;
                self.phase = Phase::Classify;
                return Ok(None);
            }
            Phase::Finalize => {
                if !self.reader.package.archive_finished {
                    if !pay(size_of::<bool>(), cx)? { return Ok(None); }
                    self.reader.package.archive_finished = true;
                    return Ok(None);
                }
                if !self.reader.package.handoff_snapshot(source, anchor, cx)? { return Ok(None); }
                Phase::Elect
            }
            Phase::Elect => match self.reader.package.select_root(source, anchor, cx)? {
                Some(Some(member)) => Phase::Ready(member),
                Some(None) => return Err(no_document().into()),
                None => return Ok(None),
            },
            Phase::Ready(member) => return Ok(Some(member)),
        };
        if !pay(size_of::<Phase>(), cx)? { return Ok(None); }
        self.phase = next;
        Ok(if let Phase::Ready(member) = self.phase { Some(member) } else { None })
    }

    fn bind_archive(
        &mut self, source: &StableSource<Files>, anchor: usize, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        let package = &mut self.reader.package;
        let capture = package.capture.ok_or_else(|| invalid("package set source is absent"))?;
        capture.validate(source, anchor, cx)?;
        if anchor == self.ordinal { return Ok(true); }
        if !package.envelope.empty() || !package.member.terminal_is_empty() || !package.staged.terminal_is_empty() || package.committed {
            return Err(invalid("previous archive has not settled").into());
        }
        let Some(files) = source.source(cx)? else { return Ok(false); };
        let original = &files.get(anchor).ok_or_else(|| invalid("package set anchor is absent"))?.1;
        if capture.table != files.as_ptr() as usize || capture.count != files.len()
            || capture.bytes != original.as_ptr() as usize || capture.length != original.len()
        {
            return Err(invalid("package set original file table changed").into());
        }
        let bytes = &files.get(self.ordinal).ok_or_else(|| invalid("package set archive is absent"))?.1;
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("package set source epoch is absent"))?;
        if !pay(size_of::<Option<Capture>>() + 3 * size_of::<bool>(), cx)? { return Ok(false); }
        package.capture = Some(Capture {
            epoch, ordinal: self.ordinal, bytes: bytes.as_ptr() as usize, length: bytes.len(),
            accepted_bytes: 0, accepted_files: 0, ..capture
        });
        package.ledger_bound = false;
        package.archive_finished = false;
        package.continuing = false;
        Ok(true)
    }

    fn anchor(&self) -> Option<usize> { self.reader.package.capture.map(|capture| capture.ordinal) }

    /// 🤝️ Lends the elected reader and its source ordinal once package election has settled.
    pub fn selected(&mut self) -> Option<(&mut SourceArchive, usize)> {
        if !matches!(self.phase, Phase::Ready(_)) { return None; }
        let anchor = self.anchor()?;
        Some((&mut self.reader, anchor))
    }

    /// 📏️ Quotes the active original input or the remaining shared package.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.direct.empty() { self.direct.close_demands(body) } else { self.reader.close_demands(body) }
    }

    /// ♻️ Returns the current source child before releasing the admitted package.
    pub fn close(&mut self, source: &StableSource<Files>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.direct.empty() { self.direct.close(cx)?; return Ok(false); }
        if self.reader.empty() { return Ok(true); }
        let anchor = self.anchor().ok_or_else(|| invalid("package set retirement source is absent"))?;
        self.reader.close(source, anchor, cx)
    }

    pub fn empty(&self) -> bool { self.direct.empty() && self.reader.empty() }
}

fn archive_name(name: &str) -> bool {
    name.as_bytes().get(name.len().saturating_sub(4)..).is_some_and(|suffix| suffix.eq_ignore_ascii_case(b".zip"))
}

fn pay(bytes: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
    if !grant(demand, 1, 1, cx) { return Ok(false); }
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
    cx.consume_fuel(1);
    Ok(true)
}

#[cfg(test)]
#[path = "source-set-tests.rs"]
mod tests;
