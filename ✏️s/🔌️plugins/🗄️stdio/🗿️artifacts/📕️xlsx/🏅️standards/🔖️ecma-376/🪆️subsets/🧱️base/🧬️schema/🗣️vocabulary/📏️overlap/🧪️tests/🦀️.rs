//! 🧪 Exercises the public closed-rectangle sweep and paid storage.
use semio_s_artifact_stdio_xlsx_base_vocabulary::rectangle_overlap::{ArrayOverlapSweep, OverlapStatus};

fn insert(sweep: &mut ArrayOverlapSweep, bounds: [u32; 4]) -> bool {
    while let Some(demand) = sweep.next_storage() {
        let quote = sweep.storage_demand(demand);
        let effects = sweep.reserve(demand).unwrap();
        assert_eq!(quote.copy_bytes, effects.copy_bytes);
        assert_eq!(quote.release_bytes, effects.release_bytes);
        assert!(effects.capacity_bytes >= quote.capacity_bytes);
    }
    sweep.record(bounds).unwrap()
}

#[test]
fn sweep_matches_closed_rectangle_oracle() {
    let mut seed = 7u32;
    for count in 0..180 {
        let mut sweep = ArrayOverlapSweep::default();
        let mut rectangles: Vec<[u32; 4]> = Vec::new();
        let mut expected = false;
        for _ in 0..count {
            let mut next = || { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed >> 16) % 80 };
            let (r, c, h, w) = (next(), next(), next() % 4, next() % 4);
            let bounds = [r, c, r + h, c + w];
            let duplicate = rectangles.contains(&bounds);
            assert_eq!(insert(&mut sweep, bounds), !duplicate);
            if duplicate { expected = true; continue; }
            expected |= rectangles.iter().any(|a| a[0] <= bounds[2] && bounds[0] <= a[2] && a[1] <= bounds[3] && bounds[1] <= a[3]);
            rectangles.push(bounds);
        }
        let mut result = OverlapStatus::Pending;
        for _ in 0..=2 * count * (count + 1) {
            let (work, status) = sweep.advance(1);
            assert!(work <= 1);
            result = status;
            if status != OverlapStatus::Pending { break; }
        }
        assert_eq!(result == OverlapStatus::Overlapping || expected && rectangles.len() < count, expected);
    }
}

#[test]
fn many_disjoint_rectangles_balance_and_expire() {
    for expire in [false, true] {
        let mut sweep = ArrayOverlapSweep::default();
        for i in (0..10000).rev() {
            let bounds = if expire { [i * 2, i % 101, i * 2, i % 101] } else { [1, i * 2, 1, i * 2] };
            assert!(insert(&mut sweep, bounds));
        }
        let mut result = OverlapStatus::Pending;
        for _ in 0..15_000_000 {
            let (work, status) = sweep.advance(1);
            assert!(work <= 1);
            result = status;
            if status != OverlapStatus::Pending { break; }
        }
        assert_eq!(result, OverlapStatus::Clear);
    }
    let mut sweep = ArrayOverlapSweep::default();
    assert!(insert(&mut sweep, [1, 0, 3, 5]));
    assert!(insert(&mut sweep, [3, 5, 6, 8]));
    while sweep.advance(1).1 == OverlapStatus::Pending {}
    assert_eq!(sweep.advance(1).1, OverlapStatus::Overlapping);
}

#[test]
fn storage_requires_admission_and_releases_one_buffer_per_turn() {
    let mut sweep = ArrayOverlapSweep::default();
    assert_eq!(sweep.record([1, 0, 1, 0]), None);
    assert!(insert(&mut sweep, [1, 0, 1, 0]));
    assert_eq!(sweep.record([1, 0, 1, 0]), Some(false));
    let mut released = 0;
    while sweep.next_release_bytes() > 0 {
        let bytes = sweep.next_release_bytes();
        assert_eq!(sweep.release_storage(bytes - 1), 0);
        assert_eq!(sweep.release_storage(bytes), bytes);
        released += bytes;
    }
    assert!(released > 0);
}
