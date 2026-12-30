use semio_framework::kernel::Effect;
use semio_framework_job::{admit_original_construction_settled, close_original_effect_step, OriginalConstructionAdmission, OriginalConstructionDemand, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use std::fmt::{self, Write};
use std::mem::size_of;

const MIME: &str = "application/octet-stream";
const ENCODING: &str = "retained-byte-range-v1";

#[derive(Default)]
pub(super) struct RetainedPlan {
    birth: OriginalConstructionAdmission,
    phase: u8,
    filename: Option<String>,
    mime: Option<String>,
    data: Option<String>,
    encoding: Option<String>,
    effects: Option<Vec<Effect>>,
    closing_text: Option<ControlledRetirement<String>>,
    closing_effects: Option<ControlledRetirement<Vec<Effect>>>,
}

struct Counter(usize);
impl Write for Counter {
    fn write_str(&mut self, value: &str) -> fmt::Result {
        self.0 = self.0.checked_add(value.len()).ok_or(fmt::Error)?;
        Ok(())
    }
}
fn stem(name: &str) -> &str { name.trim_matches(|c: char| !c.is_alphanumeric() && c != '_') }
fn stem_length(name: &str) -> usize {
    let source = stem(name);
    if source.is_empty() { return 5; }
    source.chars().map(|c| if c.is_alphanumeric() || c == '_' || c == '-' { c.len_utf8() } else { 1 }).sum()
}
fn write_filename(out: &mut impl Write, name: &str) -> fmt::Result {
    let source = stem(name);
    if source.is_empty() { out.write_str("block")?; }
    else { for c in source.chars() { out.write_char(if c.is_alphanumeric() || c == '_' || c == '-' { c } else { '-' })?; } }
    out.write_str(".sbrep")
}
fn write_plan(out: &mut impl Write, url: &str, range: &std::ops::Range<usize>, revision: &[u8;32]) -> fmt::Result {
    out.write_str("{\"version\":1,\"revision\":\"")?;
    for byte in revision { write!(out, "{byte:02x}")?; }
    write!(out, "\",\"url\":\"{url}\",\"offset\":\"{}\",\"length\":\"{}\"}}", range.start, range.len())
}
fn make_text(
    cx: &mut StepContext<'_>, birth: &mut OriginalConstructionAdmission, output: &mut Option<String>, length: usize,
    fill: impl FnOnce(&mut String) -> fmt::Result,
) -> Result<bool, OriginalTurnFailure> {
    let copy = length.checked_add(size_of::<String>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "retained plan extent overflow"))?;
    let demand = OriginalConstructionDemand { items: 1, copy_bytes: copy, capacity_bytes: length, release_bytes: 0, depth: 1 };
    admit_original_construction_settled(cx, birth, output, demand, 1, |_, actual| {
        let result = (|| {
            let mut value = String::new();
            value.try_reserve_exact(length).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "retained plan text allocation refused"))?;
            fill(&mut value).map_err(|_| ValueError::invariant("retained plan text formatting failed"))?;
            if value.len() != length { return Err(ValueError::invariant("retained plan text extent changed")); }
            *actual = Some(value.capacity());
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: value.capacity(), ..Default::default() };
            Ok((value, progress))
        })();
        RetainedWorkOutcome { result, work: 1 }
    })
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn spend(cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<(), OriginalTurnFailure> {
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
    cx.consume_fuel(1); Ok(())
}
impl RetainedPlan {
    pub fn work_demand(&self, url: &str, range: &std::ops::Range<usize>, revision: &[u8;32], name: &str) -> Result<RetirementDemand, ValueError> {
        let length = match self.phase {
            0 => stem_length(name).checked_add(6).ok_or_else(|| ValueError::invariant("retained filename extent overflow"))?,
            1 => MIME.len(),
            2 => { let mut count=Counter(0); write_plan(&mut count,url,range,revision).map_err(|_| ValueError::invariant("retained plan extent overflow"))?; count.0 },
            3 => ENCODING.len(),
            4 => {
                let demand=OriginalConstructionDemand { items: 1, copy_bytes: size_of::<Vec<Effect>>(), capacity_bytes: size_of::<Effect>(), release_bytes: 0, depth: 1 };
                let (quote,_)=semio_framework_job::original_construction_settled_quote::<Vec<Effect>>(demand,1)?;
                return Ok(RetirementDemand { copy_bytes: quote.copy_bytes, capacity_bytes: quote.capacity_bytes, release_bytes: quote.release_bytes, depth: quote.depth });
            }
            5 => return Ok(fixed(size_of::<Effect>() + 4*size_of::<Option<String>>() + size_of::<Option<Vec<Effect>>>())),
            _ => return Ok(Default::default()),
        };
        let copy=length.checked_add(size_of::<String>()).ok_or_else(|| ValueError::invariant("retained plan extent overflow"))?;
        let demand=OriginalConstructionDemand { items: 1, copy_bytes: copy, capacity_bytes: length, release_bytes: 0, depth: 1 };
        let (quote,_)=semio_framework_job::original_construction_settled_quote::<String>(demand,1)?;
        Ok(RetirementDemand { copy_bytes: quote.copy_bytes, capacity_bytes: quote.capacity_bytes, release_bytes: quote.release_bytes, depth: quote.depth })
    }
    pub fn step(&mut self, url: &str, range: std::ops::Range<usize>, revision: [u8;32], name: &str, cx: &mut StepContext<'_>) -> Result<Option<Vec<Effect>>, OriginalTurnFailure> {
        match self.phase {
            0 => { let len = stem_length(name).checked_add(6).ok_or_else(|| ValueError::invariant("retained filename extent overflow"))?; if make_text(cx, &mut self.birth, &mut self.filename, len, |out| write_filename(out, name))? { self.phase = 1; } }
            1 => { if make_text(cx, &mut self.birth, &mut self.mime, MIME.len(), |out| out.write_str(MIME))? { self.phase = 2; } }
            2 => { let mut count=Counter(0); write_plan(&mut count,url,&range,&revision).map_err(|_| ValueError::invariant("retained plan extent overflow"))?; if make_text(cx, &mut self.birth, &mut self.data, count.0, |out| write_plan(out,url,&range,&revision))? { self.phase = 3; } }
            3 => { if make_text(cx, &mut self.birth, &mut self.encoding, ENCODING.len(), |out| out.write_str(ENCODING))? { self.phase = 4; } }
            4 => {
                let bytes = size_of::<Effect>();
                let demand = OriginalConstructionDemand { items: 1, copy_bytes: size_of::<Vec<Effect>>(), capacity_bytes: bytes, release_bytes: 0, depth: 1 };
                if admit_original_construction_settled(cx, &mut self.birth, &mut self.effects, demand, 1, |_, actual| {
                    let result=(|| { let mut values=Vec::<Effect>::new(); values.try_reserve_exact(1).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed,"retained plan effect allocation refused"))?; let capacity=values.capacity()*size_of::<Effect>(); *actual=Some(capacity); Ok((values,RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Vec<Effect>>(), retained_capacity_bytes: capacity, ..Default::default() })) })();
                    RetainedWorkOutcome { result, work: 1 }
                })? { self.phase = 5; }
            }
            5 => {
                let demand=fixed(size_of::<Effect>() + 4*size_of::<Option<String>>() + size_of::<Option<Vec<Effect>>>());
                if cx.should_yield() || cx.fuel_remaining()==0 || !cx.retained_work_can_enter(demand) { return Ok(None); }
                spend(cx,demand)?;
                let effect=Effect::DownloadMediaExport { filename:self.filename.take().unwrap(), mime_type:self.mime.take().unwrap(), data:self.data.take().unwrap(), encoding:Some(self.encoding.take().unwrap()) };
                self.effects.as_mut().unwrap().push(effect);
                self.phase=6;
                return Ok(self.effects.take());
            }
            _ => return Err(ValueError::invariant("retained plan was already published").into()),
        }
        Ok(None)
    }
    pub fn empty(&self) -> bool { self.birth.terminal_is_empty() && self.filename.is_none() && self.mime.is_none() && self.data.is_none() && self.encoding.is_none() && self.effects.is_none() && self.closing_text.is_none() && self.closing_effects.is_none() }
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.birth.terminal_is_empty() { return Ok(self.birth.close_demand()); }
        if let Some(owner)=self.closing_text.as_ref() { return if owner.terminal_is_empty() { Ok(fixed(size_of::<Option<ControlledRetirement<String>>>())) } else { owner.selected_demand(body) }; }
        if let Some(owner)=self.closing_effects.as_ref() { return if owner.terminal_is_empty() { Ok(fixed(size_of::<Option<ControlledRetirement<Vec<Effect>>>>())) } else { owner.selected_demand(body) }; }
        if self.filename.is_some() || self.mime.is_some() || self.data.is_some() || self.encoding.is_some() { return Ok(fixed(size_of::<Option<String>>() + size_of::<Option<ControlledRetirement<String>>>())); }
        if self.effects.is_some() { return Ok(fixed(size_of::<Option<Vec<Effect>>>() + size_of::<Option<ControlledRetirement<Vec<Effect>>>>())); }
        Ok(Default::default())
    }
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.birth.terminal_is_empty() { self.birth.close_step(cx)?; return Ok(false); }
        let body=cx.retained_grant().maximum_copy_bytes; let demand=self.close_demand(body)?;
        if cx.retirement_should_yield() || cx.fuel_remaining()==0 || !cx.retained_work_can_enter(demand) { return Ok(self.empty()); }
        if let Some(owner)=self.closing_text.as_mut() {
            if owner.terminal_is_empty() { spend(cx,demand)?; self.closing_text=None; }
            else { close_original_effect_step(cx,demand,|effect| owner.step(body,effect))?; }
        } else if let Some(owner)=self.closing_effects.as_mut() {
            if owner.terminal_is_empty() { spend(cx,demand)?; self.closing_effects=None; }
            else { close_original_effect_step(cx,demand,|effect| owner.step(body,effect))?; }
        } else if self.filename.is_some() || self.mime.is_some() || self.data.is_some() || self.encoding.is_some() {
            spend(cx,demand)?;
            let text=self.filename.take().or_else(||self.mime.take()).or_else(||self.data.take()).or_else(||self.encoding.take()).unwrap();
            self.closing_text=Some(ControlledRetirement::retain(text));
        } else if self.effects.is_some() {
            spend(cx,demand)?; self.closing_effects=Some(ControlledRetirement::retain(self.effects.take().unwrap()));
        }
        Ok(self.empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_value_testing_allocator as _;
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant};
    const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };

    #[test]
    fn neutral_plan_has_exact_wire_and_paid_closure() {
        let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🧪️retained-byte-range.json")).unwrap();
        let value=&law["plan"]; let url=value["url"].as_str().unwrap();
        let text=value["revision"].as_str().unwrap(); let mut revision=[0;32];
        for (index, byte) in revision.iter_mut().enumerate() { *byte=u8::from_str_radix(&text[index*2..index*2+2],16).unwrap(); }
        let start=value["offset"].as_str().unwrap().parse::<usize>().unwrap(); let length=value["length"].as_str().unwrap().parse::<usize>().unwrap();
        let mut caller=OriginalJobFixtureCaller::admit(OperationId(94),Generation(1),GRANT,semio_framework_job::logical_now_us,u64::MAX,100_000);
        caller.birth_returns(GRANT); let mut decoder=caller.receipted_decoder(GRANT); caller.audit_heap();
        let mut plan=RetainedPlan::default(); let mut output=None;
        for _ in 0..256 {
            if let Some(result)=caller.turn_with_decoder(GRANT,&mut decoder,|cx|plan.step(url,start..start+length,revision,"Panel",cx)).unwrap() { output=Some(result); break; }
        }
        let output=output.expect("plan settled");
        let [Effect::DownloadMediaExport { filename, mime_type, data, encoding }]=output.as_slice() else { panic!("one range plan") };
        assert_eq!(filename,"Panel.sbrep"); assert_eq!(mime_type,MIME); assert_eq!(encoding.as_deref(),law["encoding"].as_str());
        assert_eq!(serde_json::from_str::<serde_json::Value>(data).unwrap(),*value);
        assert!((0..256).any(|_|caller.retirement_turn_with_decoder(GRANT,&mut decoder,|cx|plan.close(cx)).unwrap()));
        let mut closing=ControlledRetirement::retain(output);
        for _ in 0..256 {
            if closing.terminal_is_empty() { break; }
            caller.retirement_turn(GRANT,|cx| { let body=cx.retained_grant().maximum_copy_bytes; let demand=closing.selected_demand(body)?; close_original_effect_step(cx,demand,|effect|closing.step(body,effect))?; Ok(()) }).unwrap();
        }
        assert!(plan.empty() && closing.terminal_is_empty());
        caller.close_decoder(&mut decoder,GRANT); caller.retire(GRANT);
    }
    #[test]
    fn cancellation_retires_each_partial_plan_with_original_receipts() {
        let url=format!("semio-blob:{}:801336b","a".repeat(64));
        for turns in [1,3,5] {
            let mut caller=OriginalJobFixtureCaller::admit(OperationId(95),Generation(1),GRANT,semio_framework_job::logical_now_us,u64::MAX,100_000);
            caller.birth_returns(GRANT); let mut decoder=caller.receipted_decoder(GRANT); caller.audit_heap();
            let mut plan=RetainedPlan::default();
            for _ in 0..turns { assert!(caller.turn_with_decoder(GRANT,&mut decoder,|cx|plan.step(&url,12..52,[3;32],"Panel",cx)).unwrap().is_none()); }
            assert!((0..256).any(|_|caller.retirement_turn_with_decoder(GRANT,&mut decoder,|cx|plan.close(cx)).unwrap()));
            assert!(plan.empty()); caller.close_decoder(&mut decoder,GRANT); caller.retire(GRANT);
        }
    }

}
