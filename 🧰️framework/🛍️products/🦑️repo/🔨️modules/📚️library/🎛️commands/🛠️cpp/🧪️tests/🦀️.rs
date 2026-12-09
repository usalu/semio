use super::*;
use serde_json::Value;
use std::sync::Mutex;

struct Fake { seen: Mutex<Vec<(Vec<String>, String)>>, code: i32 }

impl Owner for Fake {
    fn run(&self, arguments: &[String], mode: &str, _: &dyn Fn() -> bool) -> Result<i32, Text> {
        self.seen.lock().unwrap().push((arguments.to_vec(), mode.to_owned()));
        Ok(self.code)
    }
}

#[test]
fn router_laws_match_the_oracle() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in cases {
        let args: Vec<String> = row["args"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect();
        let mode = row["mode"].as_str().unwrap();
        let result = match plan(&args, Some(mode)) {
            Ok(Plan::Complete { .. }) => "all".to_owned(),
            Ok(Plan::Delegate { command, .. }) => command.word().to_owned(),
            Err(_) => "refused".to_owned(),
        };
        assert_eq!(result, row["result"].as_str().unwrap(), "{args:?} {mode}");
    }
}

#[test]
fn unset_mode_defaults_to_prototype() {
    assert_eq!(read_mode(None).unwrap(), "prototype");
}

#[test]
fn delegation_runs_the_owner_script_once_with_the_mode() {
    let never = || false;
    let owner = Fake { seen: Mutex::new(Vec::new()), code: 0 };
    assert_eq!(run(Path::new("/r"), Some("en"), Some("release"), &["test".to_owned()], &owner, &never), 0);
    let seen = owner.seen.lock().unwrap();
    assert_eq!(seen.len(), 1);
    assert!(seen[0].0[0].ends_with("📜️script.ts"));
    assert_eq!(seen[0].0[1..], ["cpp", "test"]);
    assert_eq!(seen[0].1, "release");
    let failing = Fake { seen: Mutex::new(Vec::new()), code: 2 };
    assert_eq!(run(Path::new("/r"), None, None, &["build".to_owned()], &failing, &never), 1);
}

#[test]
fn all_never_reaches_the_owner() {
    let never = || false;
    let owner = Fake { seen: Mutex::new(Vec::new()), code: 0 };
    assert_eq!(run(Path::new("/r"), None, Some("prototype"), &[], &owner, &never), 0);
    assert!(owner.seen.lock().unwrap().is_empty());
}
