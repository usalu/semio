"""🩹️ Idempotently applies the draw operator fixes (degrees, English and German refusals) to whatever version of the extension is on disk.

Usage: python3 generation2d-fix-operators.apply.py <draw extension folder> [--check]
"""
import json, os, re, sys

os.chdir(sys.argv[1])
CHECK = "--check" in sys.argv
absent, changed = [], []


def read(path):
    with open(path, encoding="utf8") as file:
        return file.read()


def write(path, text):
    if text != read(path):
        changed.append(path)
        if not CHECK:
            with open(path, "w", encoding="utf8") as file:
                file.write(text)


def edit(path, pairs):
    text = read(path)
    for old, new in pairs:
        if new in text:
            continue
        if old in text:
            text = text.replace(old, new)
        else:
            absent.append((path, old[:90]))
    write(path, text)


def refusals(path, fixed, formatted=()):
    text = read(path)
    for english, german in fixed:
        text = text.replace(f'refuse("{english}")', f'refuse("{english}", "{german}")')
        if f'refuse("{english}", "{german}")' not in text:
            absent.append((path, english))
    for english, german in formatted:
        text = text.replace(f'refuse(format!("{english}"))', f'refuse(format!("{english}"), format!("{german}"))')
        if f'format!("{german}")' not in text:
            absent.append((path, english))
    write(path, text)


values = "🧰️values/🦀️.rs"
edit(values, [
    ('use semio_framework_2d::{DrawingError, PathSegment, Vec2};\n', 'use semio_framework_2d::{DrawingError, PathSegment, Vec2};\nuse semio_framework_expression::AngleUnit;\n'),
    ("""/// 🚫️ A refusal with a message.
pub fn refuse(message: impl Into<String>) -> EvalError {
    EvalError::InvalidInput(message.into())
}""", """/// 🚫️ A refusal in English and German, with no default language.
pub fn refuse(english: impl std::fmt::Display, german: impl std::fmt::Display) -> EvalError {
    EvalError::InvalidInput(format!("{english} / {german}"))
}

/// 📐️ Reads an angle port: degrees, positive counter-clockwise on the y-down page, as the kernel's radians.
pub fn radians(input: &Dictionary, key: &str) -> Result<f64, EvalError> {
    Ok(-AngleUnit::Degree.to_si(read_number(input, key)?))
}"""),
    ('refuse(format!("{key} must not be negative"))', 'refuse(format!("{key} must not be negative"), format!("{key} darf nicht negativ sein"))'),
    ('refuse(format!("{key} must be between {low} and {high}"))', 'refuse(format!("{key} must be between {low} and {high}"), format!("{key} muss zwischen {low} und {high} liegen"))'),
    ('refuse(format!("{key} must be one of {}", options.iter().map(|(name, _)| *name).collect::<Vec<_>>().join(", "))))', '{\n        let words = options.iter().map(|(name, _)| *name).collect::<Vec<_>>().join(", ");\n        refuse(format!("{key} must be one of {words}"), format!("{key} muss eines von {words} sein"))\n    })'),
    ('refuse(format!("{what} must be a point"))', 'refuse(format!("{what} must be a point"), format!("{what} muss ein Punkt sein"))'),
    ('refuse(format!("{key} holds more than {} points", geometry::MAX_POINTS))', 'refuse(format!("{key} holds more than {} points", geometry::MAX_POINTS), format!("{key} enthält mehr als {} Punkte", geometry::MAX_POINTS))'),
    ('refuse(format!("{value_key} expects a color")))?;\n            for', 'refuse(format!("{value_key} expects a color"), format!("{value_key} erwartet eine Farbe")))?;\n            for'),
    ('refuse(format!("{value_key} expects a color")))?;\n            }', 'refuse(format!("{value_key} expects a color"), format!("{value_key} erwartet eine Farbe")))?;\n            }'),
    ('Err(refuse(format!("{value_key} parts must be between 0 and 1")))', 'Err(refuse(format!("{value_key} parts must be between 0 and 1"), format!("die Anteile von {value_key} müssen zwischen 0 und 1 liegen")))'),
    ('refuse(format!("{what} must be a drawing"))', 'refuse(format!("{what} must be a drawing"), format!("{what} muss eine Zeichnung sein"))'),
    ('refuse(format!("{key} needs between 1 and 1000 drawings"))', 'refuse(format!("{key} needs between 1 and 1000 drawings"), format!("{key} braucht 1 bis 1000 Zeichnungen"))'),
    ('refuse(format!("the drawing is too detailed to measure (more than {} points)", geometry::MAX_POINTS))', 'refuse(format!("the drawing is too detailed to measure (more than {} points)", geometry::MAX_POINTS), format!("die Zeichnung ist zu detailliert zum Messen (mehr als {} Punkte)", geometry::MAX_POINTS))'),
    ('refuse("the drawing is too detailed to measure")', 'refuse("the drawing is too detailed to measure", "die Zeichnung ist zu detailliert zum Messen")'),
    ('refuse("the result is empty")', 'refuse("the result is empty", "das Ergebnis ist leer")'),
    ('refuse("the result is not a finite number")', 'refuse("the result is not a finite number", "das Ergebnis ist keine endliche Zahl")'),
])

arrange = "🔀️arrange/🦀️.rs"
refusals(arrange, [("a skew angle must stay below a right angle", "ein Scherwinkel muss unter einem rechten Winkel bleiben"), ("the drawing is empty", "die Zeichnung ist leer"), ("a drawing without extent cannot be fitted", "eine Zeichnung ohne Ausdehnung lässt sich nicht einpassen"), ("there are more layer numbers than drawings", "es gibt mehr Ebenennummern als Zeichnungen"), ("the result is empty", "das Ergebnis ist leer")], [("columns times rows must not exceed {MAX_COPIES}", "Spalten mal Zeilen dürfen {MAX_COPIES} nicht überschreiten"), ("layers[{index}] must be a number", "layers[{index}] muss eine Zahl sein")])
edit(arrange, [
    ('moved(input, Affine2D::rotate(read_number(input, "angle")?))', 'moved(input, Affine2D::rotate(radians(input, "angle")?))'),
    ('let [ax, ay] = numbers(input, ["ax", "ay"])?;', 'let [ax, ay] = numbers(input, ["ax", "ay"])?.map(|degrees| AngleUnit::Degree.to_si(degrees));'),
    ('let [x, y, angle] = numbers(input, ["x", "y", "angle"])?;', 'let [x, y] = numbers(input, ["x", "y"])?;\n        let angle = radians(input, "angle")?;'),
    ('let [cx, cy, sweep] = numbers(input, ["cx", "cy", "sweep"])?;', 'let [cx, cy] = numbers(input, ["cx", "cy"])?;\n        let sweep = radians(input, "sweep")?;'),
    ('use neural_engine::{Dictionary, EvalError};\n', 'use neural_engine::{Dictionary, EvalError};\nuse semio_framework_expression::AngleUnit;\n'),
])

shapes = "🔷️shapes/🦀️.rs"
refusals(shapes, [("a sector needs a radius and a sweep", "ein Kreissektor braucht einen Radius und einen Öffnungswinkel"), ("inner must be smaller than outer", "inner muss kleiner als outer sein"), ("an arrow needs two different points", "ein Pfeil braucht zwei verschiedene Punkte"), ("decimals must be between 0 and 9", "decimals muss zwischen 0 und 9 liegen"), ("unsupported font family", "nicht unterstützte Schriftfamilie"), ("a dimension needs two different points and a size above zero", "eine Bemaßung braucht zwei verschiedene Punkte und eine Größe über null")])
edit(shapes, [('let [start, sweep] = numbers(input, ["start", "sweep"])?;', 'let (start, sweep) = (radians(input, "start")?, radians(input, "sweep")?);')])

paths = "🛤️paths/🦀️.rs"
refusals(paths, [("an arc needs a radius and a sweep", "ein Bogen braucht einen Radius und einen Öffnungswinkel"), ("a spline needs at least 2 points", "ein Spline braucht mindestens 2 Punkte"), ("the drawing has no outline to edit", "die Zeichnung hat keinen Umriss zum Bearbeiten"), ("the offset collapses the outline", "der Versatz lässt den Umriss zusammenfallen"), ("a contour is too detailed to simplify (more than 5000 points)", "eine Kontur ist zum Vereinfachen zu detailliert (mehr als 5000 Punkte)"), ("the drawing has no length", "die Zeichnung hat keine Länge"), ("t must be between 0 and 1", "t muss zwischen 0 und 1 liegen")])
edit(paths, [
    ('let [start, sweep] = numbers(input, ["start", "sweep"])?;', 'let (start, sweep) = (radians(input, "start")?, radians(input, "sweep")?);'),
    ('.map_err(refuse)?)', '.map_err(EvalError::InvalidInput)?)'),
    ('let angle = tangent[1].atan2(tangent[0]);', 'let angle = -tangent[1].atan2(tangent[0]).to_degrees();'),
])

label = "🔤️label/🦀️.rs"
refusals(label, [("Missing or unsupported authored font family", "Fehlende oder nicht unterstützte Schriftfamilie"), ("the text is too long", "der Text ist zu lang")])
edit(label, [('let angle = if optional(input, "angle").is_some() { read_number(input, "angle")? } else { 0.0 };', 'let angle = if optional(input, "angle").is_some() { radians(input, "angle")? } else { 0.0 };')])

style = "🎨️style/🦀️.rs"
refusals(style, [("dash needs at most 64 lengths with at least one above zero", "dash braucht höchstens 64 Längen, mindestens eine davon über null"), ("opacity must be between 0 and 1", "opacity muss zwischen 0 und 1 liegen")], [("dash[{index}] must be a length", "dash[{index}] muss eine Länge sein")])

inspect = "🔍️inspect/🦀️.rs"
refusals(inspect, [("the drawing is empty", "die Zeichnung ist leer"), ("the drawing has too many points", "die Zeichnung hat zu viele Punkte")])
edit(inspect, [
    ('.map_err(|_| refuse("the PDF export failed"))?;', '.map_err(|_| refuse("the PDF export failed", "der PDF-Export ist fehlgeschlagen"))?;'),
    ('None => Err(refuse(reply.get("error").and_then(semio_framework_pack_json::Value::as_str).unwrap_or("the PDF export failed"))),', 'None => Err(reply.get("error").and_then(semio_framework_pack_json::Value::as_str).map_or_else(|| refuse("the PDF export failed", "der PDF-Export ist fehlgeschlagen"), |error| EvalError::InvalidInput(error.into()))),'),
])

geometry = "📐️geometry/🦀️.rs"
edit(geometry, [
    ('format!("path data expects a number at position {start}")', 'format!("path data expects a number at position {start} / Pfaddaten erwarten eine Zahl an Position {start}")'),
    ('format!("path data expects a flag at position {at}")', 'format!("path data expects a flag at position {at} / Pfaddaten erwarten ein Flag an Position {at}")'),
    ('format!("path data expects a command at position {at}")', 'format!("path data expects a command at position {at} / Pfaddaten erwarten einen Befehl an Position {at}")'),
    ('"path data must start with a move command".into()', '"path data must start with a move command / Pfaddaten müssen mit einem Move-Befehl beginnen".into()'),
    ('format!("unknown path command {}", other as char)', 'format!("unknown path command {} / unbekannter Pfadbefehl {}", other as char, other as char)'),
    ('"path data is too long".into()', '"path data is too long / Pfaddaten sind zu lang".into()'),
])

root = "🦀️.rs"
text = read(root)
for old, new in [
    ('number("start", 0.0), number("sweep", FRAC_PI_2)]', 'number("start", 0.0), number("sweep", 90.0)]'),
    ('number("angle", FRAC_PI_2)', 'number("angle", 90.0)'),
    ('number("sweep", TAU)', 'number("sweep", 360.0)'),
    ('"Rotates a drawing around the origin"]', '"Rotates a drawing around the origin, degrees counter-clockwise"]'),
    ("use std::f64::consts::{FRAC_PI_2, TAU};\n", ""),
]:
    text = text.replace(old, new)
if "FRAC_PI_2" in text or "TAU" in text:
    absent.append((root, "a radian default is left in the operator table"))
write(root, text)

translations = "🌐️translations/🔣️.json"
raw = read(translations)
table = json.loads(raw)
for operator, entry in table.items():
    for name, words in entry.get("channels", {}).items():
        angular = name == "angle" or (name in ("start", "sweep") and operator in ("draw.shape.sector", "draw.path.arc", "draw.array.polar")) or (operator == "draw.xform.skew" and name in ("ax", "ay")) or (operator == "draw.path.at" and name == "direction")
        if angular:
            for language, unit in (("en", "degrees"), ("de", "Grad")):
                words[language] = words[language].split(" (")[0] + f" ({unit})"
table["draw.xform.rotate"]["summary"] = {"en": "Rotates a drawing around the origin, degrees counter-clockwise", "de": "Dreht eine Zeichnung um den Ursprung, in Grad gegen den Uhrzeigersinn"}
write(translations, json.dumps(table, ensure_ascii=False, indent=2) + ("\n" if raw.endswith("\n") else ""))

unit = "🧪️tests/🔬️unit/🦀️.rs"
edit(unit, [('(Err(error), Some(needle)) if error.to_string().contains(needle) => {}', '(Err(error), Some(needle)) if error.to_string().contains(needle) && case.get("refusesDe").and_then(Json::as_str).is_none_or(|german| error.to_string().contains(german)) => {}')])
DESCRIPTOR_TEST = '''
#[test]
fn packaged_descriptor_carries_the_registry_manifest() {
    let descriptor = json(include_str!("../../🧩️component/🔣️.json"));
    let live = json(&extension_manifest_json());
    let topics = descriptor.get("manifest").and_then(|manifest| manifest.get("topicContributions")).and_then(Json::as_array).expect("topics");
    assert_eq!(topics.len(), 1);
    for topic in topics {
        let packaged = json(topic.get("payload").and_then(|payload| payload.get("manifestJson")).and_then(Json::as_str).expect("manifest"));
        assert!(packaged == live, "the descriptor is stale: run `repo run @semio-tech/flow-extension-draw-rust:package`");
    }
}
'''
if "fn packaged_descriptor_carries_the_registry_manifest" not in read(unit):
    write(unit, read(unit) + DESCRIPTOR_TEST)

manifest = "📦️packages/🦀️rust/Cargo.toml"
VALUE = 'semio-framework-value = { path = "../../../../../../../🧰️framework/🔨️modules/🌱️value/📦️packages/🦀️rust" }\n'
EXPRESSION = 'semio-framework-expression = { path = "../../../../../../../🧰️framework/🔨️modules/🧮️expression/📦️packages/🦀️rust" }\n'
if EXPRESSION not in read(manifest):
    edit(manifest, [(VALUE, VALUE + EXPRESSION)])

cases = "🧪️tests/🧫️fixtures/🔣️.json"
GERMAN = {"width must not be negative": "width darf nicht negativ sein", "ry must not be negative": "ry darf nicht negativ sein", "r must not be negative": "r darf nicht negativ sein", "radius must not be negative": "radius darf nicht negativ sein", "height must not be negative": "height darf nicht negativ sein", "tolerance must not be negative": "tolerance darf nicht negativ sein", "size must not be negative": "size darf nicht negativ sein", "count must be between": "count muss zwischen", "sides must be between": "sides muss zwischen", "columns must be between": "columns muss zwischen", "inner must be smaller": "inner muss kleiner", "two different points": "zwei verschiedene Punkte", "radius and a sweep": "Radius und einen Öffnungswinkel", "sweep": "Öffnungswinkel", "must start with a move": "mit einem Move-Befehl", "collapses": "zusammenfallen", "between 0 and 1": "zwischen 0 und 1", "cap must be one of": "cap muss eines von", "axis must be one of": "axis muss eines von", "right angle": "rechten Winkel", "without extent": "ohne Ausdehnung", "between 1 and 1000": "1 bis 1000", "must not exceed": "nicht überschreiten", "more layer numbers": "mehr Ebenennummern", "font family": "Schriftfamilie", "must be a point": "muss ein Punkt sein", "empty": "leer"}
lines = []
for line in read(cases).split("\n"):
    found = re.match(r'\{"op": "([^"]+)"', line)
    operator = found.group(1) if found else ""
    refused = re.search(r'"refuses": "([^"]*)"', line)
    if refused and refused.group(1) in GERMAN and '"refusesDe"' not in line:
        line = line.replace(refused.group(0), refused.group(0) + f', "refusesDe": "{GERMAN[refused.group(1)]}"', 1)
    if operator in ("draw.shape.sector", "draw.path.arc") and '"input": {}' in line:
        line = line.replace('"bounds": [0, 0, 10, 10]', '"bounds": [0, -10, 10, 10]')
    if operator == "draw.shape.sector":
        line = line.replace('"sweep": 10}', '"sweep": 400}')
    if operator == "draw.path.arc" and "-1.5707963267948966" in line:
        line = line.replace("-1.5707963267948966", "-90").replace('"bounds": [0, -10, 10, 10]', '"bounds": [0, 0, 10, 10]')
    if operator == "draw.xform.rotate" and "1.5707963267948966" in line:
        line = line.replace('"angle": 1.5707963267948966', '"angle": 90')
        line = line.replace("[-10, 10, 10, 10]", "[0, -20, 10, 10]") if '"dx": 10' in line else line.replace("[-10, 0, 10, 10]", "[0, -10, 10, 10]")
    if operator == "draw.xform.skew":
        line = line.replace("0.7853981633974483", "45").replace('"ax": 1.6}', '"ax": 90}')
    if operator == "draw.array.polar":
        line = line.replace("3.141592653589793", "180")
    lines.append(line)
text = "\n".join(lines)
for case in json.loads(text):
    if re.search(r'"(angle|start|sweep|ax|ay)": -?[0-9]\.[0-9]{5,}', json.dumps(case)):
        absent.append((cases, "radian input left in " + case["op"]))
write(cases, text)

oracle = "🧪️tests/🔬️oracle/🟦️.ts"
edit(oracle, [
    ("const TAU = Math.PI * 2\n", "const TAU = Math.PI * 2\nconst turn = (degrees: number) => (-degrees * Math.PI) / 180\n"),
    ('"shape.sector": { cx: 0, cy: 0, r: 10, start: 0, sweep: TAU / 4 },', '"shape.sector": { cx: 0, cy: 0, r: 10, start: 0, sweep: 90 },'),
    ('"path.arc": { cx: 0, cy: 0, r: 10, start: 0, sweep: TAU / 4 },', '"path.arc": { cx: 0, cy: 0, r: 10, start: 0, sweep: 90 },'),
    ('"xform.mirror": { x: 0, y: 0, angle: TAU / 4 },', '"xform.mirror": { x: 0, y: 0, angle: 90 },'),
    ('"array.polar": { count: 6, cx: 0, cy: 0, sweep: TAU, turn: true },', '"array.polar": { count: 6, cx: 0, cy: 0, sweep: 360, turn: true },'),
    ("return Math.abs(i.sweep) >= TAU ? [shape(ring(c, i.r))] : [shape(closed([c, ...arc(c, i.r, i.r, i.start, i.sweep)]))]", "return Math.abs(i.sweep) >= 360 ? [shape(ring(c, i.r))] : [shape(closed([c, ...arc(c, i.r, i.r, turn(i.start), turn(i.sweep))]))]"),
    ("return [shape(open(arc(c, i.r, i.r, i.start, i.sweep)))]", "return [shape(open(arc(c, i.r, i.r, turn(i.start), turn(i.sweep))))]"),
    ("return rotate(source(), i.angle)\n", "return rotate(source(), turn(i.angle))\n"),
    ("Math.tan(i.ax) * y, y + Math.tan(i.ay) * x", "Math.tan((i.ax * Math.PI) / 180) * y, y + Math.tan((i.ay * Math.PI) / 180) * x"),
    ("const flipped = move(rotate(source(), -i.angle, [i.x, i.y]), ([x, y]) => [x, 2 * i.y - y])\n      return rotate(flipped, i.angle, [i.x, i.y])", "const flipped = move(rotate(source(), -turn(i.angle), [i.x, i.y]), ([x, y]) => [x, 2 * i.y - y])\n      return rotate(flipped, turn(i.angle), [i.x, i.y])"),
    ("const steps = Math.abs(i.sweep) >= TAU - 1e-9 ? i.count : Math.max(i.count - 1, 1)", "const steps = Math.abs(i.sweep) >= 360 - 1e-7 ? i.count : Math.max(i.count - 1, 1)"),
    ("const angle = (i.sweep * k) / steps", "const angle = (turn(i.sweep) * k) / steps"),
    ("return Math.atan2(...(sampleAt(shapes, length(shapes) * i.t).tangent.toReversed() as [number, number]))", "return (-Math.atan2(...(sampleAt(shapes, length(shapes) * i.t).tangent.toReversed() as [number, number])) * 180) / Math.PI"),
])

print("changed:", sorted(set(changed)))
print("anchors not found:", absent)
