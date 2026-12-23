use serde_json::Value;

use super::*;

#[test]
fn queue_operations_match_the_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("🔣️.json")).expect("fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let mut queue = EntropyQueue::default();
        for operation in case["operations"].as_array().expect("operations") {
            let node = || NodeId::from_index(operation[1].as_u64().expect("node") as usize);
            match operation[0].as_str().expect("name") {
                "set" => queue.set(node(), operation[2].as_u64().expect("key")),
                "remove" => queue.remove(node()),
                _ => assert_eq!(queue.pop().map(|node| u64::from(node.get())), operation[1].as_u64(), "{}", case["id"]),
            }
        }
        while queue.release_one() {}
        assert!(queue.is_empty());
    }
}
