//! 🧪️ The fleet fact against the answers and facts the TypeScript twin produced from the same scheduler and cache answers.

use super::assemble::{cache_facts, fleet_fact, Fault};
use super::{fault_text, keys, tree};
use semio_framework_io_ordered_json::Json;
use semio_framework_repo_fleet_status::access::Q;

#[path = "🔏️transport/🦀️.rs"]
mod transport;

fn fixtures() -> Json { Json::parse(include_str!("🧫️fixtures/🔣️.json")).expect("fixtures") }

fn fact_of(case: &Json) -> Json {
    let table = case.at("table");
    let body = case.at("status").compact();
    let status = case.at("statusCode").num() as u16;
    let (cache, _) = cache_facts(Ok((status, body.as_bytes())));
    let refs: Vec<(String, String)> = table.at("machines").list().iter().filter(|row| row.at("counters").is_defined("keySamples")).map(|row| (row.at("origin").text().to_owned(), row.at("counters").at("keySamples").at("blob").text().to_owned())).collect();
    let documents: Vec<(String, Json)> = refs.iter().filter_map(|(origin, blob)| {
        let text = case.at("blobs").at(blob).text();
        keys::document_of(blob, text.as_bytes()).map(|document| (origin.clone(), document))
    }).collect();
    let compared = (!documents.is_empty()).then(|| keys::compare(&documents));
    let code = case.at("fact").is_defined("treeCode").then(|| case.at("fact").at("treeCode").text().to_owned());
    fleet_fact(case.at("fact").at("scheduler").text(), table, cache, compared, code)
}

#[test]
fn the_fleet_fact_is_byte_identical_to_the_typescript_twin() {
    let fixtures = fixtures();
    assert!(fixtures.at("cases").list().len() >= 4);
    for case in fixtures.at("cases").list() {
        let (left, right) = (fact_of(case).pretty(), case.at("fact").pretty());
        let first = left.lines().zip(right.lines()).enumerate().find(|(_, (a, b))| a != b).map(|(line, (a, b))| format!("line {line}: {a} <> {b}"));
        assert!(left == right, "case {}: {first:?} ({} vs {} lines)", case.at("name").text(), left.lines().count(), right.lines().count());
    }
}

#[test]
fn the_cache_faults_keep_their_kind_and_their_text() {
    for case in fixtures().at("cases").list() {
        let body = case.at("status").compact();
        let (_, fault) = cache_facts(Ok((case.at("statusCode").num() as u16, body.as_bytes())));
        match case.at("fault") {
            expected if expected.is_null() => assert_eq!(fault, None, "case {}", case.at("name").text()),
            expected => assert_eq!(fault.expect("fault").json().compact(), expected.compact(), "case {}", case.at("name").text()),
        }
    }
    assert_eq!(cache_facts(Err(Fault::Unavailable)).1, Some(Fault::Unavailable));
    assert_eq!(fault_text("en", &Fault::Http(503).json()), semio_framework_repo_fleet_status::text::fill("en", "error.cache-http", &[("status", "503".to_owned())]));
    assert_eq!(fault_text("de", &Fault::Malformed.json()), semio_framework_repo_fleet_status::text::fill("de", "error.cache-malformed", &[]));
}

#[test]
fn an_altered_or_oversized_sample_blob_is_left_out() {
    let blob = semio_framework_repo_fleet_identity::primitives::hex(&semio_framework_repo_fleet_identity::primitives::sha256(b"{\"version\":1,\"atMs\":1,\"samples\":[]}"));
    assert!(keys::document_of(&blob, b"{\"version\":1,\"atMs\":1,\"samples\":[]}").is_some());
    assert!(keys::document_of(&blob, b"{\"version\":1,\"atMs\":2,\"samples\":[]}").is_none());
    assert!(keys::document_of(&blob, &vec![b' '; keys::maximum_bytes() + 1]).is_none());
}

#[test]
fn the_import_scanner_finds_static_reexported_and_literal_dynamic_imports() {
    let found = tree::imports_of("import a from \"./a.ts\";\nexport {b} from '../b.ts';\nconst c = await import(\"./c.ts\");\nimport \"./d.ts\";\nimport e from \"node:fs\";\nimport(\"./a.ts\");");
    assert_eq!(found, vec![("./c.ts".to_owned(), true), ("./a.ts".to_owned(), false), ("../b.ts".to_owned(), false), ("./d.ts".to_owned(), false)]);
}

#[test]
fn the_closure_digest_names_each_file_below_the_library_and_follows_relative_imports() {
    let root = std::env::temp_dir().join(format!("fleet-tree-{}", std::process::id()));
    let sidecar = root.join("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar");
    std::fs::create_dir_all(sidecar.join("👷️agent")).expect("directories");
    std::fs::write(sidecar.join("🟦️.ts"), "import {x} from \"./👷️agent/🟦️.ts\";\nawait import(\"./other.ts\");\n").expect("entry");
    std::fs::write(sidecar.join("👷️agent/🟦️.ts"), "import {y} from \"../helper.ts\";\n").expect("agent");
    std::fs::write(sidecar.join("helper.ts"), "export const y = 1;\n").expect("helper");
    std::fs::write(sidecar.join("other.ts"), "export const z = 2;\n").expect("other");
    let hash = |text: &str| semio_framework_repo_fleet_identity::primitives::hex(&semio_framework_repo_fleet_identity::primitives::sha256(text.as_bytes()));
    let mut lines = vec![
        format!("/🏗️build/🌐️remote-execution/🛰️sidecar/🟦️.ts {}", hash("import {x} from \"./👷️agent/🟦️.ts\";\nawait import(\"./other.ts\");\n")),
        format!("/🏗️build/🌐️remote-execution/🛰️sidecar/👷️agent/🟦️.ts {}", hash("import {y} from \"../helper.ts\";\n")),
        format!("/🏗️build/🌐️remote-execution/🛰️sidecar/helper.ts {}", hash("export const y = 1;\n")),
    ];
    lines.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    let digest = tree::closure_digest(&root, &root.join("absent.json")).expect("digest");
    assert_eq!(digest, hash(&lines.join("\n")));
    std::fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
#[ignore = "reads the live fleet; compared with the TypeScript twin by the ticket oracle script"]
fn the_live_fleet_fact_is_written_for_the_oracle_comparison() {
    let (Ok(out), Ok(now)) = (std::env::var("ORACLE_OUT"), std::env::var("ORACLE_NOW")) else { return };
    let base = context::Base { root: std::env::var("ORACLE_ROOT").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::current_dir().expect("directory")), language: "en".into(), now: now.parse().expect("now"), origin: None, worker_origin: None, environment: std::sync::Arc::new(std::env::vars().collect()), cancelled: Default::default() };
    let facts = context::collect(&[("fleet", super::read)], &base, Some(&["fleet"]), false, std::time::Duration::from_secs(20));
    std::fs::write(format!("{out}/fleet.json"), facts.pretty() + "\n").expect("write facts");
}

#[test]
#[ignore = "reads the live checkout; compared with the TypeScript twin by the ticket oracle script"]
fn the_live_closure_is_written_for_the_oracle_comparison() {
    let Ok(out) = std::env::var("ORACLE_OUT") else { return };
    let root = std::path::PathBuf::from(std::env::var("ORACLE_ROOT").expect("root"));
    let lines = tree::closure_lines(&root, &root.join(".cache/f/fleet-sidecar-closure.json")).expect("closure");
    std::fs::write(format!("{out}/closure.txt"), lines.join("\n") + "\n").expect("write closure");
}

#[test]
#[ignore = "reads the live checkout; compared with the TypeScript scan by the ticket oracle script"]
fn the_live_imports_are_written_for_the_oracle_comparison() {
    let (Ok(out), Ok(list)) = (std::env::var("ORACLE_OUT"), std::env::var("ORACLE_FILES")) else { return };
    let rows: Vec<String> = std::fs::read_to_string(list).expect("files").lines().map(|path| {
        let found = tree::imports_of(&String::from_utf8_lossy(&std::fs::read(path).unwrap_or_default()));
        format!("{path}\t{}", found.iter().map(|(specifier, dynamic)| format!("{specifier}|{dynamic}")).collect::<Vec<_>>().join(";"))
    }).collect();
    std::fs::write(format!("{out}/imports.tsv"), rows.join("\n") + "\n").expect("write imports");
}
