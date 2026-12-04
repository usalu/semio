//! 🔬️ Examines the real native workspace resolver through its anchored filesystem ports.

#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧭️runner/🦀️.rs"]
mod runner;

use semio_framework_filesystem_workspace::Workspace;
use serde_json::json;
use std::{process::ExitCode, sync::atomic::AtomicBool};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let root = args.next().expect("root");
    let request = args.next().expect("test file");
    let workspace = Workspace::new(&root).expect("physical workspace");
    let root_doc = std::fs::read_to_string(std::path::Path::new(&root).join("Cargo.toml")).unwrap();
    let root_doc = semio_framework_toml_syntax::parse(&root_doc, &||false).unwrap();
    let authored = root_doc.get("workspace");
    eprintln!("workspace members={} exclusions={} admission={:?}", authored.get("members").items().len(),
        authored.get("exclude").items().len(), authored.get("metadata").get("semio").get("repository"));
    let mut read = |path: &str| {
        eprintln!("read {path}");
        let mut bytes = Vec::new();
        match workspace.observe_optional_bytes(path, 256 * 1024, &||false, &mut |part| bytes.extend_from_slice(part)) {
            Ok(true) => {
                let source=String::from_utf8(bytes).ok()?;
                if path.ends_with("Cargo.toml") {
                    if let Ok(doc) = semio_framework_toml_syntax::parse(&source, &||false) {
                        eprintln!("  package={:?} workspace={:?}", doc.get("package").get("name").text(),doc.get("package").get("workspace").text());
                    }
                }
                if path.ends_with(".rs") && std::env::var_os("SEMIO_TEST_CARGO_TOKEN_PAIRS").is_some() {
                    use semio_framework_rust_syntax::tokens::{tokens, token_pairs};
                    let tokens = tokens(&source);
                    let pairs = token_pairs(&tokens);
                    for (token,pair) in tokens.iter().zip(pairs).filter(|(token,_)| matches!(token.text,"(" | "[" | "{" | ")" | "]" | "}")) {
                        if pair.is_none() { eprintln!("  unmatched {} at line {}",token.text,token.line); }
                    }
                }
                Some(Some(source))
            }
            Ok(false) => Some(None),
            Err(error) => { eprintln!("{error}"); None }
        }
    };
    let mut list = |path: &str| {
        eprintln!("list {path}");
        if matches!(workspace.observe_optional_bytes(path, 0, &||false, &mut |_| {}), Ok(false)) { return Some(Vec::new()); }
        match workspace.list(path, &AtomicBool::new(false), &mut |_| {}) {
            Ok(entries) => Some(entries.into_iter().map(|entry| (entry.name, entry.directory)).collect()),
            Err(error) => { eprintln!("{error}"); None }
        }
    };
    let rules = json!({"manifest":"Cargo.toml","manifestLocations":[".","📦️packages/🦀️rust"],"arguments":["cargo"]});
    let mut evidence = runner::workspace::Evidence::default();
    match evidence.select(&request, &rules, &mut read, &mut list, &||false) {
        Some(runner::workspace::Ownership::Selected(selection)) => { println!("{}", serde_json::to_string(&selection).unwrap()); ExitCode::SUCCESS }
        Some(runner::workspace::Ownership::Refused { code, targets }) => { println!("{code} {targets}"); ExitCode::from(2) }
        None => { eprintln!("Selection deferred"); ExitCode::from(3) }
    }
}
