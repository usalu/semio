//! 🧷 Typed Store-read custody for a pinned XLSX revision future.
use super::{admit_prefix_turn, charge_cursor_turn, ArtifactApp, ArtifactCommandInputs, OriginalTurnFailure, RetirementDemand, SnapshotRead, StepContext, ValueError, XlsxSnapshot, XlsxWorksheetAddress, XlsxWorksheetAuthority, XmlNode};
use std::{mem::size_of, sync::{Arc,Weak}};

/// 📦 Owns the original read and worksheet proof-derived address across revision polls.
pub struct StoreRevisionSource {
    read: Option<SnapshotRead<XlsxSnapshot>>,
    worksheet: Option<XlsxWorksheetAddress>,
    part_index: usize,
    lease: (usize,u16,u64),
    generation: u64,
    revision: [u8;32],
}

/// 🧷 Lets the synchronous host compare each fresh command turn to the captured owner.
pub struct RevisionTurnBinding {owner:Weak<XlsxSnapshot>,lease:(usize,u16,u64),generation:u64,revision:[u8;32]}

impl StoreRevisionSource {
    /// 📏 Quotes the original read/proof handoff, output headers and weak identity alias.
    pub fn capture_demand()->RetirementDemand {
        RetirementDemand {copy_bytes:size_of::<Option<SnapshotRead<XlsxSnapshot>>>()+size_of::<Option<XlsxWorksheetAuthority>>()+size_of::<Option<Self>>()+size_of::<Option<RevisionTurnBinding>>()+size_of::<Weak<XlsxSnapshot>>(),depth:1,..Default::default()}
    }
    /// 🎟️ Takes an unretired `take_current` read only after authority, identity and grant checks.
    pub fn capture<A:ArtifactApp<Snapshot=XlsxSnapshot>>(
        read:&mut Option<SnapshotRead<XlsxSnapshot>>,worksheet:&mut Option<XlsxWorksheetAuthority>,input:&ArtifactCommandInputs<'_,A>,cx:&mut StepContext<'_>,
    )->Result<Option<(Self,RevisionTurnBinding)>,OriginalTurnFailure> {
        let demand=Self::capture_demand();if !admit_prefix_turn(cx,demand){return Ok(None);}
        let source=read.as_ref().ok_or_else(||ValueError::invariant("missing original XLSX snapshot read"))?;
        let proof=worksheet.as_ref().ok_or_else(||ValueError::invariant("missing worksheet authority"))?;
        let owner=input.snapshot_owner.ok_or_else(||ValueError::invariant("missing XLSX snapshot owner"))?;
        let generation=input.operation.generation;let revision=input.operation.canonical_base_revision;
        let lease=source.lease_identity().ok_or_else(||ValueError::invariant("missing original snapshot lease"))?;
        if !source.commit_authority_matches(generation,revision) || !std::ptr::eq(source.get(),input.snapshot) || !std::ptr::eq(owner.as_ref(),input.snapshot) || !proof.matches_snapshot(owner) {
            return Err(ValueError::invariant("XLSX snapshot or worksheet authority changed").into());
        }
        charge_cursor_turn(cx,1,demand.copy_bytes,0,0)?;
        let binding=RevisionTurnBinding{owner:Arc::downgrade(owner),lease,generation,revision};
        let (worksheet,part_index)=worksheet.take().expect("validated worksheet proof").into_parts(owner).expect("validated immutable snapshot proof");
        let read=read.take().expect("validated snapshot read");
        Ok(Some((Self{read:Some(read),worksheet:Some(worksheet),part_index,lease,generation,revision},binding)))
    }
    /// 👁️ Selects the exact proof-derived worksheet part without copying XML or snapshot data.
    pub fn root(&self)->Option<&XmlNode> {
        self.read.as_ref()?.get().xml_parts.get(self.part_index)?.document.root.as_ref()
    }
    /// 🔐 Revalidates the original issuer from inside each funded future poll.
    pub fn issuer_current(&self)->bool {
        self.read.as_ref().is_some_and(|read|read.lease_identity()==Some(self.lease) && read.commit_authority_matches(self.generation,self.revision))
    }
    /// ✅ Checks the paired lease, live issuer and fresh host operation before publication.
    pub fn can_publish<A:ArtifactApp<Snapshot=XlsxSnapshot>>(&self,binding:&RevisionTurnBinding,input:&ArtifactCommandInputs<'_,A>)->bool {
        self.lease==binding.lease && binding.matches(input) && self.issuer_current()
    }
    /// 📤 Returns the same original read and address after all borrowed XML frames have ended.
    pub fn into_parts(mut self)->(SnapshotRead<XlsxSnapshot>,XlsxWorksheetAddress) {
        (self.read.take().expect("captured read is present"),self.worksheet.take().expect("captured worksheet is present"))
    }
}

impl RevisionTurnBinding {
    /// 🔐 Checks fresh host operation and snapshot identity without creating an Arc alias.
    pub fn matches<A:ArtifactApp<Snapshot=XlsxSnapshot>>(&self,input:&ArtifactCommandInputs<'_,A>)->bool {
        input.operation.generation==self.generation && input.operation.canonical_base_revision==self.revision && std::ptr::eq(self.owner.as_ptr(),input.snapshot) && input.snapshot_owner.is_some_and(|owner|std::ptr::eq(Arc::as_ptr(owner),self.owner.as_ptr()))
    }
    /// ♻️ Returns the captured weak alias to its funded retirement owner.
    pub fn into_weak(self)->Weak<XlsxSnapshot>{self.owner}
}
