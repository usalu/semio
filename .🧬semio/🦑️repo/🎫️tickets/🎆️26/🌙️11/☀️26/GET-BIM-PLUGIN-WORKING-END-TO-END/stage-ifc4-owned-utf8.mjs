import {createHash} from "node:crypto";import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="stdio-ifc4-owned-utf8-receiver-delta";
const old="b601d6430a1e487c3e85d6c4987f82680225b0b6c916df1cae249cbcb547fde8",live="ef255bc75f978a79e50d182e7ec610ab724582233e191a343816aec4def00a96";
const path="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs";
const hash=x=>createHash("sha256").update(x).digest("hex");if(hash(await readFile(path))!==live)throw Error("live preimage changed");
let s=await readFile(join(g,"stdio-ifc4-funded-part21-leaf-delta","objects",old),"utf8");if(hash(s)!==old)throw Error("old object changed");
const a="/// 🧮️ Materializes a fixed-size Part-21 leaf into an IFC4 value under the caller's grant.";
const insert=`/// 🧵️ Receives one caller-authenticated immutable UTF-8 loan into a paid owned string.
pub struct Ifc4OwnedTextReceiver {
    source: (usize, usize), operation: semio_framework_job::OperationId,
    generation: semio_framework_job::Generation, parent: usize,
    buffer: semio_framework_value::RetainedUtf8Buffer, at: usize, closing: bool,
}
impl Ifc4OwnedTextReceiver {
    /// 🌱️ Admits a receiver under the current operation. The caller must lend an authenticated source each turn.
    pub fn new(source: &str, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Self>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "IFC4 text receiving cancelled").into()); }
        let parent = cx.original_source_parent()?.source_identity()?;
        if !cx.charge_retained_item(std::mem::size_of::<Option<Self>>(), 0, 0)? { return Ok(None); }
        Ok(Some(Self { source: (source.as_ptr() as usize, source.len()), operation: cx.operation(), generation: cx.generation(), parent, buffer: semio_framework_value::RetainedUtf8Buffer::new(source.len()), at: 0, closing: false }))
    }
    fn check(&self, cx: &semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::ValueError;
        if cx.operation() != self.operation || cx.generation() != self.generation || cx.original_source_parent()?.source_identity()? != self.parent {
            return Err(ValueError::invariant("IFC4 text receiver authority changed").into());
        }
        Ok(())
    }
    fn check_source(&self, source: &str, cx: &semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        self.check(cx)?;
        if self.source != (source.as_ptr() as usize, source.len()) { return Err(semio_framework_value::ValueError::invariant("IFC4 text receiver source changed").into()); }
        Ok(())
    }
    /// ⏱️ Reserves once, then copies at most sixty source bytes per paid turn.
    pub fn step(&mut self, source: &str, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind, RetainedCloneProgress};
        self.check_source(source, cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "IFC4 text receiving cancelled").into()); }
        if self.closing { return Err(ValueError::invariant("IFC4 text receiver is closing").into()); }
        if self.buffer.original().is_none() {
            if !cx.charge_work_unit() { return Ok(false); }
            let progress = self.buffer.reserve(cx.retained_grant()).map_err(|error| semio_framework_job::OriginalTurnFailure::debit_original(error, cx))?;
            if progress != RetainedCloneProgress::default() { cx.consume_retained(progress)?; }
            return Ok(false);
        }
        if self.at == source.len() { return Ok(true); }
        if !cx.charge_work_units(64) { return Ok(false); }
        let fixed = 2 * std::mem::size_of::<String>() + 2 * std::mem::size_of::<usize>();
        let mut grant = cx.retained_grant();
        grant.maximum_copy_bytes = grant.maximum_copy_bytes.min(fixed + 60);
        let step = self.buffer.append(source, self.at, grant).map_err(|error| semio_framework_job::OriginalTurnFailure::debit_original(error, cx))?;
        if step.progress != RetainedCloneProgress::default() { cx.consume_retained(step.progress)?; }
        self.at = step.end_byte;
        Ok(self.at == source.len())
    }
    /// 📤️ Transfers only a complete string. The caller retains and retires the returned owner.
    pub fn take(&mut self, source: &str, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<String>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        self.check_source(source, cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "IFC4 text receiving cancelled").into()); }
        if self.closing || self.at != source.len() || self.buffer.original().is_none() { return Err(ValueError::invariant("IFC4 text receiver is incomplete").into()); }
        if !cx.charge_work_unit() { return Ok(None); }
        let result = self.buffer.take(cx.retained_grant()).map_err(|error| semio_framework_job::OriginalTurnFailure::debit_original(error, cx))?;
        if let Some((text, progress)) = result { cx.consume_retained(progress)?; return Ok(Some(text)); }
        Ok(None)
    }
    /// 🧾️ Quotes retirement before releasing the receiver frame.
    pub fn close_demand(&self, bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if self.closing && self.buffer.terminal_is_empty() { return Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() }); }
        if !self.closing { return Ok(semio_framework_value::RetirementDemand { copy_bytes: 2 * std::mem::size_of::<bool>(), depth: 1, ..Default::default() }); }
        self.buffer.close_demand(bytes)
    }
    /// ♻️ Returns partial output and then the receiver frame under the original operation.
    pub fn close_slot(slot: &mut Option<Self>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        let Some(owner) = slot.as_mut() else { return Ok(semio_framework_job::InteractiveJobCloseStep::Complete { progress: Default::default() }); };
        owner.check(cx)?;
        let before = cx.retained_progress(); let reserved = cx.reserved_return_progress();
        if !owner.closing {
            if !cx.charge_retirement_retained_item(2 * std::mem::size_of::<bool>(), 0, 0)? { return Ok(semio_framework_job::InteractiveJobCloseStep::Blocked); }
            owner.buffer.begin_close(); owner.closing = true;
            return Ok(semio_framework_job::InteractiveJobCloseStep::Pending { progress: cx.fresh_retained_progress_since(before, reserved)? });
        }
        if !owner.buffer.terminal_is_empty() {
            let bytes = cx.retained_grant().maximum_copy_bytes;
            let demand = owner.buffer.close_demand(bytes)?;
            let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.buffer.close_step(effect))?;
            return Ok(match step { semio_framework_job::InteractiveJobCloseStep::Complete { progress } => semio_framework_job::InteractiveJobCloseStep::Pending { progress }, step => step });
        }
        if !cx.charge_retirement_retained_item(std::mem::size_of::<Option<Self>>(), 0, 0)? { return Ok(semio_framework_job::InteractiveJobCloseStep::Blocked); }
        *slot = None;
        Ok(semio_framework_job::InteractiveJobCloseStep::Complete { progress: cx.fresh_retained_progress_since(before, reserved)? })
    }
}

`;
if(s.split(a).length!==2)throw Error("anchor");s=s.replace(a,insert+a);
const next=hash(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);const u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:hash(u),live,old}));
