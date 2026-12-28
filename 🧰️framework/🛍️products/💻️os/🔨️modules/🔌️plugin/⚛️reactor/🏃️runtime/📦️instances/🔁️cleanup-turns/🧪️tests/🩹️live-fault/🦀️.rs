//! 🧪️ A live cleanup fault is taken once and leaves a lane that works again.
use super::*;

#[test]
fn a_live_cleanup_fault_is_taken_once_and_leaves_a_ready_lane() {
    for cause in [RuntimeCleanupFault::PriorOutcome, RuntimeCleanupFault::ZeroProgress] {
        let status = AtomicU8::new(RuntimeMaintenanceStatus::Fault(cause).repr());
        let (prior, stalled, since) = (AtomicU32::new(RUNTIME_MAINTENANCE_ZERO_PROGRESS_LIMIT), AtomicU32::new(3), AtomicU64::new(9));
        assert_eq!(runtime_live_cleanup_take_fault(&status, &prior, &stalled, &since), Some(cause));
        assert_eq!(RuntimeMaintenanceStatus::from_repr(status.load(Ordering::SeqCst)), RuntimeMaintenanceStatus::Ready);
        assert_eq!((prior.load(Ordering::SeqCst), stalled.load(Ordering::SeqCst), since.load(Ordering::SeqCst)), (0, 0, 0));
        assert_eq!(runtime_live_cleanup_take_fault(&status, &prior, &stalled, &since), None);
        assert_eq!(runtime_live_prior_outcome_status(true, &prior, RuntimeMaintenanceStatus::Ready), RuntimeMaintenanceStatus::Ready);
    }
}
