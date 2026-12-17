from pathlib import Path
import hashlib
import json

t=Path(__file__).resolve().parent
g=t/"🗑️generated"
o=g/"rev-driver"
o.mkdir(exist_ok=True)
prior=g/"rev-future"
entries=[]
def patch(s,a,z):
    assert s.count(a)==1,a
    return s.replace(a,z)
def stage(name,s):
    p=o/name
    with p.open("x") as f: f.write(s)
    digest=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
    entries.append({"candidate":name,"prior":digest(prior/name),"sha256":digest(p)})

s=(prior/"revision.rs").read_text()
s=patch(s,"use super::{OriginalWorksheetRead,future_birth::WorksheetFutureCandidate};", "use super::{OriginalWorksheetRead, WorksheetReadView, future_birth::WorksheetFutureCandidate};")
a=s.index("    /// 🎟️ Admits the issuer")
z=s.index("        let demand=Self::demand();",a)
s=s[:a]+"""    /// 🎟️ Admits the original command's owned read on its current Store epoch.
    pub fn receive(source:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if !source.matches_turn(cx)||!source.matches(generation,revision,owner){return Err(ValueError::invariant("worksheet revision source changed").into());}
        let lease=source.lease().ok_or_else(||ValueError::invariant("worksheet revision lease absent"))?;
        Self::receive_inner(generation,revision,owner,lease,output,cx)
    }

    /// 🔒 Admits the reserved request's exact immutable read and already paid strong owner.
    pub fn receive_borrowed(
        read: WorksheetReadView<'_>, source: &ReservedWorksheetRevisionSource, owner: &Arc<XlsxSnapshot>,
        output: &mut Option<Self>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !source.matches_active(read, cx) || !std::ptr::eq(source.snapshot(), owner.as_ref()) {
            return Err(ValueError::invariant("worksheet revision reserved source changed").into());
        }
        Self::receive_inner(read.generation, read.revision, owner, source.lease(), output, cx)
    }

    fn receive_inner(generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,lease:(usize,u16,u64),output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some(){return Err(ValueError::invariant("worksheet revision authority slot occupied").into());}
""" + s[z:]
a=s.index("    /// 🔎 Pays one scheduling check")
s=s[:a]+"""    fn matches_borrowed(&self, read: WorksheetReadView<'_>, cx: &StepContext<'_>) -> bool {
        read.private_preparation && read.binding == self.binding && self.binding.matches(cx)
            && read.lease == Some(self.lease) && read.generation == self.generation && read.revision == self.revision
            && read.retained_scratch_read().is_ok_and(|issued| std::ptr::from_ref(issued.get()) as usize == self.owner)
    }

""" + s[a:]
a=s.index("/// 🎛️ Owns one pinned worker")
whole=s[:a]
s=s[a:]
for name in ("WorksheetRevisionDriver","WorksheetRevisionOwners"):
    s=patch(s,f"pub struct {name}{{",f"pub struct {name}<S: WorksheetRevisionSource = OriginalWorksheetRead> {{")
    s=patch(s,f"impl Drop for {name}{{",f"impl<S: WorksheetRevisionSource> Drop for {name}<S> {{")
    s=patch(s,f"impl {name}{{",f"impl<S: WorksheetRevisionSource> {name}<S> {{")
for name in ("WorksheetRevisionFuture","WorksheetRevisionOutput","WorksheetFutureCandidate","WorksheetRevisionOwners"):
    import re
    s=re.sub(r"\b"+name+r"(?=[>,)])",name+"<S>",s)
s=s.replace("source.lease()!=Some(self.authority.lease)", "source.revision_lease()!=Some(self.authority.lease)")
s=s.replace("source.snapshot() as *const XlsxSnapshot as usize", "source.revision_snapshot() as *const XlsxSnapshot as usize")
a=s.index("    /// ⏭️ Advances one paid metadata")
z=s.index("        cx.original_source_parent()?.validate_borrowed_context(cx)?;",a)
s=s[:a]+"""    fn close_step_inner(&mut self,output:&mut Option<WorksheetRevisionOutput<S>>,cx:&mut StepContext<'_>)->Result<WorksheetRevisionStep,OriginalTurnFailure>{
        if !self.closing||!cx.original_retirement_active(){return Err(ValueError::invariant("worksheet revision close needs original retirement").into());}
        self.step_with_authority(false,output,cx)
    }
    fn step_with_authority(&mut self,current:bool,output:&mut Option<WorksheetRevisionOutput<S>>,cx:&mut StepContext<'_>)->Result<WorksheetRevisionStep,OriginalTurnFailure>{
"""+s[z:]
s=patch(s,"!source.is_some_and(|(generation,revision,owner)|self.authority.matches(generation,revision,owner,cx))","!current")
s=patch(s,"    pub fn begin_close(","    fn begin_close_inner(")
s+="""
impl WorksheetRevisionDriver<OriginalWorksheetRead> {
    /// ⏭ Advances the command driver on its current Store authority.
    pub fn step(&mut self,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,output:&mut Option<WorksheetRevisionOutput>,cx:&mut StepContext<'_>)->Result<WorksheetRevisionStep,OriginalTurnFailure>{
        let current = self.authority.matches(generation,revision,owner,cx);
        self.step_with_authority(current,output,cx)
    }

    /// 🛑 Begins the original command's cancellation on its retirement turn.
    pub fn begin_close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.begin_close_inner(cx)
    }

    /// ♻ Polls the paid command cancellation until the original owners return.
    pub fn close_step(&mut self,output:&mut Option<WorksheetRevisionOutput>,cx:&mut StepContext<'_>)->Result<WorksheetRevisionStep,OriginalTurnFailure>{
        self.close_step_inner(output,cx)
    }
}

impl WorksheetRevisionDriver<ReservedWorksheetRevisionSource> {
    /// ▶ Polls only while the original reserved read and its guarded immutable lease are present.
    pub fn step_borrowed(
        &mut self, read: WorksheetReadView<'_>, output: &mut Option<WorksheetRevisionOutput<ReservedWorksheetRevisionSource>>,
        cx: &mut StepContext<'_>,
    ) -> Result<WorksheetRevisionStep, OriginalTurnFailure> {
        if cx.original_retirement_active() || self.closing || !self.authority.matches_borrowed(read, cx) {
            return Ok(WorksheetRevisionStep::CloseRequired);
        }
        self.step_with_authority(true, output, cx)
    }

    /// 🛑 Starts retirement while the parent still holds the exact original lease.
    pub fn begin_close_borrowed(
        &mut self, read: WorksheetReadView<'_>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.require_retirement_read(read, cx)?;
        self.begin_close_inner(cx)
    }

    /// ♻ Polls the cancellation path with the same original reserved lease.
    pub fn close_step_borrowed(
        &mut self, read: WorksheetReadView<'_>, output: &mut Option<WorksheetRevisionOutput<ReservedWorksheetRevisionSource>>,
        cx: &mut StepContext<'_>,
    ) -> Result<WorksheetRevisionStep, OriginalTurnFailure> {
        self.require_retirement_read(read, cx)?;
        self.close_step_inner(output, cx)
    }

    fn require_retirement_read(&self, read: WorksheetReadView<'_>, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !cx.original_retirement_active() || !self.authority.matches_borrowed(read, cx) {
            return Err(ValueError::invariant("worksheet revision retirement read changed").into());
        }
        Ok(())
    }
}
"""
stage("revision.rs",(whole+s).replace("RetirementDemand,ValueError,ValueRefusalKind};","RetirementDemand,ValueError};",1))
s=(prior/"session.rs").read_text()
s=patch(s,"WorksheetRevisionDriver::receive_demand()", "WorksheetRevisionDriver::<OriginalWorksheetRead>::receive_demand()")
stage("session.rs",s)
with (o/"manifest.json").open("x") as f: json.dump(entries,f,ensure_ascii=False,indent=2)
print(o)
