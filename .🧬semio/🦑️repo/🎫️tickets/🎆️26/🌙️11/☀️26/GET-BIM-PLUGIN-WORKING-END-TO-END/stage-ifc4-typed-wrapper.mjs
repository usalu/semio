import {createHash} from "node:crypto";import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="stdio-ifc4-typed-wrapper-receiver-delta";
const old="33bcebb28acb207ce93b4e7c0e61d4d47eaf7239e108ae3a763b59915ab43c7e",live="ef255bc75f978a79e50d182e7ec610ab724582233e191a343816aec4def00a96";
const path="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs";
const hash=x=>createHash("sha256").update(x).digest("hex");if(hash(await readFile(path))!==live)throw Error("live preimage changed");
let s=await readFile(join(g,"stdio-ifc4-bounded-aggregate-fixture-delta","objects",old),"utf8");if(hash(s)!==old)throw Error("old object changed");
const a="/// 🧮️ Materializes a fixed-size Part-21 leaf into an IFC4 value under the caller's grant.";
const insert=`/// 🏷️ Retains an owned IFC4 typed name and its already received children.
pub struct Ifc4TypedReceiver {
    operation: semio_framework_job::OperationId, generation: semio_framework_job::Generation, parent: usize,
    payload: semio_framework_value::retirement::controlled::ControlledRetirement<(Option<String>, Option<Vec<IfcValue>>)>,
}
impl Ifc4TypedReceiver {
    /// 🌱️ Admits an empty typed wrapper under the original operation.
    pub fn new(cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Self>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "IFC4 typed receiving cancelled").into()); }
        let parent = cx.original_source_parent()?.source_identity()?;
        if !cx.charge_retained_item(std::mem::size_of::<Option<Self>>(), 0, 0)? { return Ok(None); }
        Ok(Some(Self { operation: cx.operation(), generation: cx.generation(), parent, payload: semio_framework_value::retirement::controlled::ControlledRetirement::retain((None, None)) }))
    }
    fn check(&self, cx: &semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        if self.operation != cx.operation() || self.generation != cx.generation() || self.parent != cx.original_source_parent()?.source_identity()? {
            return Err(semio_framework_value::ValueError::invariant("IFC4 typed receiver authority changed").into());
        }
        Ok(())
    }
    /// 📥️ Moves the caller-authenticated type name into its reserved slot.
    pub fn receive_name(&mut self, name: &mut Option<String>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        self.check(cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "IFC4 typed receiving cancelled").into()); }
        let payload = self.payload.original_mut().ok_or_else(|| ValueError::invariant("IFC4 typed receiver retiring"))?;
        if payload.0.is_some() || name.is_none() { return Err(ValueError::invariant("IFC4 typed name source changed").into()); }
        if !cx.charge_retained_item(2 * std::mem::size_of::<Option<String>>(), 0, 0)? { return Ok(false); }
        payload.0 = name.take(); Ok(true)
    }
    /// 📥️ Moves a complete aggregate's child vector into its reserved slot.
    pub fn receive_children(&mut self, children: &mut Option<IfcValue>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        self.check(cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "IFC4 typed receiving cancelled").into()); }
        let payload = self.payload.original_mut().ok_or_else(|| ValueError::invariant("IFC4 typed receiver retiring"))?;
        if payload.1.is_some() || !matches!(children, Some(IfcValue::Aggregate(_))) { return Err(ValueError::invariant("IFC4 typed children source changed").into()); }
        let bytes = std::mem::size_of::<Option<IfcValue>>() + std::mem::size_of::<Option<Vec<IfcValue>>>();
        if !cx.charge_retained_item(bytes, 0, 0)? { return Ok(false); }
        let Some(IfcValue::Aggregate(items)) = children.take() else { unreachable!() };
        payload.1 = Some(items); Ok(true)
    }
    /// 📤️ Transfers only the complete typed wrapper to its caller.
    pub fn take(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<IfcValue>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        self.check(cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "IFC4 typed receiving cancelled").into()); }
        let payload = self.payload.original_mut().ok_or_else(|| ValueError::invariant("IFC4 typed receiver retiring"))?;
        if payload.0.is_none() || payload.1.is_none() { return Err(ValueError::invariant("IFC4 typed wrapper incomplete").into()); }
        let bytes = std::mem::size_of::<Option<String>>() + std::mem::size_of::<Option<Vec<IfcValue>>>() + std::mem::size_of::<Option<IfcValue>>();
        if !cx.charge_retained_item(bytes, 0, 0)? { return Ok(None); }
        Ok(Some(IfcValue::TypedValue(IfcTypedValue { name: payload.0.take().expect("IFC4 typed name"), items: payload.1.take().expect("IFC4 typed children") })))
    }
    /// 🧾️ Quotes partial payload or frame retirement.
    pub fn close_demand(&self, bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if !self.payload.terminal_is_empty() { return self.payload.selected_demand(bytes); }
        Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() })
    }
    /// ♻️ Returns partial values before the wrapper frame.
    pub fn close_slot(slot: &mut Option<Self>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::InteractiveJobCloseStep;
        let Some(owner) = slot.as_mut() else { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); };
        owner.check(cx)?;
        if !owner.payload.terminal_is_empty() {
            let bytes = cx.retained_grant().maximum_copy_bytes;
            let demand = owner.payload.selected_demand(bytes)?;
            let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.payload.step(bytes, effect))?;
            return Ok(match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step });
        }
        let before = cx.retained_progress(); let reserved = cx.reserved_return_progress();
        if !cx.charge_retirement_retained_item(std::mem::size_of::<Option<Self>>(), 0, 0)? { return Ok(InteractiveJobCloseStep::Blocked); }
        *slot = None;
        Ok(InteractiveJobCloseStep::Complete { progress: cx.fresh_retained_progress_since(before, reserved)? })
    }
}

`;
if(s.split(a).length!==2)throw Error("anchor");s=s.replace(a,insert+a);
const next=hash(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);const u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:hash(u),live,old}));
