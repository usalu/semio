use super::*;
use std::cell::Cell;

/// 🔎️ A kept result is not solved again, a different number is, and the least recently used result leaves a full memo.
#[test]
fn a_result_is_solved_once_per_key_and_the_oldest_leaves() {
    let (memo, solved) = (Memo::<f64>::new(2), Cell::new(0));
    let get = |x: f64| memo.get(&[x], || {
        solved.set(solved.get() + 1);
        2.0 * x
    });
    assert_eq!((get(1.0), get(2.0), get(1.0), solved.get()), (2.0, 4.0, 2.0, 2));
    assert_eq!((get(3.0), get(1.0), solved.get()), (6.0, 2.0, 3));
    assert_eq!((get(2.0), solved.get()), (4.0, 4));
}

/// 🧾️ The registry rows behind a kept result are logged again, so the check that uses it cites them.
#[test]
fn a_kept_result_logs_the_rows_it_rests_on() {
    let memo = Memo::<f64>::new(1);
    let read = || record_ndp_reads(|| memo.get(&[1.0], || ndp_common("ndp.en1994.1-2.rho-concrete")));
    let first = read();
    assert_eq!(first.1, ["ndp.en1994.1-2.rho-concrete"]);
    assert_eq!(read(), first);
}
