//! 📥️ Feeds one exact native file into the original Source's incremental byte-tree verifier.

use semio_framework_blob_folder::{ExactBlobFile, ExactBlobRead, EXACT_BLOB_FRAGMENT_MAX_BYTES};
use semio_framework_replication_mutation::{ByteTreeLink, ByteTreeReceiptVerifier, ByteTreeVerifyAction};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::OriginalSourceTurnIdentity;
use std::mem::size_of;

#[derive(Clone, Copy)]
enum Input { Read, Buffered(usize), End }

/// 🧺️ Retains the exact file and a single fragment under its original Source turn.
pub struct NativeBlobVerification {
    source: OriginalSourceTurnIdentity,
    link: ByteTreeLink,
    file: ExactBlobFile,
    verifier: Option<ByteTreeReceiptVerifier>,
    input: Input,
    fragment: [u8; EXACT_BLOB_FRAGMENT_MAX_BYTES],
}

fn quote(copy_bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
}

fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }

impl NativeBlobVerification {
    /// 📐️ Quotes the fixed receiving slot and descriptor move before constructing the owner.
    pub fn admission_quote() -> (RetirementDemand, u64) {
        (quote(size_of::<Option<Self>>() + size_of::<Option<ExactBlobFile>>()), size_of::<Option<Self>>() as u64)
    }

    /// 🪪️ Moves a pristine descriptor for the exact link into a stable Source-owned slot.
    pub fn admit(
        link: ByteTreeLink,
        file: &mut Option<ExactBlobFile>,
        slot: &mut Option<Self>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        let source = effect.work_source_turn().ok_or_else(|| invalid("native blob verification has no original Source"))?;
        if slot.is_some() { return Err(invalid("native blob verification slot is occupied")); }
        let length = ByteTreeReceiptVerifier::expected_len(&link).map_err(|_| invalid("native blob link extent is invalid"))?;
        if !file.as_ref().is_some_and(|file| file.starts_at(&link.hash, length)) {
            return Err(invalid("native blob descriptor does not start at the expected link"));
        }
        let (demand, work) = Self::admission_quote();
        if !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(Default::default()); }
        *slot = Some(Self {
            source, link, file: file.take().expect("checked descriptor"),
            verifier: None, input: Input::Read, fragment: [0; EXACT_BLOB_FRAGMENT_MAX_BYTES],
        });
        Ok(progress(demand))
    }

    /// 🪙️ Quotes the next descriptor read, verifier admission or hashing action.
    pub fn next_quote(&self) -> (RetirementDemand, u64) {
        let Some(verifier) = self.verifier.as_ref() else { return ByteTreeReceiptVerifier::admission_quote(); };
        match self.input {
            Input::Read => {
                let amount = self.file.next_read_bytes();
                (quote(amount + size_of::<ExactBlobFile>() + size_of::<Input>()), amount as u64 + 1)
            }
            Input::Buffered(length) => {
                let mut next = verifier.quote(length);
                next.demand.copy_bytes += size_of::<Input>();
                (next.demand, next.work + 1)
            }
            Input::End => {
                let next = verifier.quote(0);
                (next.demand, next.work)
            }
        }
    }

    /// 👣️ Advances one descriptor or verification action on the native I/O worker.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if effect.work_source_turn() != Some(self.source) {
            return Err(invalid("native blob verification original Source changed"));
        }
        let (demand, work) = self.next_quote();
        if let Some(verifier) = self.verifier.as_mut() {
            return match self.input {
                Input::Read => {
                    if !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(Default::default()); }
                    let received = self.file.read_step(&mut self.fragment)
                        .map_err(|_| invalid("native blob file extent or read changed").with_retained_progress(progress(demand)))?;
                    self.input = match received {
                        ExactBlobRead::Bytes(length) => Input::Buffered(length),
                        ExactBlobRead::End => Input::End,
                    };
                    Ok(progress(demand))
                }
                Input::Buffered(length) => {
                    if !effect.funds(demand, work)? || !effect.performed(1)? { return Ok(Default::default()); }
                    let (used, mut accepted) = verifier.step(&self.fragment[..length], effect)?;
                    accepted.copied_bytes += size_of::<Input>();
                    if used != length {
                        return Err(invalid("native blob hashing did not consume its complete fragment").with_retained_progress(accepted));
                    }
                    self.input = Input::Read;
                    Ok(accepted)
                }
                Input::End => {
                    if verifier.quote(0).action == ByteTreeVerifyAction::Rejected {
                        return Err(invalid("native blob address verification failed"));
                    }
                    verifier.step(&[], effect).map(|(_, accepted)| accepted)
                }
            };
        }
        let (verifier, accepted) = ByteTreeReceiptVerifier::admit(self.link, effect)?;
        self.verifier = verifier;
        Ok(accepted)
    }

    /// 📤️ Exposes the original verifier for the exact tree handoff after EOF and hash match.
    pub fn verified(&self) -> Option<&ByteTreeReceiptVerifier> {
        if !matches!(self.input, Input::End) { return None; }
        self.verifier.as_ref().filter(|verifier| verifier.verified().is_some())
    }
}

impl semio_framework_value::retirement::RetireOwned for NativeBlobVerification {
    type RetirementCursor = semio_framework_value::retirement::Leaf<Self>;
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::leaf(self) }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(semio_framework_value::retirement::leaf_birth_bytes::<Self>()) }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { size_of::<Self>() }
}

#[cfg(test)]
#[path = "📥️verified-blob-tests.rs"]
mod tests;
