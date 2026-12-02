//! 🔗 Concrete phase-14 source and identity adapters, staged as a worksheet-identity child module.
use super::*;
use std::mem;
use std::sync::Arc;
use crate::phase14_cut::{CutDispatch, CutIdentity, CutSource};

impl CutIdentity for WorksheetIdentityCursor {
    fn phase(&self)->u8 { self.phase }
    fn part_and_data(&self)->Option<(usize,usize)> { Some((self.worksheet_part_index()?, self.sheet_data_index()?)) }
    fn take_stream(&mut self)->RevisionHashStream { mem::take(&mut self.hash) }
    fn install_stream_and_continue(&mut self, stream:RevisionHashStream) { self.hash=stream; self.phase=15; }
}

impl CutDispatch<Phase14Source> for WorksheetIdentityCursor {
    type Turn<'a> = (&'a str, WorksheetIdentityPaths<'a>, &'a mut [RevisionTreeFrame], usize);
    type Output = Result<(usize, WorksheetIdentityStatus), &'static str>;
    fn dispatch(&mut self, source:&Phase14Source, turn:Self::Turn<'_>)->Self::Output {
        let (sheet,paths,frames,budget)=turn;
        self.advance(source.snapshot(),sheet,paths,frames,budget)
    }
}

/// 📦 Owns the pre-authority Store read; no completed worksheet proof is required.
pub struct Phase14Source {
    read: SnapshotRead<XlsxSnapshot>,
    key: (usize,(usize,u16,u64),u64,[u8;32]),
}
impl Phase14Source {
    pub fn capture<A:ArtifactApp<Snapshot=XlsxSnapshot>>(read:SnapshotRead<XlsxSnapshot>, input:&ArtifactCommandInputs<'_,A>)->Result<Self,SnapshotRead<XlsxSnapshot>> {
        let Some(owner)=input.snapshot_owner else { return Err(read); };
        let Some(lease)=read.lease_identity() else { return Err(read); };
        let generation=input.operation.generation;
        let revision=input.operation.canonical_base_revision;
        if !read.commit_authority_matches(generation,revision) || !std::ptr::eq(read.get(),input.snapshot) || !std::ptr::eq(owner.as_ref(),input.snapshot) { return Err(read); }
        Ok(Self{read,key:(Arc::as_ptr(owner) as usize,lease,generation,revision)})
    }
    /// 🎟️ Moves the original read to one source slot only after a funded Store effect.
    pub fn capture_metered<A:ArtifactApp<Snapshot=XlsxSnapshot>>(
        read:&mut Option<SnapshotRead<XlsxSnapshot>>,output:&mut Option<Self>,input:&ArtifactCommandInputs<'_,A>,cx:&mut StepContext<'_>
    )->Result<bool,OriginalTurnFailure> {
        if output.is_some(){return Err(ValueError::invariant("phase14 source output occupied").into());}
        let Some(source)=read.as_ref() else {return Err(ValueError::invariant("phase14 source read missing").into());};
        let Some(owner)=input.snapshot_owner else {return Err(ValueError::invariant("phase14 owner missing").into());};
        let generation=input.operation.generation;let revision=input.operation.canonical_base_revision;
        if source.lease_identity().is_none() || !source.commit_authority_matches(generation,revision) || !std::ptr::eq(source.get(),input.snapshot) || !std::ptr::eq(owner.as_ref(),input.snapshot) {
            return Err(ValueError::invariant("phase14 source authority changed").into());
        }
        let demand=RetirementDemand{copy_bytes:mem::size_of::<Option<SnapshotRead<XlsxSnapshot>>>()+mem::size_of::<Option<Self>>(),depth:1,..Default::default()};
        if !crate::phase14_handoff::admit(cx,demand,false)? {return Ok(false);}
        let grant=cx.retained_grant();
        let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|->Result<bool,ValueError>{
            if !effect.performed(1)? {return Ok(false);}
            let value=read.take().ok_or_else(||ValueError::invariant("phase14 read disappeared"))?;
            match Self::capture(value,input) {
                Ok(source)=>{*output=Some(source);Ok(true)},
                Err(value)=>{*read=Some(value);Err(ValueError::invariant("phase14 source became stale"))},
            }
        })? else {return Ok(false);};
        cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
        result.map_err(Into::into)
    }
    pub fn matches<A:ArtifactApp<Snapshot=XlsxSnapshot>>(&self,input:&ArtifactCommandInputs<'_,A>)->bool {
        self.current() && self.key.2==input.operation.generation && self.key.3==input.operation.canonical_base_revision &&
        self.key.0==input.snapshot as *const XlsxSnapshot as usize &&
        input.snapshot_owner.is_some_and(|owner| Arc::as_ptr(owner) as usize==self.key.0)
    }
    pub fn snapshot(&self)->&XlsxSnapshot { self.read.get() }
    pub fn into_read(self)->SnapshotRead<XlsxSnapshot> { self.read }
}
impl CutSource for Phase14Source {
    type Key=(usize,(usize,u16,u64),u64,[u8;32]);
    fn key(&self)->Self::Key { self.key }
    fn current(&self)->bool { self.read.lease_identity()==Some(self.key.1) && self.read.commit_authority_matches(self.key.2,self.key.3) }
    fn worksheet_root(&self,part:usize)->Option<&XmlNode> { self.read.get().xml_parts.get(part)?.document.root.as_ref() }
}
