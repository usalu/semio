//! 🧪️ Tests of the native schema catalog: the vectors recorded from the TypeScript owner (mini repositories run through the real `SchemaScript`), the JSON
//! parser against the runtime messages, the export scanners against the JavaScript regular expressions, the production-dump seam, cancellation and the
//! German wording. The third-party validation of the fixtures (Ajv) lives in the ticket script `workspace-port-c-catalog-ajv.ts`.
//! @see ../🧫️fixtures/🔣️.json

use crate::export_scan::Source;
use crate::inventory::inventory_schema_scopes;
use crate::json;
use crate::registry::{Dump, Entry, Producer};
use crate::render::{render_catalog, render_catalog_document};
use crate::taxonomy::{Taxonomy, DEFAULT_TAXONOMY_PATH};
use crate::{run_with, shared_diagnostic_codes, verify_with_dump, Log, ReportSink, Services};
use semio_framework_repo_command_context::Context;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🧫️fixtures");
const MODULE_SCHEMA: &str = "🧰️framework/🔨️modules/🧬️schema/🔣️.json";
const NATIVE: [&str; 6] = ["generate", "check", "docs", "audit", "verify", "entries"];

fn real_root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../../../../..").canonicalize().expect("the repository root") }

fn fixture(name: &str) -> Value { serde_json::from_str(&std::fs::read_to_string(Path::new(FIXTURES).join(name)).expect("fixture")).expect("fixture JSON") }

fn texts(value: &Value) -> Vec<String> { value.as_array().expect("array").iter().map(|item| item.as_str().expect("string").to_owned()).collect() }

fn files_of(value: &Value) -> BTreeMap<String, String> { value.as_object().expect("object").iter().map(|(key, text)| (key.clone(), text.as_str().expect("string").to_owned())).collect() }

struct Sandbox {
    root: PathBuf,
}

impl Sandbox {
    fn new() -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!("catalog-test-{}-{}", std::process::id(), COUNTER.fetch_add(1, Ordering::Relaxed)));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("sandbox");
        Self { root }
    }

    fn put(&self, rel: &str, text: &str) {
        let path = self.root.join(rel);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("directory");
        std::fs::write(path, text).expect("file");
    }

    fn copy_from_checkout(&self, rel: &str) { self.put(rel, &std::fs::read_to_string(real_root().join(rel)).expect("checkout file")); }

    fn repository(files: &BTreeMap<String, String>, test_domain: bool) -> Self {
        let sandbox = Self::new();
        sandbox.copy_from_checkout(DEFAULT_TAXONOMY_PATH);
        let taxonomy = Taxonomy::load(&sandbox.root).expect("taxonomy");
        let library = Path::new(&taxonomy.resolution.catalog_path).parent().expect("library").to_string_lossy().into_owned();
        std::fs::create_dir_all(sandbox.root.join(library)).expect("library");
        if test_domain {
            let domain = taxonomy.test_domain_path.clone().expect("test domain");
            sandbox.copy_from_checkout(&format!("{domain}/📦️packages/🟦️typescript/🟦️.ts"));
            sandbox.copy_from_checkout(&format!("{domain}/📐️schema-contracts/🟦️.ts"));
        }
        for (rel, text) in files { sandbox.put(rel, text); }
        sandbox
    }

    fn snapshot(&self) -> BTreeMap<String, String> {
        fn walk(root: &Path, prefix: &str, into: &mut BTreeMap<String, String>) {
            for entry in std::fs::read_dir(root.join(prefix)).expect("directory").flatten() {
                let rel = if prefix.is_empty() { entry.file_name().to_string_lossy().into_owned() } else { format!("{prefix}/{}", entry.file_name().to_string_lossy()) };
                let kind = entry.file_type().expect("type");
                if kind.is_dir() { walk(root, &rel, into); } else if kind.is_file() { into.insert(rel, String::from_utf8_lossy(&std::fs::read(entry.path()).expect("read")).into_owned()); }
            }
        }
        let mut files = BTreeMap::new();
        walk(&self.root, "", &mut files);
        files
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.root); }
}

fn never() -> bool { false }

fn context<'a>(root: &'a Path, language: &'a str, cancelled: &'a dyn Fn() -> bool) -> Context<'a> { Context { root, language, cancelled } }

struct Unavailable;

impl Producer for Unavailable {
    fn produce(&self, _: &Path, _: &dyn Fn() -> bool) -> Result<String, String> { Err("no producer in this test".to_owned()) }
}

struct Sink {
    published: RefCell<Vec<(String, String)>>,
}

impl ReportSink for Sink {
    fn publish(&self, _: &Path, name: &str, bytes: &str) -> Result<String, String> {
        self.published.borrow_mut().push((name.to_owned(), bytes.to_owned()));
        Ok(format!("reports/{name}"))
    }
}

struct Canned(Result<String, String>);

impl Producer for Canned {
    fn produce(&self, _: &Path, _: &dyn Fn() -> bool) -> Result<String, String> { self.0.clone() }
}

fn dump_of(value: &Value) -> Dump {
    Dump {
        contract_id: value["contractId"].as_str().expect("contractId").to_owned(),
        generator: value["generator"].as_str().expect("generator").to_owned(),
        entries: value["entries"].as_array().expect("entries").iter().map(|entry| Entry { scope: entry["scope"].as_str().expect("scope").to_owned(), export: entry["export"].as_str().expect("export").to_owned(), format: entry["format"].as_str().expect("format").to_owned() }).collect(),
    }
}

struct Outcome {
    code: i32,
    stdout: String,
    stderr: String,
}

fn execute(root: &Path, args: &[String], dump: Option<&Value>) -> Outcome {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let stopped = never;
    let ctx = context(root, "en", &stopped);
    let sink = Sink { published: RefCell::new(Vec::new()) };
    let code = match dump {
        Some(value) => verify_with_dump(&ctx, &args[1..], &dump_of(value), &mut out, &mut err),
        None => run_with(&ctx, args, &Services { producer: &Unavailable, reports: &sink }, &mut out, &mut err),
    };
    let stderr: Vec<String> = String::from_utf8(err).expect("utf8").lines().filter(|line| !line.starts_with("[schema] ")).map(str::to_owned).collect();
    Outcome { code, stdout: String::from_utf8(out).expect("utf8").trim_end_matches('\n').to_owned(), stderr: stderr.join("\n") }
}

fn finding_rows(value: &Value) -> Vec<(String, String, String)> {
    value.as_array().expect("findings").iter().map(|row| (row["code"].as_str().expect("code").to_owned(), row["path"].as_str().expect("path").to_owned(), row["detail"].as_str().expect("detail").to_owned())).collect()
}

fn native_rows(findings: &[crate::Diagnostic]) -> Vec<(String, String, String)> { findings.iter().map(|finding| (finding.code.clone(), finding.path.clone(), finding.detail.clone())).collect() }

#[test]
fn the_fixtures_satisfy_their_draft_07_schemas() {
    for (data, schema) in [("🔣️.json", "🧬️cases.schema.json"), ("📖️json-errors.json", "🧬️json-errors.schema.json")] {
        let schema_text = std::fs::read_to_string(Path::new(FIXTURES).join(schema)).expect("schema");
        let data_text = std::fs::read_to_string(Path::new(FIXTURES).join(data)).expect("data");
        let validator = OwnedJsonSchemaValidator::compile(&schema_text).unwrap_or_else(|error| panic!("{schema}: {error}"));
        validator.validate_json(&data_text).unwrap_or_else(|error| panic!("{data}: {error}"));
    }
}

#[test]
fn the_fixtures_are_rejected_when_they_violate_their_schema() {
    let schema_text = std::fs::read_to_string(Path::new(FIXTURES).join("🧬️cases.schema.json")).expect("schema");
    let validator = OwnedJsonSchemaValidator::compile(&schema_text).expect("schema");
    assert!(validator.validate_json(r#"{"version":2,"generatedBy":"x","sharedCodes":["a"],"cases":[]}"#).is_err());
    assert!(validator.validate_json(r#"{"version":1,"generatedBy":"x","sharedCodes":[],"cases":[]}"#).is_err());
}

#[test]
fn the_inventory_of_every_recorded_repository_equals_the_typescript_one() {
    let recorded = fixture("🔣️.json");
    let taxonomy_source = Taxonomy::load(&real_root()).expect("real taxonomy");
    assert!(taxonomy_source.test_domain_path.is_some());
    for case in recorded["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let sandbox = Sandbox::repository(&files_of(&case["files"]), case["testDomain"].as_bool().expect("flag"));
        let taxonomy = Taxonomy::load(&sandbox.root).expect("taxonomy");
        let stopped = never;
        let ctx = context(&sandbox.root, "en", &stopped);
        let mut sink = Vec::new();
        let inventory = inventory_schema_scopes(&ctx, &Log::new(&mut sink), &taxonomy).unwrap_or_else(|_| panic!("{name}: inventory failed"));
        let expected = &case["inventory"];
        assert_eq!(render_catalog(&inventory.catalog), expected["catalog"].as_str().expect("catalog"), "{name}: catalog");
        assert_eq!(render_catalog_document(&inventory.catalog), expected["document"].as_str().expect("document"), "{name}: document");
        assert_eq!(native_rows(&inventory.diagnostics), finding_rows(&expected["diagnostics"]), "{name}: diagnostics");
        assert_eq!(native_rows(&inventory.placement), finding_rows(&expected["placement"]), "{name}: placement");
        assert_eq!(inventory.definition_modules, texts(&expected["definitionModules"]), "{name}: definition modules");
        let modules: Vec<(String, String, Option<String>, String, Option<String>)> = inventory.modules.iter().map(|module| (module.module_path.clone(), module.owner_path.clone(), module.level.clone(), module.facet_kind_id.clone(), module.scope_id.clone())).collect();
        let wanted: Vec<(String, String, Option<String>, String, Option<String>)> = expected["modules"].as_array().expect("modules").iter().map(|module| (module["modulePath"].as_str().expect("modulePath").to_owned(), module["ownerPath"].as_str().expect("ownerPath").to_owned(), module["level"].as_str().map(str::to_owned), module["facetKindId"].as_str().expect("facetKindId").to_owned(), module["scopeId"].as_str().map(str::to_owned))).collect();
        assert_eq!(modules, wanted, "{name}: modules");
    }
}

#[test]
fn every_recorded_command_prints_writes_and_exits_like_the_typescript_one() {
    let recorded = fixture("🔣️.json");
    let mut compared = 0;
    for case in recorded["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let sandbox = Sandbox::repository(&files_of(&case["files"]), case["testDomain"].as_bool().expect("flag"));
        for (index, run) in case["runs"].as_array().expect("runs").iter().enumerate() {
            let args = texts(&run["args"]);
            if let Some(setup) = run.get("fileSetup") { for (rel, text) in files_of(setup) { sandbox.put(&rel, &text); } }
            if !args.first().is_some_and(|first| NATIVE.contains(&first.as_str())) { continue; }
            let before = sandbox.snapshot();
            let outcome = execute(&sandbox.root, &args, run.get("dump"));
            let after = sandbox.snapshot();
            let written: BTreeMap<String, String> = after.into_iter().filter(|(rel, text)| before.get(rel) != Some(text)).collect();
            let label = format!("{name} #{index} {args:?}");
            assert_eq!(outcome.stdout, texts(&run["stdout"]).join("\n"), "{label}: stdout");
            assert_eq!(outcome.stderr, texts(&run["stderr"]).join("\n"), "{label}: stderr");
            assert_eq!(i64::from(outcome.code), run["exitCode"].as_i64().expect("exit"), "{label}: exit code");
            assert_eq!(written, files_of(&run["written"]), "{label}: files written");
            compared += 1;
        }
    }
    assert!(compared >= 38, "only {compared} commands were compared");
}

#[test]
fn the_shared_code_table_equals_the_one_the_typescript_command_imports() {
    let recorded = fixture("🔣️.json");
    let root = real_root();
    let taxonomy = Taxonomy::load(&root).expect("taxonomy");
    let stopped = never;
    let codes = shared_diagnostic_codes(&context(&root, "en", &stopped), &taxonomy).unwrap_or_else(|_| panic!("table"));
    assert_eq!(codes, texts(&recorded["sharedCodes"]));
}

#[test]
fn the_json_parser_reproduces_the_runtime_messages_and_values() {
    const APPROXIMATIONS: [&str; 3] = ["\"\\ud800\"", "{\"b\":1,\"a\":2,\"10\":3,\"2\":4}", "1e400"];
    let rows = fixture("📖️json-errors.json");
    for row in rows["rows"].as_array().expect("rows") {
        let input = row["input"].as_str().expect("input");
        let parsed = json::parse(input);
        if row["ok"].as_bool().expect("ok") {
            if APPROXIMATIONS.contains(&input) { continue; }
            let value = parsed.unwrap_or_else(|error| panic!("{input:?} must parse, got {error}"));
            assert_eq!(json::compact(&value), row["value"].as_str().expect("value"), "{input:?}");
        } else {
            assert_eq!(parsed.err().as_deref(), Some(row["message"].as_str().expect("message")), "{input:?}");
        }
    }
}

#[test]
fn the_json_parser_preserves_key_order_and_quotes_like_json_stringify() {
    let value = json::parse(r#"{"z":1,"a":[true,null,"é\n\u0001"],"m":{"k":-0.5e1}}"#).expect("parses");
    assert_eq!(json::compact(&value), "{\"z\":1,\"a\":[true,null,\"é\\n\\u0001\"],\"m\":{\"k\":-5}}");
    assert_eq!(json::quote("a\"b\\c\u{7f}\u{2028}"), "\"a\\\"b\\\\c\u{7f}\u{2028}\"");
    assert_eq!(json::pretty(&json::parse("{\"a\":[],\"b\":{},\"c\":[1,{\"d\":2}]}").expect("parses")), "{\n  \"a\": [],\n  \"b\": {},\n  \"c\": [\n    1,\n    {\n      \"d\": 2\n    }\n  ]\n}");
}

#[test]
fn the_fast_export_scanners_agree_with_the_regular_expressions() {
    let pieces = ["pub ", "struct ", "enum ", "type ", "trait ", "fn ", "interface ", "class ", "const ", "function ", "input ", "union ", "scalar ", "message ", "service ", "export ", "use ", "parse", "Foo", "Bar", "FooBar", "Foo2", "_Foo", "Foo_", " ", "  ", "\n", "\t", "{", "}", ";", ",", "//", "/*", "*/", "(", ")", "<", ">", "=", "::", "crate", "list_delta!", "row_patch!", "of ", "removal: ", "insertion: ", "Ünï", "\u{a0}", "#[doc]", "\"", "'"];
    let formats = ["🦀️rust", "🟦️typescript", "🔗️graphql", "🛰️protobuf", "📜️wit"];
    let names = ["Foo", "Bar", "FooBar", "Foo2", "Zed"];
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut next = move |bound: usize| { state ^= state << 13; state ^= state >> 7; state ^= state << 17; (state % bound as u64) as usize };
    let mut checked = 0;
    for _ in 0..4000 {
        let text: String = (0..(2 + next(28))).map(|_| pieces[next(pieces.len())]).collect();
        let source = Source::new(text.clone());
        for format in formats {
            for name in names {
                assert_eq!(source.declares(format, name), source.declares_by_regex(format, name), "{format} {name} in {text:?}");
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 4000 * formats.len() * names.len());
}

#[test]
fn the_export_scanners_know_the_documented_declaration_forms() {
    let rust = Source::new("pub struct A;\nlist_delta! { pub BDelta of B { removal: BRemoval, insertion: BInsertion } }\npub use crate::inner::C;\n// struct Hidden\n// list_delta! { Shadow { } }\n".to_owned());
    assert!(rust.declares("🦀️rust", "A") && rust.declares("🦀️rust", "BDelta") && rust.declares("🦀️rust", "BRemoval") && rust.declares("🦀️rust", "C"));
    assert!(rust.declares("🦀️rust", "Hidden") && !rust.declares("🦀️rust", "Shadow") && !rust.declares("🦀️rust", "AA") && !rust.declares("📜️wit", "A"));
    let typescript = Source::new("export function parseD() {}\nexport type { E, F };\ninterface G {}\n".to_owned());
    assert!(typescript.declares("🟦️typescript", "D") && typescript.declares("🟦️typescript", "E") && typescript.declares("🟦️typescript", "G"));
    assert!(!typescript.declares("🟦️typescript", "H"));
}

#[test]
fn cancellation_stops_a_command_with_the_interrupt_code_before_anything_is_written() {
    let sandbox = production_repository();
    let before = sandbox.snapshot();
    let stopped = AtomicBool::new(true);
    let cancelled = || stopped.load(Ordering::Relaxed);
    let ctx = context(&sandbox.root, "en", &cancelled);
    for command in NATIVE {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let args: Vec<String> = if command == "audit" { vec![command.to_owned(), "--out".to_owned(), "out".to_owned()] } else { vec![command.to_owned()] };
        let code = run_with(&ctx, &args, &Services { producer: &Unavailable, reports: &Sink { published: RefCell::new(Vec::new()) } }, &mut out, &mut err);
        assert_eq!(code, semio_framework_repo_command_context::CANCELLED, "{command}");
        assert!(String::from_utf8(err).expect("utf8").contains(&format!("[schema {command}] Cancelled.")), "{command}");
    }
    assert_eq!(sandbox.snapshot(), before);
}

#[test]
fn the_german_wording_replaces_the_english_one_and_the_data_lines_stay_identical() {
    let recorded = fixture("🔣️.json");
    let case = &recorded["cases"].as_array().expect("cases")[1];
    let sandbox = Sandbox::repository(&files_of(&case["files"]), true);
    let stopped = never;
    let ctx = context(&sandbox.root, "de", &stopped);
    let run = |args: &[&str]| {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let args: Vec<String> = args.iter().map(|argument| (*argument).to_owned()).collect();
        let code = run_with(&ctx, &args, &Services { producer: &Unavailable, reports: &Sink { published: RefCell::new(Vec::new()) } }, &mut out, &mut err);
        (code, String::from_utf8(out).expect("utf8"), String::from_utf8(err).expect("utf8"))
    };
    let (code, out, _) = run(&["generate"]);
    assert_eq!((code, out.contains("2 Scopes, 4 Diagnosen.")), (0, true));
    let (code, out, _) = run(&["generate", "--check"]);
    assert_eq!((code, out.contains("ist aktuell (2 Scopes).")), (0, true));
    let (code, out, _) = run(&["check"]);
    assert_eq!(code, 1);
    assert!(out.contains("[schema check] modules=2 scopes=2 findings=") && out.contains("shared-code-table=46 unshared-codes=0"));
    let (code, _, err) = run(&["audit"]);
    assert_eq!((code, err.contains("--out")), (1, true));
}

fn production_repository() -> Sandbox {
    let recorded = fixture("🔣️.json");
    let case = &recorded["cases"].as_array().expect("cases")[1];
    let sandbox = Sandbox::repository(&files_of(&case["files"]), true);
    sandbox.copy_from_checkout(MODULE_SCHEMA);
    sandbox
}

#[test]
fn a_produced_dump_is_validated_against_the_production_schema_before_it_is_used() {
    let sandbox = production_repository();
    let stopped = never;
    let ctx = context(&sandbox.root, "en", &stopped);
    let sink = Sink { published: RefCell::new(Vec::new()) };
    let run = |producer: &dyn Producer, args: &[&str]| {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let args: Vec<String> = args.iter().map(|argument| (*argument).to_owned()).collect();
        let code = run_with(&ctx, &args, &Services { producer, reports: &sink }, &mut out, &mut err);
        (code, String::from_utf8(out).expect("utf8"), String::from_utf8(err).expect("utf8"))
    };
    let valid = r#"{"contractId":"schema-export-registry-entries-v1","generator":"test","entries":[{"scope":"framework.alpha","export":"Alpha","format":"rust"}]}"#;
    let (code, out, _) = run(&Canned(Ok(valid.to_owned())), &["verify"]);
    assert_eq!(code, 1);
    assert!(out.contains("[schema verify] rust entries=1 scopes=1 of "), "{out}");
    let (code, out, _) = run(&Canned(Ok(valid.to_owned())), &["entries", "--out", "dump.json"]);
    assert_eq!(code, 1);
    assert!(out.starts_with("reports/dump.json\n"), "{out}");
    assert_eq!(sink.published.borrow().len(), 1);
    assert_eq!(sink.published.borrow()[0].0, "dump.json");
    assert_eq!(sink.published.borrow()[0].1, format!("{}\n", json::pretty(&json::parse(valid).expect("parses"))));
    for rejected in [r#"{"contractId":"other","generator":"t","entries":[]}"#, r#"{"contractId":"schema-export-registry-entries-v1","generator":"t"}"#, r#"{"contractId":"schema-export-registry-entries-v1","generator":"t","entries":[{"scope":"A","export":"x","format":"rust"}]}"#, "not json"] {
        let (code, _, err) = run(&Canned(Ok(rejected.to_owned())), &["verify"]);
        assert_eq!(code, 1, "{rejected}");
        assert!(!err.is_empty(), "{rejected}");
    }
    let (code, _, err) = run(&Canned(Ok(valid.to_owned())), &["entries", "--out", "../escape.json"]);
    assert_eq!((code, err.trim_end()), (1, "Declared build report name required"));
    let (code, _, err) = run(&Canned(Err("the producer failed".to_owned())), &["verify"]);
    assert_eq!((code, err.contains("the producer failed")), (1, true));
}

#[test]
fn a_cancelled_producer_surfaces_as_a_cancellation() {
    let sandbox = production_repository();
    let stopped = AtomicBool::new(false);
    let cancelled = || stopped.load(Ordering::Relaxed);
    let ctx = context(&sandbox.root, "en", &cancelled);
    struct Interrupted<'a>(&'a AtomicBool);
    impl Producer for Interrupted<'_> {
        fn produce(&self, _: &Path, stopped: &dyn Fn() -> bool) -> Result<String, String> {
            self.0.store(true, Ordering::Relaxed);
            assert!(stopped());
            Err("cancelled".to_owned())
        }
    }
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_with(&ctx, &["verify".to_owned()], &Services { producer: &Interrupted(&stopped), reports: &Sink { published: RefCell::new(Vec::new()) } }, &mut out, &mut err);
    assert_eq!(code, semio_framework_repo_command_context::CANCELLED);
    assert!(String::from_utf8(err).expect("utf8").contains("[schema verify] Cancelled."));
}

#[test]
#[ignore = "walks the real checkout (minutes); SEMIO_CATALOG_REAL_OUT names the output directory the ticket script compares with the TypeScript run"]
fn the_non_mutating_modes_on_the_real_checkout_are_recorded_for_the_typescript_comparison() {
    let directory = PathBuf::from(std::env::var("SEMIO_CATALOG_REAL_OUT").expect("SEMIO_CATALOG_REAL_OUT"));
    std::fs::create_dir_all(&directory).expect("directory");
    let root = real_root();
    let stopped = never;
    let ctx = context(&root, "en", &stopped);
    let mut results = serde_json::Map::new();
    let report = directory.join("check-report.jsonl");
    let audit = directory.join("audit");
    let runs = [
        ("generate --check", vec!["generate".to_owned(), "--check".to_owned()]),
        ("check --report", vec!["check".to_owned(), "--report".to_owned(), report.to_string_lossy().into_owned()]),
        ("audit", vec!["audit".to_owned(), "--out".to_owned(), audit.to_string_lossy().into_owned()]),
    ];
    for (label, args) in runs {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run_with(&ctx, &args, &Services { producer: &Unavailable, reports: &Sink { published: RefCell::new(Vec::new()) } }, &mut out, &mut err);
        let lines = |bytes: Vec<u8>| -> Vec<Value> { String::from_utf8(bytes).expect("utf8").lines().filter(|line| !line.starts_with("[schema] ")).map(|line| Value::String(line.to_owned())).collect() };
        results.insert(label.to_owned(), serde_json::json!({ "stdout": lines(out), "stderr": lines(err), "exitCode": code }));
    }
    std::fs::write(directory.join("native-results.json"), serde_json::to_string_pretty(&Value::Object(results)).expect("json") + "\n").expect("results");
}
