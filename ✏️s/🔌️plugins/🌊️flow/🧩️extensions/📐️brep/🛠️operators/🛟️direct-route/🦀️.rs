//! 🛟️ The brep part of the direct-route rule ([`neural_engine::admit_with_direct_route`]): which operator has a stepped plan
//! behind its certified route, one module per family. Without one the operator's own `evaluate` runs as one announced call.

use neural_engine::{admit_with_direct_route, DirectRoute, Dictionary, EvalError, Operator, OperatorPlanAdmission, RetainedCloneGrant, RetainedCloneProgress};
use semio_s_spatial_kernel_semio_session::Session;

use super::staged::{Plan, Staged};

#[path = "🔄️transforms/🦀️.rs"]
mod transforms;
#[path = "🧹️sweeps/🦀️.rs"]
mod sweeps;
#[path = "🧲️features/🦀️.rs"]
mod features;
#[path = "📏️measures/🦀️.rs"]
mod measures;
#[path = "📂️exchange/🦀️.rs"]
mod exchange;
#[path = "➰️curves/🦀️.rs"]
mod curves;

/// 🗺️ The stepped plan a family declares for `operation`.
pub(crate) fn plan(operation: &str) -> Option<Plan> {
    [transforms::plan, sweeps::plan, features::plan, measures::plan, exchange::plan, curves::plan].into_iter().find_map(|family| family(operation))
}

/// ☝️ The direct evaluation of an operation that exists only as stages: they are drained in one call.
pub(crate) fn evaluate_staged(operation: &str, session: &Session, input: &neural_engine::Dictionary) -> Result<neural_engine::Dictionary, EvalError> {
    let plan = plan(operation).ok_or_else(|| EvalError::InvalidInput(format!("{operation} has no stepped plan")))?;
    Staged::new(session, plan).evaluate(input)
}

/// 📏️ Bounds the size of the operator a route of `Whole` builds.
pub(crate) fn operator_bytes<Whole>() -> usize {
    size_of::<Whole>().max(size_of::<Staged>())
}

#[cfg(feature = "testkit")]
thread_local! {
    static CERTIFIED_ONLY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 🧪️ Restores the route behind certified jobs when dropped.
#[cfg(feature = "testkit")]
pub struct CertifiedRoutesOnly(bool);

#[cfg(feature = "testkit")]
impl Drop for CertifiedRoutesOnly {
    fn drop(&mut self) {
        CERTIFIED_ONLY.set(self.0);
    }
}

/// 🧪️ Admits certified jobs alone on this thread, for the laws of what a certified planner accepts and refuses.
#[cfg(feature = "testkit")]
pub fn certified_routes_only() -> CertifiedRoutesOnly {
    CertifiedRoutesOnly(CERTIFIED_ONLY.replace(true))
}

#[cfg(feature = "testkit")]
thread_local! {
    static DIRECT_ONLY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 🧪️ Restores the certified jobs in front of the direct route when dropped.
#[cfg(feature = "testkit")]
pub struct DirectRoutesOnly(bool);

#[cfg(feature = "testkit")]
impl Drop for DirectRoutesOnly {
    fn drop(&mut self) {
        DIRECT_ONLY.set(self.0);
    }
}

/// 🧪️ Admits the direct route alone on this thread, for the laws of the stages behind a certified job that would accept.
#[cfg(feature = "testkit")]
pub fn direct_routes_only() -> DirectRoutesOnly {
    DirectRoutesOnly(DIRECT_ONLY.replace(true))
}

/// 🧪️ Whether a family declares a stepped plan for `operation`.
#[cfg(feature = "testkit")]
pub fn direct_route_is_stepped(operation: &str) -> bool {
    plan(operation).is_some()
}

/// 🛂️ Admits the certified job of `operation` with its direct route behind it.
pub(crate) fn admit(
    operation: &str,
    session: &Session,
    whole: impl FnOnce() -> Box<dyn Operator>,
    whole_bytes: usize,
    input: Dictionary,
    grant: RetainedCloneGrant,
    certified: impl FnOnce(Dictionary, RetainedCloneGrant) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)>,
) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)> {
    #[cfg(feature = "testkit")]
    if CERTIFIED_ONLY.get() {
        return certified(input, grant);
    }
    let direct = || match plan(operation) {
        Some(plan) => DirectRoute::Stepped(Box::new(Staged::new(session, plan))),
        None => DirectRoute::Whole(whole()),
    };
    #[cfg(feature = "testkit")]
    if DIRECT_ONLY.get() {
        return neural_engine::admit_route(direct(), input, grant);
    }
    admit_with_direct_route(input, grant, whole_bytes.max(size_of::<Staged>()), certified, direct)
}
