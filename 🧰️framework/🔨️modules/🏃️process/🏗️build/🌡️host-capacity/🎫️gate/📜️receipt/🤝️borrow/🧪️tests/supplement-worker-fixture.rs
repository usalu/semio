fn main() {
    assert_eq!(std::env::args().skip(1).collect::<Vec<_>>(), ["fixture-worker", "unit-1234", "700", "0"]);
    assert_eq!(std::env::var("SEMIO_BOUND_LEDGER_FIXTURE").unwrap(), "held-ledger");
    assert_eq!(std::env::var("SEMIO_BOUND_GRANT_FIXTURE").unwrap(), "parent-1234");
    assert_eq!(std::env::var("SEMIO_BOUND_PLAN_FIXTURE").unwrap(), "verified-plan");
    println!("held worker input");
}
