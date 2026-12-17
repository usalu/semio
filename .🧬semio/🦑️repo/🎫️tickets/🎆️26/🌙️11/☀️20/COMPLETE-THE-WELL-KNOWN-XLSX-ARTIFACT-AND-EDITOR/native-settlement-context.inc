
impl StepContext<'_> {
 /// 🧾️ Pays one copy-only settlement under the resident decoder's original Work and preserves the complete receiving outcome.
 pub fn with_native_settlement(
  &mut self,
  output: &mut Option<Outcome>,
  demand: RetirementDemand,
  work: u64,
  apply: impl FnOnce(&mut semio_framework_value_control_contract::RetainedAllocationEffect<'_>)
      -> semio_framework_value_retained_clone::RetainedWorkOutcome,
 ) -> Result<bool, Failure> {
  use semio_framework_value_control_contract::{invocation_extent, ORIGINAL_INVOCATION_WORK};
  use semio_framework_value_retained_clone::{retained_clone_grant_admits, RetainedCloneStep};

  if output.is_some() || demand.capacity_bytes != 0 || demand.release_bytes != 0 || work == 0 {
   return Err(ValueError::invariant("native settlement requires an empty receipt and one copy-only work quote").into());
  }
  let (body, _) = Self::native_retirement_quote(demand, work);
  let (outer, fuel) = invocation_extent(body, work)?;
  let mut reported = P::default();
  let mut apply = Some(apply);
  let mut body_work = None;
  let mut receive = |effect: &mut semio_framework_value_control_contract::RetainedAllocationEffect<'_>| {
   let apply = apply.take().ok_or_else(|| ValueError::invariant("native settlement ran twice"))?;
   let boundary = effect.performed_boundary();
   let turn = apply(effect);
   reported = turn.result.as_ref().map_or_else(|error| error.retained_progress(), |step| step.progress());
   let observed = effect.performed_since(boundary)?;
   body_work = Some(observed);
   if observed != turn.work {
    return Err(ValueError::invariant("native settlement work differs from the original receipt").with_retained_progress(reported));
   }
   turn.result.map(|_: RetainedCloneStep| ())
  };
  let validate = |offered: G| {
   if retained_clone_grant_admits(offered, RetirementDemand {
    capacity_bytes: outer.maximum_capacity_bytes,
    copy_bytes: outer.maximum_copy_bytes,
    release_bytes: outer.maximum_release_bytes,
    depth: outer.maximum_depth,
   }) { Ok(()) } else { Err(ValueError::invariant("native settlement was offered an incomplete original grant")) }
  };

  let mut native_work = None;
  let call = if self.original_retirement_active() {
   self.original_receiving_outcome_exact(
    output, Some((outer, fuel)), Self::quote_floor(outer),
    Operation::Recover(&mut |native, offered, available| {
     if available < fuel { return Ok(()); }
     validate(offered)?;
     match native.with_original_effect_reported(demand, work, &mut receive)? {
      Some((result, observed)) => { native_work = Some(observed); result }
      None => Ok(()),
     }
    }), true, None, None,
   )
  } else {
   self.with_native_receiving_exact(output, (outer, fuel), |native, offered| {
    validate(offered)?;
    match native.with_effect_reported(body, work, |_, effect| receive(effect))? {
     Some((result, observed)) => { native_work = Some(observed); result }
     None => Ok(()),
    }
   })
  };

  let post = self.receiving_issued_grant().map_or(Ok(()), |issued| {
   let already = self.receiving_child_progress();
   let delta = semio_framework_job_receiving::retained_delta(reported, already);
   self.consume_receiving_retained(issued, already.checked_add(delta)?)
  });
  let opened = call?;
  post?;
  if let (Some(body), Some(total)) = (body_work, native_work) {
   if body.checked_add(u128::from(ORIGINAL_INVOCATION_WORK)) != Some(total) {
    return Err(ValueError::invariant("native settlement reply handoff was not accounted").with_retained_progress(reported).into());
   }
  }
  Ok(opened && body_work.is_some_and(|work| work != 0))
 }
}
