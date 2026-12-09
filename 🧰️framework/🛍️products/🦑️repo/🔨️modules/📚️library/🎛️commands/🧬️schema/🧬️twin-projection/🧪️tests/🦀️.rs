use super::*;
use serde_json::Value;
use std::collections::BTreeMap;

const VECTORS: &str = include_str!("🧫️fixtures/🧬️twin-vectors/📼️cases.json");

fn checkout() -> Option<PathBuf> {
    let mut dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    loop {
        if dir.join("✏️s").is_dir() && dir.join("Cargo.toml").is_file() { return Some(dir); }
        if !dir.pop() { return None; }
    }
}

fn execute(root: &Path, args: &[String]) -> (i32, String, String) {
    let never = || false;
    let context = Context { root, language: "en", cancelled: &never };
    let mut words = vec!["twins".to_owned()];
    words.extend(args.iter().cloned());
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&context, &words, &mut out, &mut err);
    (code, String::from_utf8_lossy(&out).into_owned(), String::from_utf8_lossy(&err).into_owned())
}

fn scratch(name: &str) -> PathBuf {
    let root = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, PathBuf::from).join(format!("twins-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

fn put(root: &Path, files: &Value) {
    for (path, text) in files.as_object().unwrap() {
        let target = root.join(path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, text.as_str().unwrap()).unwrap();
    }
}

fn tree(root: &Path) -> BTreeMap<String, String> {
    fn visit(root: &Path, dir: &Path, into: &mut BTreeMap<String, String>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() { visit(root, &path, into); } else { into.insert(slash(path.strip_prefix(root).unwrap()), fs::read_to_string(&path).unwrap()); }
        }
    }
    let mut into = BTreeMap::new();
    visit(root, root, &mut into);
    into
}

#[test]
fn every_recorded_case_replays_the_typescript_commands() {
    let document: Value = serde_json::from_str(VECTORS).unwrap();
    for case in document["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let root = scratch(name);
        put(&root, &case["files"]);
        let shown = slash(&root);
        for (at, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            if let Some(files) = step.get("write") { put(&root, files); continue; }
            let argv: Vec<String> = step["argv"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect();
            let (code, out, err) = execute(&root, &argv);
            let label = format!("{name} step {at} {argv:?}");
            assert_eq!(i64::from(code), step["exit"].as_i64().unwrap(), "{label}: exit code, stderr {err}");
            assert_eq!(out.replace(&shown, "<root>"), step["stdout"].as_str().unwrap(), "{label}: stdout");
            match step.get("error") { Some(error) => assert_eq!(err.trim_end().replace(&shown, "<root>"), error.as_str().unwrap(), "{label}: error"), None => assert_eq!(err, "", "{label}: stderr") }
        }
        let expected: BTreeMap<String, String> = case["tree"].as_object().unwrap().iter().map(|(path, text)| (path.clone(), text.as_str().unwrap().to_owned())).collect();
        let actual = tree(&root);
        assert_eq!(actual.keys().collect::<Vec<_>>(), expected.keys().collect::<Vec<_>>(), "{name}: files");
        for (path, text) in &expected { assert_eq!(&actual[path], text, "{name}: {path}"); }
        let _ = fs::remove_dir_all(&root);
    }
}

#[test]
fn locale_compare_reproduces_the_collation_vectors() {
    let document: Value = serde_json::from_str(VECTORS).unwrap();
    for row in document["collation"].as_array().unwrap() {
        let (left, right) = (row["left"].as_str().unwrap(), row["right"].as_str().unwrap());
        let order = match equivalence::locale_compare(left, right) { std::cmp::Ordering::Less => -1, std::cmp::Ordering::Equal => 0, std::cmp::Ordering::Greater => 1 };
        assert_eq!(order, row["order"].as_i64().unwrap(), "{left:?} vs {right:?}");
    }
}

#[test]
fn json_round_trips_reproduce_javascript() {
    let document: Value = serde_json::from_str(VECTORS).unwrap();
    for row in document["jsonRoundTrips"].as_array().unwrap() {
        let text = row["text"].as_str().unwrap();
        match (json::parse(text), row["compact"].as_str()) {
            (Ok(value), Some(compact)) => {
                assert_eq!(json::stringify(&value, None), compact, "{text:?}");
                assert_eq!(json::stringify(&value, Some(2)), row["indented"].as_str().unwrap(), "{text:?}");
            }
            (Err(_), None) => {}
            (parsed, expected) => panic!("{text:?}: {parsed:?} vs {expected:?}"),
        }
    }
}

#[test]
fn the_record_prefix_pattern_matches_like_a_regular_expression() {
    let pattern = pattern::Pattern::compile("^(?:En|Din|Iso|Vdi)\\d*").unwrap();
    assert_eq!(pattern.first_match("En1993Root").as_deref(), Some("En1993"));
    assert_eq!(pattern.first_match("Din18599").as_deref(), Some("Din18599"));
    assert_eq!(pattern.first_match("Vdi").as_deref(), Some("Vdi"));
    assert_eq!(pattern.first_match("xEn1"), None);
    assert_eq!(pattern::Pattern::compile("^$").unwrap().first_match("").as_deref(), Some(""));
    assert_eq!(pattern::Pattern::compile("a|b+").unwrap().first_match("cbbd").as_deref(), Some("bb"));
    assert!(pattern::Pattern::compile("(a").is_err());
}

#[test]
fn cancellation_stops_a_run_with_the_cancelled_code() {
    let root = scratch("cancel");
    put(&root, &serde_json::json!({ "x/🔣️.json": "{}" }));
    let always = || true;
    let context = Context { root: &root, language: "de", cancelled: &always };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&context, &["twins".to_owned(), "check".to_owned(), "--under".to_owned(), "x".to_owned()], &mut out, &mut err);
    assert_eq!(code, 130);
    assert!(String::from_utf8_lossy(&err).contains("Abgebrochen"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_real_checkout_has_no_drift_in_any_twin() {
    let Some(root) = checkout() else { return };
    let (code, out, err) = execute(&root, &["check".to_owned(), "--strict".to_owned()]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert!(out.starts_with("[schema twins] check: identical="), "{out}");
    assert!(out.contains(" style=0 drift=0\n"), "{out}");
}
