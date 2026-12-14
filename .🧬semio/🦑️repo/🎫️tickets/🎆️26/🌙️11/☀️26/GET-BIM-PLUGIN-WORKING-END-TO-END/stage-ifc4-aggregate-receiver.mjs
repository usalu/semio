import {createHash} from "node:crypto";import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="stdio-ifc4-bounded-aggregate-receiver-delta";
const old="16b2eb51aef8fa92937bdceb4207d8c2f1ec7f2ca24a8ff6b68d9f82c91269af",live="ef255bc75f978a79e50d182e7ec610ab724582233e191a343816aec4def00a96";
const path="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs";
const hash=x=>createHash("sha256").update(x).digest("hex");if(hash(await readFile(path))!==live)throw Error("live preimage changed");
let s=await readFile(join(g,"stdio-ifc4-owned-utf8-contract-fixture-delta","objects",old),"utf8");if(hash(s)!==old)throw Error("old object changed");
const a="/// 🧮️ Materializes a fixed-size Part-21 leaf into an IFC4 value under the caller's grant.";
const insert=`/// 🧺️ A bounded IFC4 aggregate receiver. Each supplied child remains the caller's authenticated responsibility.
pub struct Ifc4AggregateReceiver {
    operation: semio_framework_job::OperationId, generation: semio_framework_job::Generation, parent: usize,
    extent: usize, values: std::mem::ManuallyDrop<Option<Vec<IfcValue>>>,
    retiring: Option<semio_framework_value::retirement::controlled::ControlledRetirement<Vec<IfcValue>>>,
}
impl Ifc4AggregateReceiver {
    /// 🌱️ Admits a nonempty collection, up to 1024 children, under the original operation.
    pub fn new(extent: usize, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Self>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "IFC4 aggregate receiving cancelled").into()); }
        if extent == 0 || extent > 1024 { return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "IFC4 aggregate extent requires another receiving lane").into()); }
        let parent = cx.original_source_parent()?.source_identity()?;
        if !cx.charge_retained_item(std::mem::size_of::<Option<Self>>(), 0, 0)? { return Ok(None); }
        Ok(Some(Self { operation: cx.operation(), generation: cx.generation(), parent, extent, values: std::mem::ManuallyDrop::new(Some(Vec::new())), retiring: None }))
    }
    fn check(&self, cx: &semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        if self.operation != cx.operation() || self.generation != cx.generation() || self.parent != cx.original_source_parent()?.source_identity()? {
            return Err(semio_framework_value::ValueError::invariant("IFC4 aggregate authority changed").into());
        }
        Ok(())
    }
    /// 🧱️ Reserves the exact aggregate backing under one item and reports its physical allocation.
    pub fn reserve(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind, RetainedCloneProgress};
        self.check(cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "IFC4 aggregate receiving cancelled").into()); }
        let values = self.values.as_mut().ok_or_else(|| ValueError::invariant("IFC4 aggregate source retired"))?;
        if self.retiring.is_some() || !values.is_empty() { return Err(ValueError::invariant("IFC4 aggregate reserve phase changed").into()); }
        if values.capacity() >= self.extent { return Ok(true); }
        let bytes = self.extent.checked_mul(std::mem::size_of::<IfcValue>()).ok_or_else(|| ValueError::invariant("IFC4 aggregate capacity overflow"))?;
        let grant = cx.retained_grant();
        if cx.should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_capacity_bytes < bytes { return Ok(false); }
        if !cx.charge_work_unit() { return Ok(false); }
        values.try_reserve_exact(self.extent).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "IFC4 aggregate backing allocation failed"))?;
        let actual = values.capacity().checked_mul(std::mem::size_of::<IfcValue>()).ok_or_else(|| ValueError::invariant("IFC4 aggregate physical capacity overflow"))?;
        let receipt = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: actual, ..Default::default() };
        if actual > grant.maximum_capacity_bytes { return Err(semio_framework_job::OriginalTurnFailure::debit_original(ValueError::invariant("IFC4 aggregate allocator exceeded admitted capacity").with_retained_progress(receipt), cx)); }
        cx.consume_retained(receipt)?;
        Ok(false)
    }
    /// 📥️ Moves one already authenticated child into the reserved backing.
    pub fn push(&mut self, child: &mut Option<IfcValue>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        self.check(cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "IFC4 aggregate receiving cancelled").into()); }
        let values = self.values.as_mut().ok_or_else(|| ValueError::invariant("IFC4 aggregate source retired"))?;
        if self.retiring.is_some() || values.capacity() < self.extent || values.len() >= self.extent || child.is_none() { return Err(ValueError::invariant("IFC4 aggregate child phase changed").into()); }
        let bytes = std::mem::size_of::<Option<IfcValue>>() + std::mem::size_of::<IfcValue>() + std::mem::size_of::<Vec<IfcValue>>();
        if !cx.charge_retained_item(bytes, 0, 0)? { return Ok(false); }
        values.push(child.take().expect("IFC4 aggregate child"));
        Ok(true)
    }
    /// 📤️ Transfers only the complete aggregate; the caller owns its retirement.
    pub fn take(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<IfcValue>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        self.check(cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "IFC4 aggregate receiving cancelled").into()); }
        let values = self.values.as_ref().ok_or_else(|| ValueError::invariant("IFC4 aggregate source retired"))?;
        if self.retiring.is_some() || values.len() != self.extent { return Err(ValueError::invariant("IFC4 aggregate incomplete").into()); }
        let bytes = std::mem::size_of::<Option<Vec<IfcValue>>>() + std::mem::size_of::<Option<IfcValue>>();
        if !cx.charge_retained_item(bytes, 0, 0)? { return Ok(None); }
        Ok(Some(IfcValue::Aggregate(self.values.take().expect("IFC4 aggregate backing"))))
    }
    /// 🧾️ Quotes retirement of either partial values, their owner, or the empty frame.
    pub fn close_demand(&self, bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if self.values.is_some() { return Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<Vec<IfcValue>>>() + std::mem::size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<Vec<IfcValue>>>>(), depth: 1, ..Default::default() }); }
        if let Some(owner) = self.retiring.as_ref() {
            if owner.terminal_is_empty() { return Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<Vec<IfcValue>>>>(), depth: 1, ..Default::default() }); }
            return owner.selected_demand(bytes);
        }
        Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() })
    }
    /// ♻️ Returns partial children and backing before the receiver frame.
    pub fn close_slot(slot: &mut Option<Self>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::InteractiveJobCloseStep;
        let Some(owner) = slot.as_mut() else { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); };
        owner.check(cx)?;
        let before = cx.retained_progress(); let reserved = cx.reserved_return_progress();
        if owner.values.is_some() {
            let bytes = std::mem::size_of::<Option<Vec<IfcValue>>>() + std::mem::size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<Vec<IfcValue>>>>();
            if !cx.charge_retirement_retained_item(bytes, 0, 0)? { return Ok(InteractiveJobCloseStep::Blocked); }
            owner.retiring = Some(semio_framework_value::retirement::controlled::ControlledRetirement::retain(owner.values.take().expect("IFC4 aggregate values")));
            return Ok(InteractiveJobCloseStep::Pending { progress: cx.fresh_retained_progress_since(before, reserved)? });
        }
        if let Some(retiring) = owner.retiring.as_mut() {
            if retiring.terminal_is_empty() {
                if !cx.charge_retirement_retained_item(std::mem::size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<Vec<IfcValue>>>>(), 0, 0)? { return Ok(InteractiveJobCloseStep::Blocked); }
                owner.retiring = None;
                return Ok(InteractiveJobCloseStep::Pending { progress: cx.fresh_retained_progress_since(before, reserved)? });
            }
            let bytes = cx.retained_grant().maximum_copy_bytes;
            let demand = retiring.selected_demand(bytes)?;
            let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| retiring.step(bytes, effect))?;
            return Ok(match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step });
        }
        if !cx.charge_retirement_retained_item(std::mem::size_of::<Option<Self>>(), 0, 0)? { return Ok(InteractiveJobCloseStep::Blocked); }
        *slot = None;
        Ok(InteractiveJobCloseStep::Complete { progress: cx.fresh_retained_progress_since(before, reserved)? })
    }
}
impl Drop for Ifc4AggregateReceiver {
    fn drop(&mut self) {
        let empty = self.values.is_none() && self.retiring.is_none();
        assert!(std::thread::panicking() || empty, "IFC4 aggregate receiver requires funded closure");
        if empty { unsafe { std::mem::ManuallyDrop::drop(&mut self.values); } }
    }
}

`;
if(s.split(a).length!==2)throw Error("anchor");s=s.replace(a,insert+a);
const next=hash(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);const u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:hash(u),live,old}));
