use std::any::Any;
use std::sync::Arc;

#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🪆️child/🔎️borrow/🦀️.rs"]
mod borrowed_owner;

#[test]
fn shared_cases() {
    let fixture = include_str!("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🪆️child/🧪️tests/🔎️borrow/🔣️.csv");
    for line in fixture.lines().skip(1) {
        let row: Vec<_> = line.split(',').collect();
        let owner = Arc::new(73_u32);
        let child: Option<Arc<dyn Any + Send + Sync>> = (row[0] != "absent").then(|| Arc::clone(&owner) as Arc<dyn Any + Send + Sync>);
        assert_eq!(Arc::strong_count(&owner), row[2].parse::<usize>().unwrap(), "{line}");
        let value = match row[0] {
            "absent" | "matched" => borrowed_owner::local_owner_ref::<u32>(child.as_ref()).map(|value| {
                assert!(std::ptr::eq(value, owner.as_ref()), "{line}");
                *value
            }),
            "wrong_type" => borrowed_owner::local_owner_ref::<String>(child.as_ref()).map(|_| 0),
            _ => panic!("invalid fixture"),
        };
        assert_eq!(value, (row[1] == "value").then_some(73), "{line}");
        assert_eq!(Arc::strong_count(&owner), row[3].parse::<usize>().unwrap(), "{line}");
        drop(child);
        assert_eq!(Arc::strong_count(&owner), 1, "{line}");
    }
}
