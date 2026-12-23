"""🗂️ Compiles the layer editing, caching and listing functions out of the editor crate and runs them over its fixtures."""
import json, pathlib, subprocess

root = pathlib.Path(__file__).resolve().parents[7]
editor = root / "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"
out = root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/SHOOTING-PLUGIN-END-TO-END/🗑️generated/layerui-logic"
out.mkdir(parents=True, exist_ok=True)


def cut(path, start, end):
    source = (editor / path).read_text()
    at = source.index(start)
    return source[at:source.index(end, at)]


def literal(text):
    return '"' + "".join(c if c.isascii() and (c.isalnum() or c == " ") else "\\u{%x}" % ord(c) for c in text) + '"'


binary = "🎚️config/🚪️io/💾️binary/🦀️.rs"
mapping = cut(binary, "impl ShootingLayerMapping {", "/// 🖌️ The persisted fill styles.")
edit = cut("🎮️commands/📷️shot/🦀️.rs", "    fn edit_layer_mappings(", "    fn patch_drawing(").replace("crate::", "")
cache = (editor / "🫧️transient/🦀️.rs").read_text()
constants = cache[cache.index("/// 🗃️ Most models"):cache.index("/// 🫧️ The layers of the models")]
report = cache[cache.index("impl ShootingTransient {"):cache.index("//#endregion 🔖️State")]
listing = cut("📌️panels/🔍️inspection/🦀️.rs", "struct DrawingLayers<'a> {", "fn mapping_of<'a>(")

prelude = """
#![allow(dead_code)]
const MAXIMUM_LAYER_NAME_CHARS: usize = 256;
const MAXIMUM_LINE_WIDTH: f64 = 64.0;
#[derive(Clone, Debug, PartialEq)]
struct ShootingLayerMapping { source: String, target: Option<String>, color: Option<String>, width: Option<f64>, fill_color: Option<String>, visible: bool }
fn default_layer_visible() -> bool { true }
struct ShootingDrawing { layer_mappings: Vec<ShootingLayerMapping> }
#[derive(Clone, Default)]
struct ShootingTransient { models: Vec<ShootingModelLayers> }
#[derive(Clone)]
struct ShootingModelLayers { token: String, layers: Vec<String>, truncated: bool }
"""


def expected_mapping(row):
    option = lambda key: f"Some({literal(row[key])}.to_string())" if key in row else "None"
    width = f"Some({float(row['width'])}f64)" if "width" in row else "None"
    return f"ShootingLayerMapping {{ source: {literal(row['source'])}.to_string(), target: {option('target')}, color: {option('color')}, width: {width}, fill_color: {option('fillColor')}, visible: {str(row.get('visible', True)).lower()} }}"


vectors = json.loads((editor / "🎮️commands/📷️shot/🧪️tests/🧫️fixtures/🔢️field-values.json").read_text())
body = ["let mut mappings: Vec<ShootingLayerMapping> = Vec::new();"]
for row in vectors["layerMappingKeys"]:
    body.append(f"assert_eq!(ShootingLayerMapping::new({literal(row['source'])}).key(), \"{row['key']}\");")
for case in vectors["layerMappingCases"]:
    call = f"edit_layer_mappings(&mappings, &{literal(case['field'])}, &{literal(case['value'])})"
    valid = "next.iter().all(|m| m.is_valid())"
    if case["accepted"]:
        expected = ", ".join(map(expected_mapping, case["expected"]))
        body.append(f"{{ let next = {call}.expect(\"accepted\"); assert!({valid}); mappings = next; assert_eq!(mappings, vec![{expected}]); }}")
    else:
        body.append(f"assert!({call}.is_none_or(|next| !{valid}), \"refused\");")

layers = json.loads((editor / "📌️panels/🔍️inspection/🧪️tests/🧫️fixtures/🔣️panels.json").read_text())["layers"]
style = ", ".join(expected_mapping(row) for row in layers["mappings"])
names = ", ".join(f"{literal(name)}.to_string()" for name in layers["report"])
sources = lambda rows: ", ".join(literal(row["field"].split(":", 2)[-1] if row["field"].startswith("layerMapping") else row["field"].split(":", 1)[1]) for row in rows)
body.append(f"let style = ShootingDrawing {{ layer_mappings: vec![{style}] }};")
body.append(f"let read = ShootingTransient::default().with_report(\"t\", &[{names}], false);")
for key, model in (("unread", "None"), ("read", "Some(&read.models[0])")):
    orphans = sources(layers[key].get("orphans", []))
    body.append(f"{{ let listed = drawing_layers(&style, {model}); assert_eq!(listed.names, vec![{sources(layers[key]['switches'])}] as Vec<&str>); assert_eq!(listed.orphans, vec![{orphans}] as Vec<&str>); }}")
body.append("""
let mut cache = ShootingTransient::default();
for index in 0..10 { cache = cache.with_report(&index.to_string(), &["a".to_string()], false); }
cache = cache.with_report("5", &["b".to_string(), "a".to_string(), "b".to_string()], false);
assert_eq!(cache.models.iter().map(|m| m.token.as_str()).collect::<Vec<_>>(), ["2", "3", "4", "6", "7", "8", "9", "5"]);
assert_eq!((cache.models[7].layers.clone(), cache.models[7].truncated), (vec!["a".to_string(), "b".to_string()], false));
let many: Vec<String> = (0..300).map(|index| format!("{index:03}")).collect();
let big = cache.with_report("big", &many, false);
assert_eq!((big.models.last().unwrap().layers.len(), big.models.last().unwrap().truncated), (256, true));
println!("layer editing, listing and cache cases passed");
""")
(out / "main.rs").write_text(prelude + mapping + edit + constants + report + listing + "fn main() {\n" + "\n".join(body) + "\n}\n")
subprocess.run(["rustc", "--edition", "2021", "main.rs", "-o", "check"], cwd=out, check=True)
subprocess.run([str(out / "check")], check=True)
