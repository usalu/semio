//! 📥️ Funded access to the original picker source for a Drawing image import.
use super::App;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
use semio_plugin::app::{ArtifactReservedToolInput, ArtifactReservedToolJobRequest};
use semio_plugin::original_media::{OriginalMediaLoan, PickerPagedRead};

/// 🪪️ Retains only the authenticated paged reader; the request retains its original bytes.
#[derive(Default)]
pub struct DrawingPickerSource { reader: Option<PickerPagedRead> }

impl DrawingPickerSource {
    /// 📥️ Admits the reader or advances one bounded borrowed source page.
    pub fn advance(&mut self, request: &mut ArtifactReservedToolJobRequest<App>, output: &mut [u8], cx: &mut StepContext<'_>) -> Result<Option<usize>, OriginalTurnFailure> {
        let Some(ArtifactReservedToolInput::OriginalPicker { input }) = request.input.as_mut() else { return Err(ValueError::invariant("drawing picker source is absent").into()); };
        let loan = input.loan();
        let live = OriginalMediaLoan { operation_id: loan.operation_id, generation: loan.generation, instance_id: request.app_instance_id, document_id: &request.parent_document_id, base_revision: &request.canonical_base_revision };
        if loan != live { return Err(ValueError::invariant("drawing picker source identity changed").into()); }
        if self.reader.is_none() {
            PickerPagedRead::admit(input, live, &mut self.reader, cx)?;
            return Ok(None);
        }
        self.reader.as_mut().expect("admitted reader").advance(input, live, output, cx)
    }
    /// 📏️ Reads the bound source extent after admission.
    pub fn length(&self) -> Option<usize> { self.reader.as_ref().map(PickerPagedRead::length) }
    /// ♻️ Returns the reader only after the caller funds its retained state transition.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.reader.is_none() { return Ok(true); }
        let bytes = size_of::<Option<PickerPagedRead>>();
        let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
        if !cx.retained_work_can_enter(demand) { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        self.reader = None;
        Ok(true)
    }
}

/// 🧾️ Reports the input prefix retained and the original physical receipt.
pub struct EncodedCopyStep { pub accepted: usize, pub progress: RetainedCloneProgress, pub complete: bool }
/// 📦️ A bounded encoded byte owner for the shared decoder; the picker remains separately owned.
#[derive(semio_framework_value::RetireOwned)]
pub struct DrawingPickerEncoded { bytes: Vec<u8>, extent: usize }
impl DrawingPickerEncoded {
    /// 🌱️ Rejects sources outside the common PNG/JPEG/GIF encoded-byte limit.
    pub fn new(extent: usize) -> Result<Self, ValueError> {
        if !(8..=67_108_864).contains(&extent) { return Err(ValueError::invariant("drawing picker encoded extent refused")); }
        Ok(Self { bytes: Vec::new(), extent })
    }
    /// 📏️ Gives the next original allocation or bounded append demand.
    pub fn next_demand(&self) -> RetirementDemand {
        if self.bytes.capacity() < self.extent { RetirementDemand { capacity_bytes: self.extent, depth: 1, ..Default::default() } }
        else if self.bytes.len() < self.extent { RetirementDemand { copy_bytes: size_of::<usize>() + 1, depth: 1, ..Default::default() } }
        else { RetirementDemand::default() }
    }
    /// ▶️ Pays for one allocation or one bounded copied prefix without changing the source.
    pub fn advance(&mut self, source: &[u8], effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<EncodedCopyStep, ValueError> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            let mut work = semio_framework_value::work::RetainedWorkLedger::new(effect.grant());
            let mut accepted = 0;
            if self.bytes.capacity() < self.extent {
                if effect.remaining_work_units()? > 0 && effect.performed(1)? {
                    work.contiguous(&mut self.bytes, self.extent, effect.actual()).map_err(|error| ValueError::invariant(error).with_retained_progress(work.receipt()))?;
                }
            } else if self.bytes.len() < self.extent {
                let left = self.extent - self.bytes.len();
                if source.len() > left { return Err(ValueError::invariant("drawing picker encoded source overflow")); }
                let credit = work.remaining().maximum_copy_bytes.saturating_sub(size_of::<usize>());
                let fuel = effect.remaining_work_units()?.saturating_sub(1);
                accepted = source.len().min(left).min(4096).min(credit).min(usize::try_from(fuel).unwrap_or(usize::MAX));
                if accepted > 0 && work.copy_bytes(size_of::<usize>() + accepted) {
                    if !effect.performed(1 + accepted as u64)? { return Err(ValueError::invariant("drawing picker encoded work quote changed").with_retained_progress(work.receipt())); }
                    self.bytes.extend_from_slice(&source[..accepted]);
                } else { accepted = 0; }
            } else if !source.is_empty() { return Err(ValueError::invariant("drawing picker encoded source exceeded extent")); }
            Ok(EncodedCopyStep { accepted, progress: work.receipt(), complete: self.bytes.len() == self.extent })
        })();
        let work = effect.performed_since(boundary).expect("drawing picker retains its original Work receipt");
        semio_framework_value::RetainedWorkOutcome { result, work }
    }
    /// 📤️ Hands the exact completed owner to decoder admission under the original copy grant.
    pub fn take(&mut self, grant: semio_framework_value::RetainedCloneGrant) -> Option<(Vec<u8>, RetainedCloneProgress)> {
        let bytes = size_of::<Vec<u8>>() + size_of::<usize>();
        if self.extent == 0 || self.bytes.len() != self.extent || grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 { return None; }
        let output = std::mem::take(&mut self.bytes);
        self.extent = 0;
        Some((output, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    }
}

#[cfg(test)]
mod tests {
 use super::*;
 #[test]
 fn encoded_owner_denies_capacity_and_preserves_partial_bytes() {
  let fixture:serde_json::Value=serde_json::from_str(include_str!("encoded-fixture.json")).unwrap();
  let bytes:Vec<u8>=serde_json::from_value(fixture["bytes"].clone()).unwrap();
  let chunks:Vec<usize>=serde_json::from_value(fixture["chunks"].clone()).unwrap();
  let stock=semio_framework_value::RetainedCloneGrant{maximum_items:100,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:32};
  let mut wallet=semio_framework_value::AuthoringWallet::new(stock,65536);let mut owner=DrawingPickerEncoded::new(bytes.len()).unwrap();
  let denied=semio_framework_value::RetainedCloneGrant{maximum_capacity_bytes:bytes.len()-1,..stock};
  let (turn,_)=wallet.run_settled(denied,65536,|effect|owner.advance(&bytes,effect)).unwrap().unwrap();let step=turn.result.unwrap();assert_eq!(step.accepted,0);assert_eq!(step.progress.retained_capacity_bytes,0);
  let (turn,_)=wallet.run_settled(stock,65536,|effect|owner.advance(&bytes,effect)).unwrap().unwrap();let step=turn.result.unwrap();wallet.post(step.progress).unwrap();assert_eq!(step.accepted,0);
  let mut at=0;for count in chunks{let (turn,_)=wallet.run_settled(stock,65536,|effect|owner.advance(&bytes[at..at+count],effect)).unwrap().unwrap();let step=turn.result.unwrap();wallet.post(step.progress).unwrap();assert_eq!(step.accepted,count);at+=count;}
  let (actual,receipt)=owner.take(stock).unwrap();assert!(receipt.fits(stock));assert_eq!(actual,bytes);assert!(owner.take(stock).is_none());
 }
}
