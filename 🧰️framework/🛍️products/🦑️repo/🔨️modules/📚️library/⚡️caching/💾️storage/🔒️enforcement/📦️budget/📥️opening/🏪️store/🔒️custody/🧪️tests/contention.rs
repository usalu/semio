use super::*;
use semio_framework_repo_cache_store::UnavailableCheck;
use std::cell::Cell;

fn error(name:&str)->GraphReservationError {
    match name {
        "lease-transaction" => GraphReservationError::Unavailable(UnavailableCheck::LeaseTransaction),
        "host-boot" => GraphReservationError::Unavailable(UnavailableCheck::HostBoot),
        "changed" => GraphReservationError::Changed,
        "invalid" => GraphReservationError::Invalid,
        other => panic!("unknown refusal {other}"),
    }
}

#[test]
fn transient_lease_refusals_are_retried_with_bounded_backoff() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("contention.json")).unwrap();
    let notices = Cell::new(0);
    let progress = |_:&str| notices.set(notices.get()+1);
    let never = || false;
    let queue = Queue { directory:Path::new("/"), owner:"test".into(), cancelled:&never, progress:&progress };
    let mut pace = Pace::new();
    for expected in corpus["delays"].as_array().unwrap() {
        assert_eq!(pace.delay, expected.as_u64().unwrap());
        queue.retry(&mut pace, "resource", error("lease-transaction")).unwrap();
    }
    assert!(notices.get() >= 1);
    for row in corpus["refusals"].as_array().unwrap() {
        let case = row["case"].as_str().unwrap();
        let cancelled = row["cancelled"].as_bool().unwrap();
        let stop = || cancelled;
        let queue = Queue { directory:Path::new("/"), owner:"test".into(), cancelled:&stop, progress:&progress };
        let mut pace = Pace::new();
        assert_eq!(queue.retry(&mut pace, "resource", error(row["error"].as_str().unwrap())).is_ok(), row["retried"].as_bool().unwrap(), "{case}");
    }
    let mut spent = Pace::new();
    spent.began = Instant::now() - RETRY.budget;
    assert!(queue.retry(&mut spent, "resource", error("lease-transaction")).is_err());
}
