//! 🔬️ Laws of the per-turn wall and thread-CPU measure.

use super::*;

/// 🧮️ LAW: sleeping costs wall time and almost no CPU time; spinning costs both. A wall-only measure could not tell the two apart.
#[cfg(any(unix, windows))]
#[test]
fn sleeping_is_wall_time_and_spinning_is_cpu_time() {
    if thread_cpu_time().is_none() {
        return;
    }
    let sleeping = TurnStopwatch::start();
    std::thread::sleep(Duration::from_millis(60));
    let slept = sleeping.stop();
    assert!(slept.wall >= Duration::from_millis(60));
    assert!(slept.cpu.expect("a thread CPU clock") < Duration::from_millis(30), "sleep must not count as CPU: {slept:?}");
    let spinning = TurnStopwatch::start();
    let mut sum = 0u64;
    while spinning.stop().wall < Duration::from_millis(60) {
        sum = std::hint::black_box(sum.wrapping_add(1));
    }
    let spun = spinning.stop();
    assert!(spun.cpu.expect("a thread CPU clock") >= Duration::from_millis(15), "spinning must count as CPU: {spun:?}");
}

/// 🐌️ LAW: the slowest turns are ranked per measure, ties keep the earlier index first, and a missing CPU clock ranks as zero.
#[test]
fn slowest_turns_rank_by_each_measure_with_stable_ties() {
    let turn = |wall: u64, cpu: Option<u64>| TurnTime { wall: Duration::from_millis(wall), cpu: cpu.map(Duration::from_millis) };
    let times = [turn(5, Some(1)), turn(9, Some(2)), turn(9, Some(7)), turn(1, None)];
    assert_eq!(slowest_turns(&times, 3, false).iter().map(|entry| entry.0).collect::<Vec<_>>(), [1, 2, 0]);
    assert_eq!(slowest_turns(&times, 3, true).iter().map(|entry| entry.0).collect::<Vec<_>>(), [2, 1, 0]);
    assert_eq!(slowest_turns(&times, 10, true).len(), 4);
    assert!(slowest_turns_report(&times).contains("#2 wall 9ms cpu 7ms"));
}
