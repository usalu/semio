//! ⛽️ Cooperative stepping of mesh operations: an operation written as a future yields between chunks of elements, so a host advances it in
//! turns of a given budget, shows progress and cancels by dropping it. The same future run without a budget is the synchronous operation,
//! hence both forms share one implementation. No runtime is involved: a [`Stepped`] is polled by its owner.

use std::future::{poll_fn, Future};
use std::pin::{pin, Pin};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

/// ⛽️ Elements one unit of fuel pays for in the linear passes of an operation.
pub const FUEL_CHUNK: usize = 256;

#[derive(Default)]
struct Meter {
    left: AtomicU64,
    spent: AtomicU64,
}

/// ⛽️ The budget a stepped operation draws from.
#[derive(Clone)]
pub struct Fuel(Arc<Meter>);

impl Fuel {
    fn new(left: u64) -> Self {
        Self(Arc::new(Meter { left: AtomicU64::new(left), spent: AtomicU64::new(0) }))
    }

    /// 🔥️ Takes one unit, suspending while the budget is empty.
    pub async fn burn(&self) {
        poll_fn(|_| {
            let left = self.0.left.load(Ordering::Relaxed);
            if left == 0 {
                return Poll::Pending;
            }
            self.0.left.store(left - 1, Ordering::Relaxed);
            self.0.spent.fetch_add(1, Ordering::Relaxed);
            Poll::Ready(())
        })
        .await;
    }

    /// 🔥️ Takes one unit at the start of every `chunk` elements of a pass.
    pub async fn every(&self, index: usize, chunk: usize) {
        if index % chunk == 0 {
            self.burn().await;
        }
    }

    /// 🔥️ Takes one unit at the start of every [`FUEL_CHUNK`] elements of a pass.
    pub async fn at(&self, index: usize) {
        self.every(index, FUEL_CHUNK).await;
    }
}

/// 🪜️ An operation advanced in turns; dropping it discards all of its work.
pub struct Stepped<T> {
    fuel: Fuel,
    work: Pin<Box<dyn Future<Output = T> + Send>>,
    output: Option<T>,
}

impl<T: 'static> Stepped<T> {
    /// 🌱️ Prepares the operation `start` describes without running it.
    pub fn new<F: Future<Output = T> + Send + 'static>(start: impl FnOnce(Fuel) -> F) -> Self {
        let fuel = Fuel::new(0);
        Self { work: Box::pin(start(fuel.clone())), fuel, output: None }
    }

    /// 🪜️ Runs until `budget` units are spent or the operation ends; returns whether it ended.
    pub fn step(&mut self, budget: u64) -> bool {
        if self.output.is_none() {
            self.fuel.0.left.store(budget, Ordering::Relaxed);
            if let Poll::Ready(output) = self.work.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
                self.output = Some(output);
                self.work = Box::pin(std::future::pending());
            }
        }
        self.output.is_some()
    }

    /// 📏️ Units spent so far.
    pub fn spent(&self) -> u64 {
        self.fuel.0.spent.load(Ordering::Relaxed)
    }

    /// 📦️ The result, once, after [`Self::step`] reported the end.
    pub fn take(&mut self) -> Option<T> {
        self.output.take()
    }
}

/// 🏁️ Runs a stepping operation to its end on this thread.
pub(crate) fn complete<T>(start: impl AsyncFnOnce(&Fuel) -> T) -> T {
    let fuel = Fuel::new(u64::MAX);
    let mut work = pin!(start(&fuel));
    loop {
        if let Poll::Ready(output) = work.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            return output;
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
