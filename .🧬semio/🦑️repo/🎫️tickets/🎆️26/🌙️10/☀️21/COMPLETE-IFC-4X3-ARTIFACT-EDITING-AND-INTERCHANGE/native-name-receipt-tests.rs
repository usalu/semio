use super::*;

fn owner() -> Host {
    Host::test_owner([0xaa; 32], 7, 11, 12, 4, 16)
}

#[test]
fn one_transfer_then_no_reuse() {
    let mut host = owner();
    let receipt = host.committed().unwrap();
    let accepted = transfer(&mut host, receipt).unwrap();
    assert_eq!(accepted.entity(), 16);
    assert!(host.committed().is_none());
}

#[test]
fn generation_change_back_and_retirement_refuse() {
    let mut host = owner();
    let receipt = host.committed().unwrap();
    host.selection_changed(17);
    host.selection_changed(16);
    assert_eq!(transfer(&mut host, receipt).err(), Some(Refusal::Stale));
    let receipt = host.committed().unwrap();
    host.retire();
    assert_eq!(transfer(&mut host, receipt).err(), Some(Refusal::Retired));
}

#[test]
fn full_revision_and_foreign_host_refuse() {
    let mut host = owner();
    let receipt = host.committed().unwrap();
    host.revision[31] ^= 1;
    assert_eq!(transfer(&mut host, receipt).err(), Some(Refusal::Stale));
    let mut original = owner();
    let receipt = original.committed().unwrap();
    let mut foreign = owner();
    foreign.mount = 13;
    assert_eq!(transfer(&mut foreign, receipt).err(), Some(Refusal::Foreign));
}

#[test]
fn identical_values_cannot_cross_distinct_host_owner() {
    let mut first = owner();
    let receipt = first.committed().unwrap();
    let mut second = owner();
    second.owner = 2;
    assert_eq!(transfer(&mut second, receipt).err(), Some(Refusal::Foreign));
}
