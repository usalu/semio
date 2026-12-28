#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct HostDisk { pub free_bytes: u64, pub floor_bytes: u64 }
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Verdict { Place, Wait, Refuse }
pub fn host_disk_for_placement(last_floor: &std::cell::Cell<Option<u64>>, published: Option<HostDisk>, physical_free: impl FnOnce() -> Option<u64>) -> Option<HostDisk> {
    if let Some(disk) = published {
        last_floor.set(Some(disk.floor_bytes));
        return Some(disk);
    }
    let floor_bytes = last_floor.get()?;
    Some(HostDisk { free_bytes: physical_free().unwrap_or(0), floor_bytes })
}
pub fn room_verdict(wanted: u64, kept: u64, reclaimable: u64, capacity: u64, free: Option<u64>, reserve: u64) -> Verdict {
    if wanted == 0 { return Verdict::Place; }
    let demand = wanted.saturating_add(reserve);
    if wanted > capacity || free.is_some_and(|free| demand > free.saturating_add(kept).saturating_add(reclaimable)) { return Verdict::Refuse; }
    if kept.saturating_add(wanted) > capacity || free.is_some_and(|free| demand > free.saturating_add(reclaimable)) { return Verdict::Wait; }
    Verdict::Place
}
fn check(samples: &[(u64, bool, Verdict)]) {
    let last_floor = std::cell::Cell::new(None);
    for &(free_bytes, published, verdict) in samples {
        let floor_bytes = 50000;
        let sample = published.then_some(HostDisk { free_bytes, floor_bytes });
        let observed = host_disk_for_placement(&last_floor, sample, || {
            assert!(!published);
            Some(free_bytes)
        }).unwrap();
        assert_eq!(observed, HostDisk { free_bytes, floor_bytes });
        assert_eq!(room_verdict(100000, 100000, 0,
            600000, Some(observed.free_bytes), observed.floor_bytes), verdict);
    }
}

fn main() {
    check(&[(75000, true, Verdict::Wait), (200000, true, Verdict::Place)]);
    check(&[(75000, true, Verdict::Wait), (40000, true, Verdict::Refuse)]);
    check(&[(40000, true, Verdict::Refuse), (200000, true, Verdict::Place)]);
    check(&[(75000, true, Verdict::Wait)]);
    check(&[(75000, true, Verdict::Wait), (40000, false, Verdict::Refuse)]);
    check(&[(75000, true, Verdict::Wait), (200000, false, Verdict::Place)]);
    let last_floor = std::cell::Cell::new(None);
    assert_eq!(host_disk_for_placement(&last_floor, None, || panic!("no floor")), None);
    for floor_bytes in [20, 40] {
        let published = HostDisk { free_bytes: 50, floor_bytes };
        assert_eq!(host_disk_for_placement(&last_floor, Some(published), || panic!("published")),
            Some(published));
    }
    assert_eq!(host_disk_for_placement(&last_floor, None, || None),
        Some(HostDisk { free_bytes: 0, floor_bytes: 40 }));
    let provider: &dyn Fn() -> Option<HostDisk> = &|| None;
    let attempt = std::cell::OnceCell::new();
    assert_eq!(*attempt.get_or_init(provider), None);
}
