//! 🧮️ Produces the exact addressed hourly mutation from paid original materialization.

use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext, receive_original_retained_work};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind, retirement::controlled::ControlledRetirement};
use semio_s_artifact_norm_din16798_model::{Din16798Snapshot, HourlyComfortEvidence};
use semio_s_artifact_norm_din16798_mutations::Din16798Mutation;
use super::hourly_source_materializer::{HourlySourceMaterializer, ParsedHourlySource, begin_close, close_demand, drive_close, pay};

/// 🎟️ Holds the original source and its directly funded typed mutation until publication or retirement.
#[derive(Default)]
pub struct HourlySourceMutation {
    materializer: HourlySourceMaterializer,
    output: Option<HourlyComfortEvidence>,
    zone: Option<usize>,
    zone_id: Option<String>,
    output_close: Option<ControlledRetirement<HourlyComfortEvidence>>,
    zone_close: Option<ControlledRetirement<String>>,
    finished: bool,
}

impl HourlySourceMutation {
    /// ⏭️ Drives the schema materializer and builds the exact authenticated zone mutation.
    pub fn advance(&mut self, source: &mut Option<ParsedHourlySource>, snapshot: &Din16798Snapshot, cx: &mut StepContext<'_>) -> Result<Option<Din16798Mutation>, OriginalTurnFailure> {
        if self.finished { return Err(ValueError::invariant("hourly source mutation already completed").into()); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(None); }
        if self.output.is_none() {
            if let Some((zone, output)) = self.materializer.advance(source, cx)? { self.zone = Some(zone); self.output = Some(output); }
            return Ok(None);
        }
        if self.zone_id.is_none() {
            let index = self.zone.ok_or_else(|| ValueError::invariant("hourly source zone absent"))?;
            let id = &snapshot.zones.get(index).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "hourly source zone changed"))?.id;
            if id.is_empty() || id.len() > 1024 { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "hourly source zone id invalid").into()); }
            let bytes = id.len().checked_add(size_of::<Option<String>>()).ok_or_else(|| ValueError::invariant("zone id receipt overflow"))?;
            let grant = cx.retained_grant();
            let demand = RetirementDemand { copy_bytes: bytes, capacity_bytes: id.len(), depth: 1, ..Default::default() };
            let work = u64::try_from(id.len()).unwrap_or(u64::MAX).saturating_add(1);
            if cx.fuel_remaining() < work || !cx.retained_work_can_enter(demand) { return Ok(None); }
            let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| {
                if effect.actual().is_some() { return Err(ValueError::invariant("zone id allocation marker occupied")); }
                if !effect.performed(work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let mut value = String::new();
                *effect.actual() = Some(0);
                value.try_reserve_exact(id.len()).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "zone id allocation failed"))?;
                *effect.actual() = Some(value.capacity());
                value.push_str(id);
                let capacity = value.capacity();
                self.zone_id = Some(value);
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: capacity, ..Default::default() };
                if !progress.fits(grant) { return Err(ValueError::invariant("zone id allocation exceeded grant").with_retained_progress(progress)); }
                Ok(RetainedCloneStep::Complete(progress))
            })? else { return Ok(None); };
            receive_original_retained_work(cx, RetainedWorkOutcome { result, work: performed })?;
            return Ok(None);
        }
        if !pay(cx, size_of::<Option<HourlyComfortEvidence>>() + size_of::<Option<String>>() + size_of::<Din16798Mutation>() + size_of::<Option<usize>>(), 1)? { return Ok(None); }
        let evidence = self.output.take().expect("checked hourly evidence");
        let zone_id = self.zone_id.take().expect("checked zone id");
        self.zone.take();
        self.finished = true;
        Ok(Some(Din16798Mutation::ChangeZoneHourlyComfort(semio_s_artifact_norm_din16798_mutations::change_zone_hourly_comfort::ChangeZoneHourlyComfort { zone_id, new_hourly_comfort: evidence })))
    }

    /// 📏️ Quotes the next selected cancellation or retirement action.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.materializer.terminal_is_empty() { return self.materializer.close_demand(body); }
        if let Some(demand) = close_demand(&self.output, &self.output_close, body)? { return Ok(demand); }
        if let Some(demand) = close_demand(&self.zone_id, &self.zone_close, body)? { return Ok(demand); }
        Ok(if self.zone.is_some() { RetirementDemand { copy_bytes: size_of::<Option<usize>>(), depth: 1, ..Default::default() } } else { Default::default() })
    }

    /// 🧹️ Retires partial parsed and typed owners through the same original Source.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let before = cx.retained_progress();
        let complete = self.close_step_inner(cx)?;
        let after = cx.retained_progress();
        let progress = RetainedCloneProgress { copied_items: after.copied_items.saturating_sub(before.copied_items), copied_bytes: after.copied_bytes.saturating_sub(before.copied_bytes), retained_capacity_bytes: after.retained_capacity_bytes.saturating_sub(before.retained_capacity_bytes), released_bytes: after.released_bytes.saturating_sub(before.released_bytes) };
        Ok(if complete { InteractiveJobCloseStep::Complete { progress } } else { InteractiveJobCloseStep::Pending { progress } })
    }

    fn close_step_inner(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if cx.retirement_should_yield() { return Ok(false); }
        if !self.materializer.terminal_is_empty() { self.materializer.close_step(cx)?; return Ok(false); }
        if begin_close(&mut self.output, &mut self.output_close, cx)? || drive_close(&mut self.output_close, cx)? { return Ok(false); }
        if begin_close(&mut self.zone_id, &mut self.zone_close, cx)? || drive_close(&mut self.zone_close, cx)? { return Ok(false); }
        if self.zone.is_some() && pay(cx, size_of::<Option<usize>>(), 1)? { self.zone.take(); }
        Ok(self.terminal_is_empty())
    }

    /// 🏁️ Confirms that no parsed or constructed payload remains.
    pub fn terminal_is_empty(&self) -> bool {
        self.materializer.terminal_is_empty() && self.output.is_none() && self.zone.is_none() && self.zone_id.is_none() && self.output_close.is_none() && self.zone_close.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{Generation, OperationId};
    use semio_framework_value::{DslValue, RetainedCloneGrant};
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    use semio_s_artifact_norm_din16798_model::HourlyComfortSample;

    #[test]
    fn original_hourly_source_becomes_the_addressed_zone_mutation() {
        let law: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/hourly-source-typed.json")).unwrap();
        let mut expected = law["evidence"].clone();
        let sample = &law["sample"];
        let sample = serde_json::json!({ "outdoorMeanC": sample["outdoorMeanC"].as_f64().unwrap(), "operativeC": sample["operativeC"].as_f64().unwrap(), "occupiedFraction": sample["occupiedFraction"].as_f64().unwrap() });
        expected["samples"] = serde_json::Value::Array(vec![sample; law["sampleCount"].as_u64().unwrap() as usize]);
        let json = serde_json::to_string(&expected).unwrap();
        let value = semio_framework_pack_json::from_json_str::<DslValue>(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let snapshot = Din16798Snapshot::default();
        let zone_id = snapshot.zones[0].id.clone();
        let mut source = Some(ParsedHourlySource { zone_index: 0, value });
        let vector_bytes = law["sampleCount"].as_u64().unwrap() as usize * size_of::<HourlyComfortSample>();
        let capacity = law["turnCapacityBytes"].as_u64().unwrap() as usize;
        assert_eq!(vector_bytes, law["sampleVectorBytes"].as_u64().unwrap() as usize);
        assert!(capacity / 2 < vector_bytes && vector_bytes <= capacity);
        let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 32_768, maximum_capacity_bytes: capacity, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
        let stock = RetainedCloneGrant { maximum_items: 2_000_000, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 28, maximum_release_bytes: 1 << 28, maximum_depth: 4096 };
        let mut fixture = OriginalWorkFixture::with_source(OperationId(16802), Generation(1), stock, || Some(1), u64::MAX, 10_000_000);
        let mut owner = HourlySourceMutation::default();
        let mut mutation = None;
        for _ in 0..2_000_000 {
            mutation = fixture.turn(grant, |cx| owner.advance(&mut source, &snapshot, cx)).expect("original hourly mutation turn");
            if mutation.is_some() { break; }
        }
        let mutation = mutation.expect("original hourly mutation completed");
        match &mutation {
            Din16798Mutation::ChangeZoneHourlyComfort(change) => {
                assert_eq!(change.zone_id, zone_id);
                assert_eq!(serde_json::to_value(&change.new_hourly_comfort).unwrap(), expected);
            },
            _ => panic!("unexpected mutation"),
        }
        assert!(source.is_none());
        assert!(owner.terminal_is_empty());
        fixture.retire_owned(mutation, grant);
        fixture.finish();
    }

    #[test]
    fn original_hourly_mutation_cancellation_retires_partial_materializer() {
        let law: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/hourly-source-typed.json")).unwrap();
        let mut evidence = law["evidence"].clone();
        evidence["samples"] = serde_json::Value::Array(vec![law["sample"].clone(); law["sampleCount"].as_u64().unwrap() as usize]);
        let json = serde_json::to_string(&evidence).unwrap();
        let snapshot = Din16798Snapshot::default();
        let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 };
        let stock = RetainedCloneGrant { maximum_items: 2_000_000, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 28, maximum_release_bytes: 1 << 28, maximum_depth: 4096 };
        for steps in [1, 10, 50, 200] {
            let value = semio_framework_pack_json::from_json_str::<DslValue>(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
            let mut source = Some(ParsedHourlySource { zone_index: 0, value });
            let mut fixture = OriginalWorkFixture::with_source(OperationId(16803), Generation(1), stock, || Some(1), u64::MAX, 10_000_000);
            let mut owner = HourlySourceMutation::default();
            for _ in 0..steps {
                if let Some(mutation) = fixture.turn(grant, |cx| owner.advance(&mut source, &snapshot, cx)).expect("original mutation turn") { fixture.retire_owned(mutation, grant); break; }
            }
            for _ in 0..2_000_000 {
                if matches!(fixture.turn(grant, |cx| owner.close_step(cx)).expect("original mutation close"), InteractiveJobCloseStep::Complete { .. }) { break; }
            }
            assert!(owner.terminal_is_empty(), "cancelled after {steps} steps");
            if let Some(source) = source { fixture.retire_owned(source, grant); }
            fixture.finish();
        }
    }

}
