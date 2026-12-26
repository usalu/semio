#!/usr/bin/env python3
"""🧪️ Two laws for what publications without a base had taken: the rows of a matrix question, and the labels and
descriptions of cad's command arguments. python3 apply.py <tree> (after the build; the frozen view stays as it is)."""
import json, pathlib, re, sys

tree = pathlib.Path(sys.argv[1])
ANY = "/🗿️artifacts/{}/🏅️standards/🔖️1/🪆️subsets/✳️any/"
PLAYBOOK = tree / ("✏️s/🔌️plugins/📖️playbook" + ANY.format("📖️playbook"))
CAD = tree / ("✏️s/🔌️plugins/📐️cad" + ANY.format("📐️cad"))


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    if not path.exists() or path.read_text() != text:
        path.write_text(text)
        print("wrote", path.relative_to(tree))


def append(path, name, text):
    held = path.read_text()
    if f"fn {name}(" not in held:
        path.write_text(held.rstrip("\n") + "\n" + text)
        print("extended", path.relative_to(tree))


matrix = {"schema": "playbook.program", "id": "rating", "version": "1", "title": "Rating", "steps": [{"id": "s1", "title": "Rate", "blocks": [{"id": "walls", "label": "Rate each wall", "kind": "matrix", "rows": [{"value": "south", "label": "South wall"}, {"value": "north;side", "label": "North; side", "src": "https://example.org/north.png"}], "options": [{"value": "good", "label": "Good"}, {"value": "poor", "label": "Poor"}]}]}]}
write(PLAYBOOK / "🧪️tests/🧫️fixtures/🔲️matrix/🔣️.json", json.dumps(matrix, ensure_ascii=False, indent=2) + "\n")
append(PLAYBOOK / "🚪️io/🔀️exchange/🧪️tests/🔬️unit/🦀️.rs", "a_matrix_question_keeps_its_rows_through_every_imported_format", '''
/// 🔲️ LAW: the rows and the columns of a matrix question come back from every imported format, and serde_json reads the same rows.
#[test]
fn a_matrix_question_keeps_its_rows_through_every_imported_format() {
    const MATRIX: &str = include_str!("../../../../🧪️tests/🧫️fixtures/🔲️matrix/🔣️.json");
    let spec: PlaybookSpec = semio_framework_pack_json::from_json_str(MATRIX, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("matrix");
    for format in PlaybookFileFormat::ALL.into_iter().filter(|format| *format != PlaybookFileFormat::Pdf) {
        let file = export_file(&spec, format).expect("export");
        let read = import_file(&file.name, &file.bytes).expect("import");
        assert_eq!(read.spec, spec, "{format:?}\\n{}", String::from_utf8_lossy(&file.bytes));
    }
    let ours: serde_json::Value = serde_json::from_slice(&export_file(&spec, PlaybookFileFormat::Json).expect("export").bytes).expect("json");
    let theirs: serde_json::Value = serde_json::from_str(MATRIX).expect("matrix");
    assert_eq!(ours["steps"][0]["blocks"][0]["rows"], theirs["steps"][0]["blocks"][0]["rows"]);
}
''')

manifest = (CAD / "✏️editor/🧭️app-manifest/🦀️.rs").read_text()
ARGUMENT = re.compile(r'ActionArgDef::\w+\("(\w+)", LocalizedLabel::native\("([^"]*)", "([^"]*)"\)\)(?:\.describe\(LocalizedLabel::native\("([^"]*)", "([^"]*)"\)\))?')
commands = {}
for command in ("deleteObject", "duplicateObject", "addNode", "renameNode", "translateSelection", "rotateSelection", "scaleSelection", "applyTransformation"):
    line = next(line for line in manifest.split("\n") if f'.command_args("{command}",' in line)
    found = ARGUMENT.findall(line)
    assert len(found) == line.count("ActionArgDef::"), (command, len(found))
    commands[command] = [{"id": a, "label": [b, c], **({"description": [d, e]} if d else {})} for a, b, c, d, e in found]
write(CAD / "✏️editor/🧪️tests/🧫️fixtures/🏷️argument-labels/🔣️.json", json.dumps({"commands": commands}, ensure_ascii=False, indent=2) + "\n")
append(CAD / "✏️editor/🧪️tests/🔬️unit/🖼️rendered-scene-and-manifest/🦀️.rs", "every_object_and_transform_argument_keeps_its_label_and_description", '''
/// 🏷️ LAW: each argument of the object and transform commands carries its own label and description in both languages, which an agent reads to call them.
#[test]
fn every_object_and_transform_argument_keeps_its_label_and_description() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🏷️argument-labels/🔣️.json")).expect("argument labels");
    let definition = create_cad_app();
    let both = |label: &semio_ui_locale::LocalizedLabel| [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De].map(|locale| label.resolve(semio_ui_locale::Terminology::Native, locale).to_string());
    for (command, expected) in law["commands"].as_object().expect("commands") {
        let args = definition.commands.iter().find(|row| row.id == *command).map(|row| &row.args).or_else(|| definition.actions.iter().find(|row| row.id == *command).map(|row| &row.args)).unwrap_or_else(|| panic!("{command} is declared"));
        let held: Vec<serde_json::Value> = args.iter().map(|arg| {
            let mut row = serde_json::json!({ "id": arg.id, "label": both(&arg.label) });
            if let Some(description) = arg.description.as_ref() { row["description"] = serde_json::json!(both(description)); }
            row
        }).collect();
        assert_eq!(serde_json::Value::Array(held), *expected, "{command}");
    }
}
''')
