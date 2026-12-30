//! 🧮️ Materializes schema-checked hourly evidence directly under the original Source.

use semio_framework_job::{OriginalTurnFailure, StepContext, receive_original_retained_work};
use semio_framework_value::{DslValue, ErasedSnapshotRetirement, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retirement::{RetireOwned, controlled::ControlledRetirement}};
use semio_s_artifact_norm_din16798_model::{HourlyComfortEvidence, HourlyComfortSample};

const KEYS: [&str; 8] = ["simulationValidation", "testReferenceYear", "referencePoint", "temperatureStratified", "referenceHeightM", "referenceHeightJustification", "adjustableClothing", "samples"];
const SAMPLE_COUNT: usize = 8760;

/// 🎯️ The exact signed zone coordinate and the original decoded value for typed receiving.
#[derive(semio_framework_value::RetireOwned)]
pub struct ParsedHourlySource {
    pub zone_index: usize,
    pub value: DslValue,
}

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, message) }

fn retire_step<T: RetireOwned>(owner: &mut ControlledRetirement<T>, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
    let grant = cx.retained_grant();
    let body = grant.maximum_copy_bytes;
    let demand = owner.selected_demand(body)?;
    if !cx.retained_work_can_enter(demand) { return Ok(()); }
    let birth = owner.requires_original_birth();
    let controlled = ErasedSnapshotRetirement::requires_original_control(owner);
    if !birth && !controlled {
        semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(body, effect))?;
        return Ok(());
    }
    let Some((polled, performed)) = cx.with_original_source_effect(grant, |cx, effect| cx.with_native_retirement(|native| native.with_original_close(|original| Ok::<_, ValueError>(if birth { owner.step_original_birth(original, grant) } else { ErasedSnapshotRetirement::close_original_step(owner, original, body, effect) }))))? else { return Ok(()); };
    let turn = match polled? {
        RetainedWorkPoll::Pending { work } => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work },
        RetainedWorkPoll::Complete(turn) => turn,
    };
    receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result, work: turn.work.max(performed) })?;
    Ok(())
}

pub(super) fn pay(cx: &mut StepContext<'_>, bytes: usize, work: u64) -> Result<bool, OriginalTurnFailure> {
    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
    if cx.fuel_remaining() < work || !progress.fits(cx.retained_grant()) { return Ok(false); }
    cx.consume_retained(progress)?;
    cx.consume_fuel(work);
    Ok(true)
}

pub(super) fn begin_close<T: RetireOwned>(source: &mut Option<T>, close: &mut Option<ControlledRetirement<T>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    if source.is_none() || close.is_some() { return Ok(false); }
    if pay(cx, size_of::<Option<T>>() + size_of::<Option<ControlledRetirement<T>>>(), 1)? { *close = source.take().map(ControlledRetirement::retain); }
    Ok(true)
}

pub(super) fn drive_close<T: RetireOwned>(close: &mut Option<ControlledRetirement<T>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    let Some(owner) = close.as_mut() else { return Ok(false); };
    for _ in 0..64 {
        if owner.terminal_is_empty() { break; }
        let before = (cx.fuel_remaining(), cx.retained_progress());
        retire_step(owner, cx)?;
        if cx.deadline_exceeded() || before == (cx.fuel_remaining(), cx.retained_progress()) {
            return Ok(true);
        }
    }
    if owner.terminal_is_empty() && pay(cx, size_of::<Option<ControlledRetirement<T>>>(), 1)? { close.take(); }
    Ok(true)
}

pub(super) fn close_demand<T: RetireOwned>(source: &Option<T>, close: &Option<ControlledRetirement<T>>, body: usize) -> Result<Option<RetirementDemand>, ValueError> {
    if source.is_some() && close.is_none() { return Ok(Some(RetirementDemand { copy_bytes: size_of::<Option<T>>() + size_of::<Option<ControlledRetirement<T>>>(), depth: 1, ..Default::default() })); }
    if let Some(owner) = close.as_ref() {
        return Ok(Some(if owner.terminal_is_empty() { RetirementDemand { copy_bytes: size_of::<Option<ControlledRetirement<T>>>(), depth: 1, ..Default::default() } } else { owner.selected_demand(body)? }));
    }
    Ok(None)
}

fn number(value: &DslValue) -> Result<f64, ValueError> {
    let DslValue::Number(number) = value else { return Err(invalid("hourly evidence number is required")); };
    let value = number.as_f64();
    if !value.is_finite() { return Err(invalid("hourly evidence number must be finite")); }
    Ok(value)
}

fn sample(value: &DslValue) -> Result<HourlyComfortSample, ValueError> {
    let DslValue::Object(fields) = value else { return Err(invalid("hourly sample must be an object")); };
    if fields.len() != 3 { return Err(invalid("hourly sample requires exactly three fields")); }
    let mut values = [None; 3];
    for (key, value) in fields {
        let index = match key.as_str() { "outdoorMeanC" => 0, "operativeC" => 1, "occupiedFraction" => 2, _ => return Err(invalid("unknown hourly sample field")) };
        if values[index].is_some() { return Err(invalid("duplicate hourly sample field")); }
        values[index] = Some(number(value)?);
    }
    let [Some(outdoor_mean_c), Some(operative_c), Some(occupied_fraction)] = values else { return Err(invalid("hourly sample field is missing")); };
    if !(0.0..=1.0).contains(&occupied_fraction) { return Err(invalid("hourly occupied fraction is outside its schema")); }
    Ok(HourlyComfortSample { outdoor_mean_c, operative_c, occupied_fraction })
}

/// 🧳️ Holds the parsed source until schema-checked direct Source materialization and paid retirement complete.
#[derive(Default)]
pub struct HourlySourceMaterializer {
    parsed: Option<ParsedHourlySource>,
    parsed_close: Option<ControlledRetirement<ParsedHourlySource>>,
    evidence: Option<HourlyComfortEvidence>,
    evidence_close: Option<ControlledRetirement<HourlyComfortEvidence>>,
    fields: [Option<usize>; 8],
    scanned: usize,
    index: usize,
    zone: Option<usize>,
    reserved: bool,
}

impl HourlySourceMaterializer {
    /// ⏭️ Moves one parsed owner, schema field or sample through its original bounded turn.
    pub fn advance(&mut self, input: &mut Option<ParsedHourlySource>, cx: &mut StepContext<'_>) -> Result<Option<(usize, HourlyComfortEvidence)>, OriginalTurnFailure> {
        if cx.should_yield() || cx.is_cancelled() { return Ok(None); }
        if self.parsed.is_none() && self.parsed_close.is_none() && self.zone.is_none() && self.evidence.is_none() {
            let Some(source) = input.as_ref() else { return Ok(None); };
            if !matches!(&source.value, DslValue::Object(fields) if fields.len() == KEYS.len()) { return Err(invalid("hourly evidence requires exactly eight fields").into()); }
            if !pay(cx, size_of::<Option<ParsedHourlySource>>() * 2 + size_of::<Option<usize>>(), 1)? { return Ok(None); }
            let source = input.take().expect("checked original source");
            self.zone = Some(source.zone_index);
            self.parsed = Some(source);
            return Ok(None);
        }
        if self.scanned < KEYS.len() {
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<usize>>() + size_of::<usize>(), ..Default::default() };
            if cx.fuel_remaining() < 8 || !progress.fits(cx.retained_grant()) { return Ok(None); }
            cx.consume_fuel(8);
            let DslValue::Object(fields) = &self.parsed.as_ref().ok_or_else(|| invalid("hourly parsed source absent"))?.value else { return Err(invalid("hourly evidence must be an object").into()); };
            let (key, _) = &fields[self.scanned];
            let index = KEYS.iter().position(|name| *name == key.as_str()).ok_or_else(|| invalid("unknown hourly evidence field"))?;
            if self.fields[index].is_some() { return Err(invalid("duplicate hourly evidence field").into()); }
            cx.consume_retained(progress)?;
            self.fields[index] = Some(self.scanned);
            self.scanned += 1;
            return Ok(None);
        }
        if self.evidence.is_none() {
            let bytes = size_of::<Option<HourlyComfortEvidence>>() + 4 * (size_of::<String>() + size_of::<DslValue>());
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
            if cx.fuel_remaining() < 8 || !progress.fits(cx.retained_grant()) { return Ok(None); }
            cx.consume_fuel(8);
            let DslValue::Object(fields) = &self.parsed.as_ref().ok_or_else(|| invalid("hourly parsed source absent"))?.value else { return Err(invalid("hourly evidence must be an object").into()); };
            let at = |i: usize| -> &DslValue { &fields[self.fields[i].expect("scanned required field")].1 };
            for i in [0, 1, 2, 5] { if !matches!(at(i), DslValue::String(_)) { return Err(invalid("hourly evidence text field is required").into()); } }
            let DslValue::Bool(temperature_stratified) = at(3) else { return Err(invalid("hourly stratification must be boolean").into()); };
            let temperature_stratified = *temperature_stratified;
            let reference_height_m = number(at(4))?;
            if reference_height_m <= 0.0 { return Err(invalid("hourly reference height must be positive").into()); }
            let DslValue::Bool(adjustable_clothing) = at(6) else { return Err(invalid("hourly clothing setting must be boolean").into()); };
            let adjustable_clothing = *adjustable_clothing;
            if !matches!(at(7), DslValue::Array(samples) if samples.len() == SAMPLE_COUNT) { return Err(invalid("hourly evidence requires exactly 8760 samples").into()); }
            cx.consume_retained(progress)?;
            let DslValue::Object(fields) = &mut self.parsed.as_mut().expect("checked parsed source").value else { unreachable!() };
            let mut take_string = |i: usize| match std::mem::replace(&mut fields[self.fields[i].expect("scanned field")].1, DslValue::Null) { DslValue::String(value) => value, _ => unreachable!() };
            self.evidence = Some(HourlyComfortEvidence {
                simulation_validation: take_string(0), test_reference_year: take_string(1), reference_point: take_string(2), temperature_stratified, reference_height_m,
                reference_height_justification: take_string(5), adjustable_clothing, samples: Vec::new(),
            });
            return Ok(None);
        }
        if !self.reserved {
            let grant = cx.retained_grant();
            let capacity = SAMPLE_COUNT.checked_mul(size_of::<HourlyComfortSample>()).ok_or_else(|| invalid("hourly sample capacity overflow"))?;
            let demand = RetirementDemand { copy_bytes: size_of::<Vec<HourlyComfortSample>>() + size_of::<bool>(), capacity_bytes: capacity, depth: 1, ..Default::default() };
            if cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(None); }
            let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| -> Result<RetainedCloneStep, ValueError> {
                if effect.actual().is_some() { return Err(ValueError::invariant("hourly sample allocation marker occupied")); }
                if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let samples = &mut self.evidence.as_mut().expect("materialized metadata").samples;
                *effect.actual() = Some(0);
                samples.try_reserve_exact(SAMPLE_COUNT).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "hourly sample allocation failed"))?;
                let retained_capacity_bytes = samples.capacity() * size_of::<HourlyComfortSample>();
                *effect.actual() = Some(retained_capacity_bytes);
                self.reserved = true;
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes, ..Default::default() };
                if !progress.fits(grant) { return Err(ValueError::invariant("hourly sample allocation exceeded its grant").with_retained_progress(progress)); }
                Ok(RetainedCloneStep::Complete(progress))
            })? else { return Ok(None); };
            receive_original_retained_work(cx, RetainedWorkOutcome { result, work: performed })?;
            return Ok(None);
        }
        if self.index < SAMPLE_COUNT {
            for _ in 0..64 {
                if self.index == SAMPLE_COUNT || cx.should_yield() || cx.is_cancelled() { break; }
                let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<HourlyComfortSample>() + size_of::<usize>(), ..Default::default() };
                if cx.fuel_remaining() < 3 || !progress.fits(cx.retained_grant()) { break; }
                cx.consume_fuel(3);
                let DslValue::Object(fields) = &self.parsed.as_ref().ok_or_else(|| invalid("hourly parsed source absent"))?.value else { return Err(invalid("hourly evidence must be an object").into()); };
                let DslValue::Array(rows) = &fields[self.fields[7].expect("scanned samples")].1 else { return Err(invalid("hourly samples must be an array").into()); };
                let value = sample(&rows[self.index])?;
                cx.consume_retained(progress)?;
                self.evidence.as_mut().expect("materialized metadata").samples.push(value);
                self.index += 1;
            }
            return Ok(None);
        }
        if begin_close(&mut self.parsed, &mut self.parsed_close, cx)? || drive_close(&mut self.parsed_close, cx)? { return Ok(None); }
        if !pay(cx, size_of::<Option<HourlyComfortEvidence>>() + size_of::<Option<usize>>(), 1)? { return Ok(None); }
        let zone = self.zone.take().ok_or_else(|| invalid("hourly source zone absent"))?;
        let evidence = self.evidence.take().expect("materialized evidence");
        Ok(Some((zone, evidence)))
    }

    /// 📏️ Quotes the next cancellation or source retirement transition.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(demand) = close_demand(&self.parsed, &self.parsed_close, body)? { return Ok(demand); }
        if let Some(demand) = close_demand(&self.evidence, &self.evidence_close, body)? { return Ok(demand); }
        Ok(if self.zone.is_some() { RetirementDemand { copy_bytes: size_of::<Option<usize>>(), depth: 1, ..Default::default() } } else { Default::default() })
    }

    /// ♻️ Returns the full parsed tree and any partially constructed evidence under the same Source.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if cx.retirement_should_yield() { return Ok(false); }
        if begin_close(&mut self.parsed, &mut self.parsed_close, cx)? || drive_close(&mut self.parsed_close, cx)? { return Ok(false); }
        if begin_close(&mut self.evidence, &mut self.evidence_close, cx)? || drive_close(&mut self.evidence_close, cx)? { return Ok(false); }
        if self.zone.is_some() && pay(cx, size_of::<Option<usize>>(), 1)? { self.zone.take(); }
        Ok(self.terminal_is_empty())
    }

    /// 🏁️ Confirms no parsed or constructed payload remains.
    pub fn terminal_is_empty(&self) -> bool {
        self.parsed.is_none() && self.parsed_close.is_none() && self.evidence.is_none() && self.evidence_close.is_none() && self.zone.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{Generation, OperationId};
    use semio_framework_value::RetainedCloneGrant;
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;

    fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1 << 20, maximum_depth: 4096 } }
    fn stock() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 2_000_000, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 28, maximum_release_bytes: 1 << 28, maximum_depth: 4096 } }

    fn source(value: &serde_json::Value) -> ParsedHourlySource {
        let json = serde_json::to_string(value).unwrap();
        ParsedHourlySource { zone_index: 2, value: semio_framework_pack_json::from_json_str::<DslValue>(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap() }
    }

    #[test]
    fn original_sample_schema_cases_match_neutral_fixture() {
        let law: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/hourly-source-materializer.json")).unwrap();
        for row in law["sampleCases"].as_array().unwrap() {
            let parsed = source(&row["value"]);
            assert_eq!(sample(&parsed.value).is_ok(), row["valid"].as_bool().unwrap(), "{}", row["name"]);
        }
    }

    #[test]
    fn original_full_year_materializes_and_retires_partial_inputs() {
        let law: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/hourly-source-typed.json")).unwrap();
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/hourly-source-materializer.json")).unwrap();
        let mut expected = law["evidence"].clone();
        let row = &law["sample"];
        let row = serde_json::json!({"outdoorMeanC":row["outdoorMeanC"].as_f64().unwrap(),"operativeC":row["operativeC"].as_f64().unwrap(),"occupiedFraction":row["occupiedFraction"].as_f64().unwrap()});
        expected["samples"] = serde_json::Value::Array(vec![row; law["sampleCount"].as_u64().unwrap() as usize]);
        let mut fixture = OriginalWorkFixture::with_source(OperationId(16805), Generation(1), stock(), || Some(1), u64::MAX, 10_000_000);
        let mut input = Some(source(&expected));
        let mut owner = HourlySourceMaterializer::default();
        let mut output = None;
        let sample_work = cases["sampleWorkUnits"].as_u64().unwrap();
        let batch_max = cases["sampleBatchMax"].as_u64().unwrap() as usize;
        let mut checked_limits = false;
        let mut saw_batch = false;
        for _ in 0..2_000_000 {
            if owner.reserved && owner.index < SAMPLE_COUNT && !checked_limits {
                let before = owner.index;
                let mut one = grant();
                one.maximum_items = 1;
                assert!(fixture.work_turn(one, sample_work - 1, |cx| owner.advance(&mut input, cx)).expect("short sample work").is_none());
                assert_eq!(owner.index, before);
                assert!(fixture.work_turn(one, sample_work, |cx| owner.advance(&mut input, cx)).expect("one sample work").is_none());
                assert_eq!(owner.index, before + 1);
                checked_limits = true;
            }
            let before = owner.index;
            output = fixture.turn(grant(), |cx| owner.advance(&mut input, cx)).expect("original materializer turn");
            let advanced = owner.index - before;
            assert!(advanced <= batch_max);
            saw_batch |= advanced > 1;
            if output.is_some() { break; }
        }
        assert!(checked_limits && saw_batch);
        let (zone, evidence) = output.expect("original full-year evidence");
        assert_eq!(zone, 2);
        assert_eq!(serde_json::to_value(&evidence).unwrap(), expected);
        assert!(input.is_none() && owner.terminal_is_empty());
        fixture.retire_owned(evidence, grant());
        fixture.finish();
        for count in cases["cancelAfter"].as_array().unwrap() {
            let mut fixture = OriginalWorkFixture::with_source(OperationId(16806), Generation(1), stock(), || Some(1), u64::MAX, 10_000_000);
            let mut input = Some(source(&expected));
            let mut owner = HourlySourceMaterializer::default();
            for _ in 0..count.as_u64().unwrap() { fixture.turn(grant(), |cx| owner.advance(&mut input, cx)).expect("partial materializer turn"); }
            for _ in 0..2_000_000 { if fixture.turn(grant(), |cx| owner.close_step(cx)).expect("materializer close") { break; } }
            assert!(owner.terminal_is_empty());
            if let Some(input) = input { fixture.retire_owned(input, grant()); }
            fixture.finish();
        }
    }
}
