#[path = "native-snapshot-scope.rs"]
mod owner;
use owner::{NativeSnapshotScope, Refusal, Root, digest};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;

fn fixture() -> (Value, Value, Vec<u8>, Vec<u8>) {
    let output = Path::new(env!("DRAW_NATIVE_SCOPE_OUTPUT"));
    let law = serde_json::from_str(include_str!("native-snapshot-scope-law.json")).unwrap();
    let oracle = serde_json::from_slice(&fs::read(output.join("browser.json")).unwrap()).unwrap();
    let root_page = fs::read(output.join("root.spb")).unwrap();
    let next_page = fs::read(output.join("next.spb")).unwrap();
    (law, oracle, root_page, next_page)
}

fn root_packet(operation: u64, root: &str, size: u64, pages: u32) -> String {
    json!({ "kind": "root", "operation": operation, "ordinal": 0, "root": root, "size": size, "pages": pages }).to_string()
}

#[test]
fn exact_native_scope_matches_browser_and_immutable_page_oracle() {
    let (law, oracle, root_page, next_page) = fixture();
    let mut scope = NativeSnapshotScope::default();
    let root_hash = oracle["roots"]["root"].as_str().unwrap();
    let root = Root { digest: digest(root_hash).unwrap(), size: law["size"].as_u64().unwrap(), pages: 2 };
    let mut answers = Vec::new();
    for step in law["steps"].as_array().unwrap() {
        let action = step[0].as_str().unwrap();
        let result = match action {
            "learn" => scope.remember(&[root]),
            "read" => {
                let name = step[1].as_str().unwrap();
                let hash = digest(oracle["roots"][name].as_str().unwrap()).unwrap();
                scope.begin(hash).and_then(|read| {
                    assert_eq!(read.digest(), hash);
                    let bytes = if name == "root" { &root_page } else { &next_page };
                    scope.complete(read.verify(bytes)?)
                })
            }
            "root" => scope.accept(&json!({"kind": action, "operation": step[1], "ordinal": step[3],
                "root": root_hash, "size": root.size, "pages": root.pages}).to_string()),
            "complete" => scope.accept(&json!({"kind": action, "operation": step[1], "roots": step[2]}).to_string()),
            "close" => scope.accept(&json!({"kind": action, "operation": step[1]}).to_string()),
            _ => panic!("unexpected fixture action {action}"),
        };
        answers.push(result.is_ok());
        assert_eq!(Some(result.is_ok()), step.as_array().unwrap().last().unwrap().as_bool(), "{step}");
    }
    assert_eq!(json!(answers), oracle["answers"]);
}

#[test]
fn late_completion_cannot_advance_a_same_root_replacement() {
    let (law, oracle, root_page, next_page) = fixture();
    let mut scope = NativeSnapshotScope::default();
    let root_hash = oracle["roots"]["root"].as_str().unwrap();
    let root = Root { digest: digest(root_hash).unwrap(), size: law["size"].as_u64().unwrap(), pages: 2 };
    let next = digest(oracle["roots"]["next"].as_str().unwrap()).unwrap();
    scope.remember(&[root]).unwrap();
    let stage = |scope: &mut NativeSnapshotScope, op| {
        scope.accept(&root_packet(op, root_hash, root.size, root.pages)).unwrap();
        scope.accept(&json!({"kind":"complete","operation":op,"roots":1}).to_string()).unwrap();
    };
    stage(&mut scope, 1);
    let old = scope.begin(root.digest).unwrap();
    assert_eq!(scope.begin(root.digest), Err(Refusal::Busy));
    assert_eq!(scope.accept(&root_packet(2, root_hash, root.size, root.pages)), Err(Refusal::Operation));
    scope.accept(r#"{"kind":"close","operation":1}"#).unwrap();
    stage(&mut scope, 2);
    let new = scope.begin(root.digest).unwrap();
    assert_eq!(scope.complete(old.verify(&root_page).unwrap()), Err(Refusal::Stale));
    assert_eq!(scope.begin(next), Err(Refusal::Busy));
    let mut corrupt = root_page.clone();
    *corrupt.last_mut().unwrap() ^= 1;
    assert_eq!(new.verify(&corrupt).err(), Some(Refusal::Page));
    scope.fail(new).unwrap();
    let retry = scope.begin(root.digest).unwrap();
    scope.complete(retry.verify(&root_page).unwrap()).unwrap();
    let second = scope.begin(next).unwrap();
    scope.complete(second.verify(&next_page).unwrap()).unwrap();
}
