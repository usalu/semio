//! 🎟️ Retained metadata and mount receipt for projection capture.
use semio_framework_job::{Operation, OperationId, OriginalSourceBinding, OriginalTurnFailure, StepContext, close_original_effect_step};
use semio_framework_value::{OriginalRetirementFailure, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, SharedUtf8, retained_clone::RetainedCloneClose};
use semio_plugin_decl_emission::ActionMeta;

pub struct ProjectionMount {
    pub source: OriginalSourceBinding,
    pub meta: Option<ActionMeta>,
    pub operation: Option<Operation>,
    pub mount_id: Option<OperationId>,
    close: RetainedCloneClose,
}
impl ProjectionMount {
    pub fn admit(instance: u32, actor: &SharedUtf8, cx: &mut StepContext<'_>) -> Result<Option<Box<Self>>, OriginalTurnFailure> {
        let progress = RetainedCloneProgress {
            copied_items: 1, copied_bytes: size_of::<Option<Box<Self>>>() + size_of::<Self>() + size_of::<bool>(),
            retained_capacity_bytes: size_of::<Self>(), ..Default::default()
        };
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < 2 || grant.maximum_depth == 0
            || grant.maximum_items < 2 || !progress.fits(grant) {
            return Ok(None);
        }
        let mut attached = None;
        cx.with_retained_loan(RetainedCloneGrant {
            maximum_items: grant.maximum_items - progress.copied_items,
            maximum_copy_bytes: grant.maximum_copy_bytes - progress.copied_bytes,
            maximum_capacity_bytes: grant.maximum_capacity_bytes - progress.retained_capacity_bytes,
            ..grant
        }, |cx| cx.with_original_work_loan(cx.fuel_remaining() - 1, u64::MAX, |cx| {
            let Some((turn, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| actor.admit_clone(effect).result)? else {
                return Ok(());
            };
            cx.consume_fuel(work as u64);
            let (actor, lease) = turn.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
            cx.consume_retained(lease)?;
            attached = Some(actor);
            Ok(())
        }))?;
        let Some(actor) = attached else { return Ok(None); };
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        Ok(Some(Box::new(Self {
            source: OriginalSourceBinding::borrow(cx),
            meta: Some(ActionMeta { actor, instance_id: instance, expected_document_revision: None, view_state: None }),
            operation: None, mount_id: None, close: Default::default(),
        })))
    }


    pub fn input_is_empty(&self) -> bool { self.meta.is_none() && self.close.is_empty() }

    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, semio_framework_value::ValueError> {
        if self.input_is_empty() { return Ok(RetirementDemand { copy_bytes: size_of::<Option<Box<Self>>>(), release_bytes: size_of::<Self>(), depth: 1, ..Default::default() }); }
        self.close.next_owner_demands::<ActionMeta>(self.meta.is_some(), &None, body)
    }

    pub fn close_input(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.source.matches(cx) { return Err(semio_framework_value::ValueError::invariant("projection mount cleanup changed its original source").into()); }
        if self.meta.is_none() && self.close.is_empty() { return Ok(true); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close.next_owner_demands::<ActionMeta>(self.meta.is_some(), &None, body)?;
        cx.with_original_retirement(|cx| close_original_effect_step(cx, demand, |effect| {
            if !self.close.is_empty() { return self.close.step_granted(body, effect); }
            let turn = self.close.begin_granted(&mut self.meta, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(OriginalRetirementFailure::from) })
        }))?;
        Ok(self.meta.is_none() && self.close.is_empty())
    }
    pub fn retire(slot: &mut Option<Box<Self>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Some(owner) = slot.as_ref() else { return Ok(true); };
        if !owner.source.matches(cx) { return Err(semio_framework_value::ValueError::invariant("projection mount retirement changed its original source").into()); }
        if !owner.input_is_empty() { return Err(semio_framework_value::ValueError::invariant("projection mount retains action metadata").into()); }
        let progress = RetainedCloneProgress {
            copied_items: 1, copied_bytes: size_of::<Option<Box<Self>>>(), released_bytes: size_of::<Self>(), ..Default::default()
        };
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || cx.retained_grant().maximum_depth == 0
            || !progress.fits(cx.retained_grant()) { return Ok(false); }
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        drop(slot.take());
        Ok(true)
    }
}

#[cfg(test)]
#[test]
fn absent_projection_mount_retires_without_a_grant() {
    use semio_framework_job::{Generation, OriginalJobFixtureCaller};

    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("projection-mount.fixture.json")).unwrap();
    let absent = rows.iter().find(|row| row["present"].as_bool() == Some(false)).unwrap();
    let grant = RetainedCloneGrant {
        maximum_items: 4096,
        maximum_copy_bytes: 1 << 20,
        maximum_capacity_bytes: 1 << 20,
        maximum_release_bytes: 1 << 20,
        maximum_depth: 64,
    };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(1), Generation(1), grant, || Some(1), u64::MAX, 100_000);
    caller.turn(grant, |cx| cx.with_retained_loan(RetainedCloneGrant::default(), |cx| {
        let before = cx.retained_progress();
        assert_eq!(Some(ProjectionMount::retire(&mut None, cx)?), absent["finished"].as_bool());
        assert_eq!(cx.retained_progress(), before);
        Ok(())
    })).unwrap();
    caller.retire(grant);
}
