from pathlib import Path
import json
import re
import subprocess
import tempfile

root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d")
operations = next(path for path in root.rglob("🦀️.rs") if path.parent.name == "📏️linear" and path.parent.parent.name == "🧮️operations")
source = operations.read_text()
fixture = json.loads(next(root.rglob("linear-target-translate.json")).read_text())

def function(name):
    start = re.search(r"(?m)^(?:pub )?fn " + name + r"[<(]", source).start()
    end = source.index("\n}", start) + 2
    return source[start:end]

def point(value):
    return "[" + ",".join(str(float(number)) for number in value) + "]"

def plan(data):
    curve = ",".join(map(point, data["curve"]))
    pins = ",".join("None" if row["pin"] is None else f"Some({float(row['pin'])})" for row in data["elements"])
    return f"plan(vec![{curve}], {float(data['gap'])}, [{pins}])"

cases = []
for case in fixture["cases"]:
    if case.get("cancel"):
        continue
    key = "linear:target" if case["kind"] == "target" else f"linear:vertex:{case['vertex']}"
    expected = "None" if case["expected"] is None else f"Some(vec![{','.join(map(point, case['expected']))}])"
    cases.append(
        f'test_case({json.dumps(case["name"])}, &original, {plan(case["current"])}, '
        f'"{key}", {point(case["from"])}, {point(case["to"])}, {expected});'
    )

driver = r'''
use std::collections::{BTreeMap,BTreeSet};

#[derive(Clone, Debug, PartialEq)]
struct Element { part_id: String, copy: u32, pinned_distance: Option<f64> }
type Nest2dLinearElement = Element;
#[derive(Clone, Debug, PartialEq)]
struct Nest2dLinearSnapshot { curve: Vec<[f64; 2]>, gap: f64, elements: Vec<Element> }
struct Rules { linear: Option<Nest2dLinearSnapshot> }
struct Nest2dSnapshot { rules: Rules }

fn validate_linear(plan: &Nest2dLinearSnapshot) -> Result<(), ()> {
    plan.curve.iter().flatten().all(|coordinate| coordinate.is_finite())
        .then_some(()).ok_or(())
}
fn linear_key(_: &str) -> Option<(&str, u32)> { None }

mod semio_framework_pack_json {
    use super::LinearDragOrigin;
    std::thread_local! { static CAPTURE: std::cell::RefCell<Option<LinearDragOrigin>> = const { std::cell::RefCell::new(None) }; }
    pub enum JsonMemberPolicy { Reject }
    pub fn from_json_str(encoded: &str, _: JsonMemberPolicy) -> Result<LinearDragOrigin, ()> {
        if encoded != "captured" { return Err(()); }
        CAPTURE.with_borrow(Clone::clone).ok_or(())
    }
    pub fn to_json_string(original: &LinearDragOrigin) -> String {
        CAPTURE.with_borrow_mut(|slot| *slot = Some(original.clone()));
        "captured".into()
    }
}

SOURCE

fn plan(curve: Vec<[f64; 2]>, gap: f64, pins: [Option<f64>; 2]) -> Nest2dLinearSnapshot {
    let elements = pins.into_iter().enumerate().map(|(copy, pinned_distance)| Element {
        part_id: "beam".into(), copy: copy as u32, pinned_distance,
    }).collect();
    Nest2dLinearSnapshot { curve, gap, elements }
}

fn test_case(name: &str, original: &Nest2dLinearSnapshot, current: Nest2dLinearSnapshot, key: &str, from: [f64; 2], to: [f64; 2], expected: Option<Vec<[f64; 2]>>) {
    let original_doc = Nest2dSnapshot { rules: Rules { linear: Some(original.clone()) } };
    let doc = Nest2dSnapshot { rules: Rules { linear: Some(current.clone()) } };
    let keys = [key.into()];
    let base = linear_base(&original_doc, &keys);
    let actual = linear_drag_base(&doc, &keys, &base)
        .and_then(|base| linear_drag(base, &keys, &[], from, to));
    assert_eq!(actual.as_ref().map(|plan| plan.curve.len()), expected.as_ref().map(Vec::len), "{name}");
    if let Some(result) = actual {
        for ([x, y], [want_x, want_y]) in result.curve.iter().zip(expected.unwrap()) {
            assert!((x - want_x).abs() < 1e-10 && (y - want_y).abs() < 1e-10, "{name}");
        }
        assert_eq!(result.gap, current.gap, "{name}");
        assert_eq!(result.elements, current.elements, "{name}");
    }
}

fn main() {
    let original = ORIGINAL;
    CASES
    let target = ["linear:target".into()];
    assert!(linear_drag(&original, &target, &[-1.0, 3.0], [0., 0.], [1., 1.]).is_none());
    assert!(linear_drag(&original, &target, &[], [0., 0.], [f64::INFINITY, 1.]).is_none());
    assert!(linear_drag(&original, &["linear:target".into(), "linear:copy:beam#0".into()], &[], [0., 0.], [1., 1.]).is_none());
}
'''
state = re.search(r"^enum LinearDragOrigin \{.*?^\}", source, re.M | re.S).group()
functions = ("staged_tolerance", "selected_elements", "capture_drag_origin", "linear_base", "translate_target", "linear_drag", "linear_drag_base")
driver = driver.replace("SOURCE", "#[derive(Clone)]\n" + state + "\n" + "\n".join(map(function, functions)))
driver = driver.replace("ORIGINAL", plan(fixture["original"])).replace("CASES", "\n    ".join(cases))
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as directory:
    work = Path(directory)
    source_path = work / "check.rs"
    binary = work / "check"
    source_path.write_text(driver)
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2021", str(source_path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print(f"Extracted production Curve projection and plan guard passed {len(cases)} shared cases and three invalid input cases.")
