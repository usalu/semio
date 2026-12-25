use super::*;

#[test]
fn group_boundaries_depend_on_the_handle_alone_and_average_the_target() {
    let starts = (1..=64_000u64).filter(|&handle| starts_group(handle)).count();
    assert!((900..=1100).contains(&starts), "{starts}");
}

#[test]
fn an_empty_selection_publishes_no_record() {
    assert_eq!(selection_record(&[]), "");
    assert_eq!(selection_record(&[7, 9]), "{\"id\":\"meta:selection\",\"role\":\"meta\",\"selectionIds\":[\"7\",\"9\"]}");
}
