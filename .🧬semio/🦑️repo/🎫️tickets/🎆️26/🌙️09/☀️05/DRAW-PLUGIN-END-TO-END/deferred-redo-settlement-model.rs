use std::{future::{Future, pending}, pin::pin, task::{Context, Poll, Waker}};

struct StepContext<'step> {
    remaining: u64,
    spent: &'step mut u64,
}

struct NativeEncoderWork {
    fuel: u64,
    performed: u64,
}

impl NativeEncoderWork {
    fn perform(&mut self, units: u64) -> Result<(), ()> {
        if units > self.fuel - self.performed {
            return Err(());
        }
        self.performed += units;
        Ok(())
    }
}

struct StepEncoderSettlement<'turn, 'step> {
    context: &'turn mut StepContext<'step>,
    work: NativeEncoderWork,
}

impl<'turn, 'step> StepEncoderSettlement<'turn, 'step> {
    fn new(context: &'turn mut StepContext<'step>) -> Self {
        let work = NativeEncoderWork { fuel: context.remaining, performed: 0 };
        Self { context, work }
    }
}

impl Drop for StepEncoderSettlement<'_, '_> {
    fn drop(&mut self) {
        self.context.remaining -= self.work.performed;
        *self.context.spent += self.work.performed;
    }
}

async fn revalidate_with_original_work<R>(
    context: &mut StepContext<'_>,
    revalidate: impl AsyncFnOnce(&mut NativeEncoderWork) -> R,
) -> R {
    let mut settlement = StepEncoderSettlement::new(context);
    revalidate(&mut settlement.work).await
}

fn ready<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("test future unexpectedly suspended"),
    }
}

#[test]
fn settles_completed_work_on_success_and_operation_error() {
    let mut spent = 0;
    let mut context = StepContext { remaining: 5, spent: &mut spent };
    assert_eq!(ready(revalidate_with_original_work(&mut context, async |work| work.perform(2))), Ok(()));
    assert_eq!(context.remaining, 3);
    let refused = ready(revalidate_with_original_work(&mut context, async |work| {
        work.perform(1)?;
        work.perform(3)
    }));
    assert_eq!(refused, Err(()));
    assert_eq!((context.remaining, *context.spent), (2, 3));
}

#[test]
fn settles_a_completed_hop_when_pending_future_is_dropped() {
    let mut spent = 0;
    let mut context = StepContext { remaining: 5, spent: &mut spent };
    let mut future = Box::pin(revalidate_with_original_work(&mut context, async |work| {
        work.perform(3).unwrap();
        pending::<()>().await;
    }));
    assert!(matches!(future.as_mut().poll(&mut Context::from_waker(Waker::noop())), Poll::Pending));
    drop(future);
    assert_eq!((context.remaining, *context.spent), (2, 3));
}
