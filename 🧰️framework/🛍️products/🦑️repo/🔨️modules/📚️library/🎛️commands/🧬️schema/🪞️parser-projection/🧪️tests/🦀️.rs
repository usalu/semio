use super::*;
use json_text::{parse_json, Dict, Value};
use std::path::{Path, PathBuf};

const DECLARED: &str = include_str!("../📖️declared-types/🧪️tests/🔣️.json");
const RENDERED: &str = include_str!("🧩️rendered-forms/🔣️.json");
const NULLABLE: &str = include_str!("🫥️nullable-fields/🔣️.json");
const WIDTHS: &str = include_str!("🔢️integer-widths/🔣️.json");
const GENERIC: &str = include_str!("🧷️generic-types/🔣️.json");

fn corpus(text: &str) -> Vec<Value> { parse_json(text).and_then(|value| value.dict().and_then(|root| root.get("cases").and_then(|cases| cases.array().map(<[Value]>::to_vec)))).expect("corpus") }
fn field<'a>(row: &'a Value, key: &str) -> Option<&'a Value> { row.dict().and_then(|dict| dict.get(key)) }
fn text<'a>(row: &'a Value, key: &str) -> Option<&'a str> { field(row, key).and_then(Value::string) }
fn definition(row: &Value) -> Dict { field(row, "definition").and_then(Value::dict).cloned().expect("definition") }

fn checkout() -> Option<PathBuf> {
    let mut dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    loop {
        if dir.join("✏️s").is_dir() && dir.join("Cargo.toml").is_file() { return Some(dir); }
        if !dir.pop() { return None; }
    }
}

fn execute(root: &Path, args: &[&str]) -> (i32, String, String) {
    let never = || false;
    let context = Context { root, language: "en", cancelled: &never };
    let mut words = vec!["parsers".to_owned()];
    words.extend(args.iter().map(|word| (*word).to_owned()));
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&context, &words, &mut out, &mut err);
    (code, String::from_utf8_lossy(&out).into_owned(), String::from_utf8_lossy(&err).into_owned())
}

#[test]
fn dumps_the_real_checkout_when_asked() {
    let (Some(directory), Some(root)) = (std::env::var_os("PARSERS_DUMP_DIR"), checkout()) else { return };
    let directory = PathBuf::from(directory);
    for (name, args) in [("check", vec!["check"]), ("report", vec!["report"])] {
        let (code, out, err) = execute(&root, &args);
        std::fs::write(directory.join(format!("native-{name}.txt")), out).unwrap();
        std::fs::write(directory.join(format!("native-{name}.err")), format!("exit={code}\n{err}")).unwrap();
    }
}

#[test]
fn declared_type_corpus_agrees_with_the_independent_rust_parser_vectors() {
    for row in corpus(DECLARED) {
        let declared = matches!(field(&row, "declared"), Some(Value::Bool(true)));
        assert_eq!(declared_types::declares("🦀️rust", text(&row, "source").unwrap(), text(&row, "name").unwrap()), declared, "{}", text(&row, "id").unwrap());
    }
}

#[test]
fn rendered_forms_corpus_renders_the_recorded_text() {
    for row in corpus(RENDERED) {
        let name = text(&row, "name").unwrap();
        let definition = definition(&row);
        let taken: Vec<String> = field(&row, "taken").and_then(Value::array).map(|names| names.iter().filter_map(|entry| entry.string().map(str::to_owned)).collect()).unwrap_or_default();
        let is_taken = |candidate: &str| taken.iter().any(|entry| entry == candidate);
        let expected = |key: &str| text(&row, key).map(str::to_owned);
        assert_eq!(type_render::render_graphql("Row", &definition, &is_taken), expected("graphql"), "GraphQL: {name}");
        assert_eq!(type_render::render_proto("Row", &definition, &is_taken), expected("protobuf"), "protobuf: {name}");
        assert_eq!(type_render::render_ts_type("Row", &definition, None), expected("typescript"), "TypeScript: {name}");
    }
}

#[test]
fn nullable_fields_corpus_renders_the_recorded_text() {
    let never = |_: &str| false;
    for row in corpus(NULLABLE) {
        let name = text(&row, "name").unwrap();
        let definition = definition(&row);
        assert_eq!(type_render::render_graphql("Row", &definition, &never), text(&row, "graphql").map(str::to_owned), "{name}");
        assert_eq!(type_render::render_proto("Row", &definition, &never), text(&row, "protobuf").map(str::to_owned), "{name}");
    }
}

#[test]
fn integer_widths_corpus_keeps_the_graphql_scalar() {
    let never = |_: &str| false;
    for row in corpus(WIDTHS) {
        let node = field(&row, "node").cloned().unwrap();
        let mut properties = Dict::new();
        properties.set("value", node.clone());
        properties.set("again", node);
        let mut object = Dict::new();
        object.set("type", Value::Str("object".to_owned()));
        object.set("properties", Value::Obj(properties));
        object.set("required", Value::Arr(vec![Value::Str("value".to_owned()), Value::Str("again".to_owned())]));
        let scalar = text(&row, "scalar").unwrap();
        let rendered = type_render::render_graphql("Query", &object, &never).unwrap();
        assert!(rendered.contains(&format!("value: {scalar}!")) && rendered.contains(&format!("again: {scalar}!")), "{}: {rendered}", text(&row, "id").unwrap());
        assert_eq!(rendered.matches("scalar ").count(), usize::from(scalar != "Int"), "{}", text(&row, "id").unwrap());
    }
}

#[test]
fn guard_helper_blocks_state_the_prefix_everywhere() {
    let block = guard_helpers::helpers_block("probe");
    assert!(block.contains("probeExactObject") && !block.contains("<helper>") && !block.contains("{{"));
    assert!(guard_helpers::closed_helper("probe").contains("probeClosed"));
}

#[test]
fn generic_types_corpus_refuses_or_projects_the_parser() {
    let base = std::env::temp_dir().join(format!("semio-parsers-generic-{}", std::process::id()));
    let never = || false;
    let quiet = |_: &str| {};
    let probe = Probe { cancelled: &never, progress: &quiet };
    for row in corpus(GENERIC) {
        let name = text(&row, "name").unwrap();
        let root = base.join(name);
        let directory = root.join("✏️s").join("oracle").join(name).join(name).join("🧬️schema");
        std::fs::create_dir_all(&directory).unwrap();
        let schema = field(&row, "schema").unwrap();
        std::fs::write(directory.join("🔣️.json"), format!("{}\n", json_text::json_value(schema, false))).unwrap();
        std::fs::write(directory.join("🟦️.ts"), format!("/** 🌱️ Hand-written declarations of the {name} case. */\n{}", text(&row, "seed").unwrap())).unwrap();
        let scope = format!("✏️s/oracle/{name}");
        let root_text = root.to_string_lossy().replace('\\', "/");
        let options = ProjectionOptions { root: root_text.clone(), apply: true, under: scope.clone(), formats: ["🟦️typescript".to_owned()].into_iter().collect(), closing: false, replace: Default::default(), restate: Vec::new(), distribute: Vec::new(), unowned: Some(Vec::new()), catalog: None };
        let report = project_parsers(&options, &probe).unwrap();
        let refused: Vec<&str> = field(&row, "refused").and_then(Value::array).unwrap().iter().filter_map(Value::string).collect();
        assert_eq!(report.refused.len(), refused.len(), "{name}: {:?}", report.refused);
        for (position, expected) in refused.iter().enumerate() { assert!(report.refused[position].contains(expected), "{name}: {}", report.refused[position]); }
        let emitted = std::fs::read_to_string(directory.join("🟦️.ts")).unwrap();
        assert_eq!(emitted.contains("export function parseWrapper("), refused.is_empty(), "{name}");
        assert!(!emitted.contains(" as unknown as "), "{name}");
        let check = check_parsers(&root_text, Some(&[scope]), Some(&[]), &probe).unwrap();
        assert!(check.ok && check.pending.is_empty() && check.drift.is_empty() && check.dangling.is_empty() && check.helperless.is_empty(), "{name}");
    }
    let _ = std::fs::remove_dir_all(&base);
}
