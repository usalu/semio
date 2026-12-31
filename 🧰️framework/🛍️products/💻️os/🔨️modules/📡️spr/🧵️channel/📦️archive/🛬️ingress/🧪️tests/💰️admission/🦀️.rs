//! 🧪️ Archive reservation law against shared vectors and ownership transitions.
use super::*;

#[test]
fn admission_matches_shared_headroom_vectors() {
    let rows = include_str!("../🧫️fixtures/💰️admission/🔣️.tsv");
    for row in rows.lines().filter(|row| !row.starts_with('#') && !row.is_empty()) {
        let fields: Vec<_> = row.split('\t').collect();
        let number = |index: usize| fields[index].parse::<usize>().unwrap();
        let mut pool = ArchiveAdmissionPool::<2>::new(number(0), number(1)).unwrap();
        let outcome = pool.reserve(number(4), number(5), number(2), number(3));
        let actual = match outcome {
            Ok(ticket) => { pool.retire(&ticket).unwrap(); pool.finish(&ticket, true).unwrap(); "admitted" },
            Err(ArchiveAdmissionError::WireLimit) => "wire-limit",
            Err(ArchiveAdmissionError::PoolLimit) => "pool-limit",
            Err(ArchiveAdmissionError::MemoryLimit) => "memory-limit",
            Err(ArchiveAdmissionError::Invalid) => "invalid",
            Err(error) => panic!("unexpected admission: {error:?}"),
        };
        assert_eq!(actual, fields[6]);
        assert_eq!(pool.reserved_bytes(), 0);
    }
}

#[test]
fn reservation_follows_transfer_and_physical_retirement() {
    let mut pool = ArchiveAdmissionPool::<2>::new(100, 100).unwrap();
    let first = pool.reserve(60, 60, 0, 1000).unwrap();
    let second = pool.reserve(40, 40, 0, 1000).unwrap();
    assert_eq!(pool.reserved_bytes(), 100);
    assert!(matches!(pool.reserve(1, 1, 0, 1000), Err(ArchiveAdmissionError::PoolLimit)));
    pool.post(&first, 60, 0).unwrap();
    assert_eq!(pool.post(&first, 1, 1), Err(ArchiveAdmissionError::Capacity));
    pool.transfer(&first).unwrap();
    assert_eq!(pool.transfer(&first), Err(ArchiveAdmissionError::Phase));
    pool.retire(&first).unwrap();
    assert_eq!(pool.finish(&first, false), Err(ArchiveAdmissionError::NotRetired));
    pool.post(&first, 0, 30).unwrap();
    assert_eq!(pool.finish(&first, true), Err(ArchiveAdmissionError::NotRetired));
    pool.post(&first, 0, 30).unwrap();
    pool.finish(&first, true).unwrap();
    assert_eq!(pool.post(&first, 0, 0), Err(ArchiveAdmissionError::Stale));
    let replacement = pool.reserve(60, 60, 0, 1000).unwrap();
    let mut other = ArchiveAdmissionPool::<2>::new(100, 100).unwrap();
    assert_eq!(other.post(&replacement, 0, 0), Err(ArchiveAdmissionError::Stale));
    pool.retire(&second).unwrap(); pool.finish(&second, true).unwrap();
    pool.retire(&replacement).unwrap(); pool.finish(&replacement, true).unwrap();
    assert_eq!(pool.reserved_bytes(), 0);
}
