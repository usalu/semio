use semio_framework_job::{OriginalTurnFailure, StepContext, receive_original_retained_work};
use semio_framework_value::{
    RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError,
    retained_clone::retained_clone_grant_admits,
};
use semio_framework_value_control_contract::allocation::backing::{allocate_exact_vector, exact_vector_bytes};

struct SelectedEffectBacking<T> {
    slots: usize,
    owner: Option<Vec<T>>,
    ready: bool,
    retirement_refused: bool,
}

impl<T> SelectedEffectBacking<T> {
    fn new(slots: usize) -> Self {
        Self { slots, owner: None, ready: false, retirement_refused: false }
    }

    fn admit(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?;
        if self.retirement_refused {
            return Err(ValueError::invariant("WIT backing retirement did not settle").into());
        }
        if self.owner.is_some() {
            return if self.ready { Ok(true) } else { Err(ValueError::invariant("WIT backing admission did not settle").into()) };
        }
        let bytes = exact_vector_bytes::<T>(self.slots)?;
        let grant = cx.retained_grant();
        let demand = RetirementDemand { items: 1, capacity_bytes: bytes, depth: 1, ..Default::default() };
        if cx.is_cancelled() || cx.should_yield() || !retained_clone_grant_admits(grant, demand) {
            return Ok(false);
        }
        let Some((turn, _)) = cx.with_original_effect(grant, |_, effect| {
            let mut work = 0;
            let result = (|| {
                if !effect.performed(1)? {
                    return Ok(RetainedCloneStep::Progress(Default::default()));
                }
                work = 1;
                let output = allocate_exact_vector(self.slots);
                *effect.actual() = Some(if output.is_ok() { bytes } else { 0 });
                self.owner = Some(output?);
                Ok::<_, ValueError>(RetainedCloneStep::Progress(RetainedCloneProgress {
                    copied_items: 1,
                    retained_capacity_bytes: bytes,
                    ..Default::default()
                }))
            })();
            RetainedWorkOutcome { result, work }
        })? else {
            return Ok(false);
        };
        receive_original_retained_work(cx, turn)?;
        self.ready = self.owner.is_some();
        Ok(self.ready)
    }

    fn commit_exact<A>(
        mut self,
        rows: Vec<A>,
        convert: impl FnMut(A) -> T,
    ) -> Result<Vec<T>, (Self, Vec<A>)> {
        if !self.ready || rows.len() != self.slots {
            return Err((self, rows));
        }
        let mut output = self.owner.take().expect("ready WIT effect backing");
        for row in rows.into_iter().map(convert) {
            output.push(row);
        }
        Ok(output)
    }

    fn retire_empty(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?;
        if self.retirement_refused {
            return Err(ValueError::invariant("WIT backing retirement did not settle").into());
        }
        let Some(owner) = self.owner.as_ref() else { return Ok(true); };
        if !owner.is_empty() {
            return Err(ValueError::invariant("initialized WIT effects need controlled retirement").into());
        }
        let bytes = exact_vector_bytes::<T>(owner.capacity())?;
        let grant = cx.retained_grant();
        let demand = RetirementDemand { items: 1, release_bytes: bytes, depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(grant, demand) {
            return Ok(false);
        }
        let close = cx.with_original_retirement(|cx| Ok(cx.with_original_effect(grant, |_, effect| {
            let mut work = 0;
            let result = (|| {
                if !effect.performed(1)? {
                    return Ok(RetainedCloneStep::Progress(Default::default()));
                }
                work = 1;
                self.ready = false;
                drop(self.owner.take());
                Ok::<_, ValueError>(RetainedCloneStep::Progress(RetainedCloneProgress {
                    copied_items: 1,
                    released_bytes: bytes,
                    ..Default::default()
                }))
            })();
            RetainedWorkOutcome { result, work }
        })?));
        let turn = match close {
            Ok(Some((turn, _))) => turn,
            Ok(None) => return Ok(false),
            Err(failure) => {
                self.retirement_refused = self.owner.is_none();
                return Err(failure);
            }
        };
        if let Err(failure) = receive_original_retained_work(cx, turn) {
            self.retirement_refused = self.owner.is_none();
            return Err(failure);
        }
        Ok(self.owner.is_none())
    }
}
