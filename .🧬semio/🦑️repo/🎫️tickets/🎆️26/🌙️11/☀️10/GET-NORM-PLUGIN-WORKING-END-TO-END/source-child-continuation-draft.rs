use std::mem::ManuallyDrop;
use semio_framework_value_native_owned::owned::NativeReceivingChild;
use semio_framework_value::ValueError;

struct SourceChildContinuation {
    child: ManuallyDrop<NativeReceivingChild<ValueError>>,
    outcome: ManuallyDrop<Option<OriginalNativeReceivingOutcome<OriginalObservedReceivingPoll>>>,
    next: u64,
    pending: Option<u64>,
    retiring: bool,
}

impl SourceChildContinuation {
    fn vacant() -> Self {
        Self { child: ManuallyDrop::new(NativeReceivingChild::default()), outcome: ManuallyDrop::new(None), next: 0, pending: None, retiring: false }
    }

    fn may_start(&self) -> bool {
        !self.retiring && self.outcome.is_none() && self.pending.is_none()
    }

    fn confirmed(&mut self) -> Option<&mut OriginalObservedReceivingPoll> {
        if self.retiring || self.pending != Some(self.next) { return None; }
        self.outcome.as_mut()?.observed_receiving_mut()
    }
}
