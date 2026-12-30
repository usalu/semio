//! 🧪️ The parsed source cache: it says what a direct parse says, parses only what moved and hands out files while later ones are unread.

use super::*;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

struct Checkout(PathBuf);

impl Checkout {
    fn new(tag: &str) -> Self {
        let root = std::env::temp_dir().canonicalize().expect("temporary folder").join(format!("semio-parsed-sources-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("checkout");
        Self(root)
    }

    fn write(&self, path: &str, content: &str, age: u64) {
        let file = self.0.join(path);
        std::fs::create_dir_all(file.parent().expect("parent")).expect("folder");
        std::fs::write(&file, content).expect("content");
        std::fs::File::options().write(true).open(&file).expect("file").set_modified(SystemTime::now() - Duration::from_secs(age)).expect("stamp");
    }

    fn parse(&self) -> ParsedSources {
        Codebase::new(self.0.clone()).parsed_sources(&|_| true, &|_, _| {}).expect("parsed")
    }
}

impl Drop for Checkout {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

fn case() -> serde_json::Value { serde_json::from_str(include_str!("🔣️.json")).expect("case") }

#[test]
fn a_second_run_parses_only_the_changed_file_and_matches_a_direct_parse() {
    let (case, checkout) = (case(), Checkout::new("moved"));
    let files = case["files"].as_object().expect("files");
    for (path, content) in files { checkout.write(path, content.as_str().expect("text"), 60); }
    let first = checkout.parse();
    assert_eq!(first.parsed, files.len());
    for (path, content) in files {
        assert_eq!(first.files[path], ParsedFile::of(path, content.as_str().expect("text").as_bytes()), "{path}");
    }
    assert_eq!(checkout.parse().parsed, 0);
    for (path, content) in files { checkout.write(path, content.as_str().expect("text"), 45); }
    assert_eq!(checkout.parse().parsed, 0);
    let (path, content) = (case["changed"]["path"].as_str().expect("path"), case["changed"]["content"].as_str().expect("content"));
    checkout.write(path, content, 30);
    let third = checkout.parse();
    assert_eq!(third.parsed, 1);
    assert_eq!(third.files[path], ParsedFile::of(path, content.as_bytes()));
}

#[test]
fn the_first_file_is_handed_out_before_the_last_one_is_read() {
    let (case, checkout) = (case(), Checkout::new("stream"));
    let count = case["many"].as_u64().expect("count");
    for index in 0..count { checkout.write(&format!("src/f{index:03}.md"), "# early\n", 60); }
    let last = format!("src/f{:03}.md", count - 1);
    let late = case["lateContent"].as_str().expect("late");
    let order = Mutex::new(Vec::new());
    let parsed = Codebase::new(checkout.0.clone()).parsed_sources(&|_| true, &|path, _| {
        let mut order = order.lock().expect("order");
        if order.is_empty() { checkout.write(&last, late, 30); }
        order.push(path.to_owned());
    }).expect("parsed");
    assert_ne!(order.lock().expect("order")[0], last);
    assert_eq!(parsed.files[&last], ParsedFile::of(&last, late.as_bytes()));
}

#[test]
fn a_stopped_run_is_cancelled() {
    let checkout = Checkout::new("stopped");
    checkout.write("src/a.md", "# a\n", 60);
    assert_eq!(Codebase::new(checkout.0.clone()).parsed_sources(&|_| false, &|_, _| {}).err(), Some(IndexError::Cancelled));
}
