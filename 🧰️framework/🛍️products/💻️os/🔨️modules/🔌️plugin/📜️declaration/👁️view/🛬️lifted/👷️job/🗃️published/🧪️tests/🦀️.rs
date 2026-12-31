//! 🧪️ Fixed publication directory follows its neutral slot law.
use super::*;
#[test]
fn fixed_slots_are_instance_local_and_refuse_collisions() {
    let mut directories = [PublishedDirectory::default(), PublishedDirectory::default()];
    for row in include_str!("🔣️.csv").lines().skip(1) {
        let fields = row.split(',').collect::<Vec<_>>();
        let owner: usize = fields[0].parse().unwrap();
        let slot: usize = fields[1].parse().unwrap();
        let index: usize = fields[2].parse().unwrap();
        let expected = fields[3] == "true";
        assert_eq!(directories[owner].bind(slot, index), expected);
        if expected { assert_eq!(directories[owner].get(slot), Some(index)); }
    }
    assert_eq!(directories[0].get(0), Some(7));
    assert_eq!(directories[1].get(0), Some(9));
    assert_eq!(directories[0].get(16), None);
}
