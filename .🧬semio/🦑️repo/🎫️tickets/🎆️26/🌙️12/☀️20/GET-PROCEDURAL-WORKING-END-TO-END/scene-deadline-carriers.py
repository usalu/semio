"""🔢️ Reads the page deadline's counters when a JavaScript host hands them back as floats. All three trees, all anchors checked before anything is written: python3 -I scene-deadline-carriers.py [--check]"""
import pathlib
import sys

HOME = pathlib.Path.home()
TREES = [HOME / "Documents/semio", HOME / ".l/3f08/release27", HOME / ".l/3f08/import27"]
FLOW = "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow"
PAGES = FLOW + "/🖍️drawing/📨️scene-pages"
SUBSET = "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any"
PLAY = "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎛️flow-play-app/🦀️.rs"

HELPER = '''/// 🔢️ A page counter as a host hands it back: an exact integer, or the same whole number carried as a float, as a
/// JavaScript host does. A fractional or negative float, and one above `2^53 - 1`, is refused.
pub fn exact_counter(value: &DslValue) -> Option<u64> {
    match value {
        DslValue::Number(semio_framework_value::Number::Float(number)) => (number.fract() == 0.0 && (0.0..=9_007_199_254_740_991.0).contains(number)).then_some(*number as u64),
        value => value.as_u64(),
    }
}

'''

CARRIED = '''
/// 🔁️ The arguments as a JavaScript host hands them back when the case says so: every number a float.
fn carried(value: &semio_framework_value::DslValue, case: &serde_json::Value) -> semio_framework_value::DslValue {
    use semio_framework_value::DslValue;
    if case["carrier"] != "float" {
        return value.clone();
    }
    match value {
        DslValue::Object(rows) => DslValue::Object(rows.iter().map(|(key, value)| (key.clone(), carried(value, case))).collect()),
        value => value.as_u64().map_or_else(|| value.clone(), |number| DslValue::float(number as f64)),
    }
}
'''

COUNTER_LAW = '''
#[test]
fn a_counter_carried_as_a_float_is_read_only_when_exact() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📨️replies.json")).expect("shared replies");
    for counter in fixture["counters"].as_array().unwrap() {
        let value = semio_framework_value::DslValue::float(counter["value"].as_f64().unwrap());
        assert_eq!(exact_counter(&value), counter["exact"].as_u64(), "{counter}");
    }
    assert_eq!(exact_counter(&semio_framework_value::DslValue::uint(u64::MAX)), Some(u64::MAX));
}
'''

COUNTERS = '''  "counters": [
    { "value": 0, "exact": 0 },
    { "value": 5000, "exact": 5000 },
    { "value": 9007199254740991, "exact": 9007199254740991 },
    { "value": 9007199254740992, "exact": null },
    { "value": 1.5, "exact": null },
    { "value": -1, "exact": null }
  ],
'''


def case_row(exports):
    tail = ',\n      "exports": 1' if exports else ""
    return ('    {\n      "name": "a deadline carried back as floats is still answered",\n      "carrier": "float",\n'
            '      "steps": [\n        { "answer": 0 },\n        { "expire": 1 },\n        { "answer": 2 },\n        { "answer": 3 }\n      ],\n'
            '      "asked": [0, 1, 1, 2],\n      "state": "complete"' + tail + "\n    },\n")


def edits(tree):
    fixture = (tree / PAGES / "🧫️fixtures/📨️replies.json").read_text()
    first = '  "cases": [\n    {\n      "name": "all pages arrive",'
    case = case_row('"exports":' in fixture)
    return {
        PAGES + "/🦀️.rs": [
            ("/// 🏷️ The drawing an answered page or an expired deadline is about", HELPER + "/// 🏷️ The drawing an answered page or an expired deadline is about"),
            ("    let number = |key: &str| output.get(key).and_then(DslValue::as_u64);\n    if fault.is_none() {", "    let number = |key: &str| output.get(key).and_then(exact_counter);\n    if fault.is_none() {"),
        ],
        FLOW + "/🖍️drawing/🦀️.rs": [("pub use scene_pages::{answer_drawing_scene_read, ", "pub use scene_pages::{answer_drawing_scene_read, exact_counter, ")],
        FLOW + "/📦️packages/🦀️rust/🦀️.rs": [("pub use semio_os_flow_drawing::{\n    answer_drawing_scene_read, ", "pub use semio_os_flow_drawing::{\n    answer_drawing_scene_read, exact_counter, ")],
        SUBSET + "/🧵️preview-eval/🦀️.rs": [('unique("nodeHash").and_then(DslValue::as_u64)', 'unique("nodeHash").and_then(semio_os_flow::exact_counter)')],
        PLAY: [('original.get("nodeHash").and_then(semio_framework_value::DslValue::as_u64).ok_or_else(||Fault::from("flow-eval-resolve-node-hash-required"))', 'original.get("nodeHash").and_then(flow::exact_counter).ok_or_else(||Fault::from("flow-eval-resolve-node-hash-required"))')],
        PAGES + "/🧫️fixtures/📨️replies.json": [(first, COUNTERS + '  "cases": [\n' + case + '    {\n      "name": "all pages arrive",')],
        PAGES + "/🧫️fixtures/🧬️.json": [
            ('    "cases"\n  ],', '    "counters",\n    "cases"\n  ],'),
            ('    "cases": {\n      "type": "array",', '    "counters": {\n      "type": "array",\n      "minItems": 1,\n      "items": {\n        "type": "object",\n        "required": ["value", "exact"],\n        "additionalProperties": false,\n        "properties": {\n          "value": { "type": "number" },\n          "exact": { "type": ["integer", "null"], "minimum": 0 }\n        }\n      }\n    },\n    "cases": {\n      "type": "array",'),
            ('          "name": {\n            "type": "string",\n            "minLength": 1\n          },\n', '          "name": {\n            "type": "string",\n            "minLength": 1\n          },\n          "carrier": {\n            "const": "float"\n          },\n'),
        ],
        PAGES + "/🧪️tests/🦀️.rs": [
            ('(page_of(from), overdue.get("output").cloned().expect("overdue request"))', '(page_of(from), carried(overdue.get("output").expect("overdue request"), case))'),
            ("\n#[test]\nfn a_page_that_continues_nothing_is_dropped", CARRIED + COUNTER_LAW + "\n#[test]\nfn a_page_that_continues_nothing_is_dropped"),
        ],
        SUBSET + "/🧵️preview-eval/🧪️tests/📨️scene-replies/🦀️.rs": [
            ("(page, reply, args.clone())", "(page, reply, carried(args, case))"),
            ("\n#[test]\nfn every_reply_case_ends_without_a_drawing_left_reading", CARRIED + "\n#[test]\nfn every_reply_case_ends_without_a_drawing_left_reading"),
        ],
        PAGES + "/🧪️tests/📨️replies/🟦️.test.ts": [
            ('test("the shared cases follow their schema"', 'test("a counter carried as a float is exact only as a whole number from 0 to 2^53 - 1", () => {\n  const whole = new Ajv2020({ strict: false }).compile({ type: "integer", minimum: 0, maximum: Number.MAX_SAFE_INTEGER });\n  const { counters } = fixture as unknown as { counters: { value: number; exact: number | null }[] };\n  for (const { value, exact } of counters) expect(whole(value) ? value : null).toBe(exact);\n});\n\ntest("the shared cases follow their schema"'),
        ],
    }


def main():
    writes, faults = [], []
    for tree in TREES:
        for name, pairs in edits(tree).items():
            path = tree / name
            text = path.read_text()
            for old, new in pairs:
                if new in text:
                    continue
                if text.count(old) != 1:
                    faults.append(f"{path}: anchor found {text.count(old)} times: {old[:90]!r}")
                    continue
                text = text.replace(old, new)
            if text != path.read_text():
                writes.append((path, text))
    if faults:
        sys.exit("\n".join(faults))
    if "--check" not in sys.argv:
        for path, text in writes:
            path.write_text(text)
    print(f"{len(writes)} files {'would change' if '--check' in sys.argv else 'changed'}")


main()
