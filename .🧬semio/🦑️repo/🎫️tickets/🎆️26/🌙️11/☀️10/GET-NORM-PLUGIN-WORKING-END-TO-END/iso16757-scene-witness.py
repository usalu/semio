"""🎬️ Compiles the ISO 16757 layout, object, diagram and summary sources of the scene with rustc against hand stubs of the shared scene crate, then draws hostile documents and evaluates the volume cases. Needs the output of iso16757-checks-witness.py. It does not replace the cargo tests."""
import copy, json, re, subprocess, sys
from pathlib import Path
rustc, output = sys.argv[1], Path(sys.argv[2])
root = next(p for p in Path(__file__).resolve().parents if (p / "CLAUDE.md").exists())
subset = next((root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757").glob("🏅*/🔖*/🪆*/✳*"))
scene, work = subset / "🎬️scene", output / "scene"
work.mkdir(exist_ok=True)


def block(source, start):
    begin = source.index(start); depth, at = 0, source.index("{", begin)
    while True:
        depth += {"{": 1, "}": -1}.get(source[at], 0); at += 1
        if depth == 0: return source[begin:at]


kit, root_source = (scene / "🧰️kit/🦀️.rs").read_text(), (scene / "🦀️.rs").read_text()
for name, folder in (("layout", "📍️layout"), ("objects", "🧊️objects"), ("diagrams", "📈️diagrams"), ("words", "🗣️words"), ("notes", "🚧️notes")):
    (work / f"{name}.rs").write_text(re.sub(r"#\[cfg\(test\)\]\s*(?:#\[path[^\]]*\]\s*)?mod \w+;", "", (scene / folder / "🦀️.rs").read_text()))
stubs = '''
pub mod scene {
    pub use norm::{CheckStatus, LocalizedCopy};
    #[derive(Clone, Debug, PartialEq)] pub struct Vec3 { pub x: f64, pub y: f64, pub z: f64 }
    impl Vec3 { pub const X: Vec3 = Vec3 { x: 1.0, y: 0.0, z: 0.0 }; pub const Y: Vec3 = Vec3 { x: 0.0, y: 1.0, z: 0.0 }; pub const Z: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 1.0 }; }
    #[derive(Clone, Debug, PartialEq)] pub struct Vec2 { pub x: f64, pub y: f64 } impl Vec2 { pub fn new(x: f64, y: f64) -> Self { Self { x, y } } }
    #[derive(Clone, Copy)] pub enum EntityKind { Solid, Fastener } #[derive(Clone, Copy)] pub enum MaterialRole { Neutral, Support, Steel, Glass }
    #[derive(Clone)] pub struct EntityRef { pub id: String } impl EntityRef { pub fn new(_: EntityKind, id: impl Into<String>, _: String) -> Self { Self { id: id.into() } } }
    pub struct Triangle { pub a: u32, pub b: u32, pub c: u32 } pub enum SolidShape { Mesh { vertices: Vec<Vec3>, triangles: Vec<Triangle> } } pub struct SolidGeometry { pub shape: SolidShape } pub enum Geometry { Solid(SolidGeometry) }
    pub struct SceneEntity { pub entity: EntityRef } pub struct StructuralScene { pub entities: Vec<SceneEntity>, pub description: LocalizedCopy } #[derive(Clone)] pub struct Violation { pub path: String, pub rule: String }
    pub trait Validate { fn validate(&self) -> Result<(), Vec<Violation>>; } impl Validate for StructuralScene { fn validate(&self) -> Result<(), Vec<Violation>> { let mut seen = std::collections::BTreeSet::new(); if self.entities.iter().all(|e| seen.insert(e.entity.id.clone())) { Ok(()) } else { Err(vec![Violation { path: "$.entities".into(), rule: "unique-entity-ids".into() }]) } } }
    pub struct Binding; pub enum Tone { Info, Neutral } pub enum Dash { Solid, Dashed } pub enum AxisScale { Linear } pub enum QuantityKind { Length } pub enum MarkerShape { Diamond } pub struct Style; pub struct Axis(pub (f64, f64)); pub struct Column;
    pub enum Series { Polyline { id: String, label: LocalizedCopy, points: Vec<Vec2>, style: Style } }
    pub struct Marker { pub id: String, pub at: Vec2, pub shape: MarkerShape, pub tone: Tone, pub label: LocalizedCopy, pub utilisation: Option<f64>, pub bound_check: Option<String>, pub binding: Option<Binding> }
    pub struct DataTable { pub columns: Vec<Column> }
    pub struct Diagram2d { pub id: String, pub title: LocalizedCopy, pub description: LocalizedCopy, pub axes: Vec<Axis>, pub series: Vec<Series>, pub markers: Vec<Marker>, pub annotations: Vec<()>, pub focus: Option<EntityRef>, pub legend: bool, pub table_twin: DataTable }
    pub mod projection_kit {
        use super::*;
        #[derive(Clone)] pub struct Placement { pub entity_id: String, pub origin: Vec3, pub yaw: f64 }
        pub fn loc(en: &str, de: &str) -> LocalizedCopy { LocalizedCopy::new(en, de) }
        pub fn v3(x: f64, y: f64, z: f64) -> Vec3 { Vec3 { x, y, z } }
        pub fn base_id(id: &str) -> &str { id.split(':').next().unwrap_or(id) }
        pub fn binding_of_subjects(_: &norm::CheckReport, _: &[&str]) -> Option<Binding> { None }
        pub mod diagram_parts { use super::super::*;
            pub fn axis(_: &str, _: &str, _: QuantityKind, _: &str, _: AxisScale, range: Option<(f64, f64)>) -> Axis { Axis(range.unwrap()) }
            pub fn checked_marker_id(id: &str, _: &Option<String>) -> String { id.into() } pub fn column(_: &str, _: &str, _: &str, _: Vec<f64>) -> Column { Column } pub fn stroke(_: Tone, _: f64, _: Dash) -> Style { Style }
        }
    }
}
pub mod norm_view { pub use norm::*; pub fn governing_check<'a>(mut rows: impl Iterator<Item = &'a CheckResult>) -> Option<&'a CheckResult> { rows.next() } }
'''
consts = "\n".join(re.findall(r"(?m)^pub\(crate\) const (?:LAYER_\w+|\w+_TAG): &str = .*$", kit))
kit_stub = '''mod kit {
    use super::layout::Pose; use super::model::part_2::solid::{Primitive, Shape}; use super::scene::*; pub(crate) use super::scene::projection_kit::{self, base_id, loc, v3, binding_of_subjects as binding}; use super::*;
''' + consts + block(kit, "#[derive(Default)]\npub(crate) struct MeshBuilder {") + "\n" + block(kit, "impl MeshBuilder {") + "\n" + block(kit, "pub(crate) fn object_ref(") + '''
    pub(crate) struct Spec { pub id: String, pub geometry: Geometry, pub binding: Option<Binding>, pub detail: LocalizedCopy, pub opacity: f64 }
    impl Spec { pub(crate) fn new(_: EntityKind, id: impl Into<String>, _: String, geometry: Geometry, _: MaterialRole, _: &'static str, name: LocalizedCopy) -> Self { Self { id: id.into(), geometry, binding: None, detail: name, opacity: 1.0 } } }
    #[derive(Default)] pub(crate) struct Out { pub only: Option<String>, pub ids: Vec<String>, pub finite: bool, pub points: usize }
    impl Out { pub(crate) fn wants(&self, id: &str) -> bool { self.only.as_deref().is_none_or(|only| base_id(id) == only) } pub(crate) fn push(&mut self, spec: Spec, points: &[Vec3]) { if self.wants(&spec.id) { self.finite &= points.iter().all(|p| p.x.is_finite() && p.y.is_finite() && p.z.is_finite()); self.points += points.len(); self.ids.push(spec.id); } } }
}
'''
cases = (subset / "🧪️tests/🧫️fixtures/🔮️cross-checks/🦀️.rs").read_text()
main = f'''
extern crate semio_s_artifact_norm_iso16757_model as model; extern crate semio_s_plugin_norm_compliance as norm_crate;
{stubs.replace("use norm::", "use norm_crate::").replace("&norm::", "&norm_crate::").replace("pub mod norm_view", "pub mod norm")}
#[path = "layout.rs"] pub mod layout; #[path = "objects.rs"] mod objects; #[path = "diagrams.rs"] pub mod diagrams; #[path = "words.rs"] pub mod words; #[path = "notes.rs"] mod notes;
{kit_stub}
use layout::{{Layout, Placement}}; use norm::CheckReport; use model::Iso16757Snapshot; use norm_crate::LocalizedCopy; use kit::Out;
#[derive(Clone, Copy)] pub struct SceneInput<'a> {{ pub document: &'a Iso16757Snapshot, pub report: &'a CheckReport, pub placements: &'a [Placement] }}
{block(root_source, "fn summary(").replace("projection_kit::worst_percent(input.report)", '"0 %"')}
mod volumes {{ use model::part_2::{{BooleanOperator, GeometryNode}}; use model::IdMap; {re.sub(r"(?m)^//!.*$", "", cases)} }}
fn told(text: &LocalizedCopy, place: &str, en: &str, de: &str) -> bool {{ text.en.contains(&format!("{{place}}: {{en}}")) && text.de.contains(&format!("{{place}}: {{de}}")) }}
fn noted(path: &str) {{
    use semio_framework_value::{{Json, Read}};
    let get = |row: &Json, name: &str| -> Json {{ let Json::Map(rows) = row else {{ panic!("map") }}; rows.iter().find(|(key, _)| key == name).map(|(_, value)| value.clone()).unwrap_or(Json::Null) }};
    let Json::List(cases) = Json::parse(&std::fs::read_to_string(path).unwrap()) else {{ panic!("list") }};
    let mut wrong = 0; let report = CheckReport::default();
    for case in &cases {{
        let text = |name: &str| String::read(&get(case, name)); let document = Iso16757Snapshot::read(&get(case, "document"));
        let input = SceneInput {{ document: &document, report: &report, placements: &[] }};
        let layout = Layout::of(&document, &[]); let mut out = Out {{ finite: true, ..Default::default() }}; objects::project(&input, &layout, &mut out);
        let entities = out.ids.iter().map(|id| scene::SceneEntity {{ entity: scene::EntityRef {{ id: id.clone() }} }}).collect();
        let mut shown = scene::StructuralScene {{ entities, description: summary(&input) }}; let mut ok = true;
        if matches!(get(case, "rule"), Json::Null) {{
            let symbolic = !matches!(get(case, "symbolic"), Json::Null);
            let view = diagrams::preview(&document, &report, "geom-valve-50", symbolic).expect("preview");
            ok = told(&view.description, &text("place"), &text("en"), &text("de")) && !out.ids.iter().any(|id| id == "geom-valve-50") && out.ids.len() > 1;
        }} else {{
            let violation = scene::Violation {{ path: text("path"), rule: text("rule") }};
            shown = if text("rule") == "unique-entity-ids" {{ notes::refused(shown, &[]) }} else {{ notes::broken(shown, &[violation.clone(), violation]) }};
        }}
        ok &= told(&shown.description, &text("place"), &text("en"), &text("de")); wrong += usize::from(!ok);
        println!("note {{}} {{}}:{{}} |{{}}", if ok {{ "ok" }} else {{ "WRONG" }}, text("id"), shown.description.en.split_once('%').map_or(shown.description.en.as_str(), |(_, rest)| rest), shown.description.de.split_once('%').map_or(shown.description.de.as_str(), |(_, rest)| rest));
    }}
    let clean = scene::StructuralScene {{ entities: Vec::new(), description: LocalizedCopy::new("", "") }};
    let clean = notes::refused(clean, &[scene::Violation {{ path: "$.entities[0].contentHash".into(), rule: "matches-content".into() }}]).description;
    println!("redrawn:{{}} |{{}}", clean.en, clean.de);
    println!("{{}} notes, {{wrong}} wrong", cases.len()); assert!(wrong == 0);
}}
fn main() {{
    use semio_framework_value::{{Json, Read}};
    noted(&std::env::args().nth(1).unwrap());
    let start = std::time::Instant::now();
    for (id, node, expected) in volumes::volume_cases() {{
        let began = std::time::Instant::now(); let mut effort = model::part_2::solid::Effort::shape();
        let found = model::part_2::solid::solid_volume_within(&node, &Default::default(), &mut effort);
        let near = found.as_ref().is_ok_and(|v| (v.volume_m3 - expected).abs() <= 2e-5 * expected);
        println!("volume {{}} {{id}} {{:?}} {{:?}} {{:?}}", if near {{ "ok" }} else {{ "WRONG" }}, found, effort, began.elapsed());
    }}
    let _ = start;
    for path in std::env::args().skip(2) {{
        let Json::List(documents) = Json::parse(&std::fs::read_to_string(path).unwrap()) else {{ panic!("list") }};
        for document in &documents {{
            let document = Iso16757Snapshot::read(document); let report = CheckReport::default();
            let input = SceneInput {{ document: &document, report: &report, placements: &[] }};
            let began = std::time::Instant::now(); let layout = Layout::of(&document, &[]); let mut out = Out {{ finite: true, ..Default::default() }}; objects::project(&input, &layout, &mut out); let drawn = began.elapsed();
            let began = std::time::Instant::now(); let views = diagrams::diagrams(&document, &report, None); let flat = began.elapsed();
            let axes = views.iter().flat_map(|v| &v.axes).all(|a| a.0.0.is_finite() && a.0.1.is_finite() && a.0.0 < a.0.1);
            let notes = views.iter().filter(|v| v.description.en.contains("not drawn") || v.description.en.contains("Only the first")).count();
            println!("scene {{drawn:?}} {{}} entities {{}} points finite {{}} | {{}} views {{flat:?}} axes {{axes}} longest {{}} noted {{notes}} |{{}}", out.ids.len(), out.points, out.finite, views.len(), views.iter().map(|v| v.series.len()).max().unwrap_or(0), summary(&input).de.split('%').next_back().unwrap());
        }}
    }}
}}
'''
(work / "main.rs").write_text(main)
names = ["semio_framework_value", "semio_s_plugin_norm_compliance", "semio_s_artifact_norm_iso16757_model"]
subprocess.run([rustc, "--edition", "2024", "-Copt-level=1", "-Aunused", "-Adead_code", "-Aprivate_interfaces", "-L", str(output), *[p for n in names for p in ("--extern", f"{n}={output}/lib{n}.rlib")], str(work / "main.rs"), "-o", str(output / "scene-driver")], check=True)
table = json.loads((subset / "🧪️tests/🧫️fixtures/🚧️undrawn-shapes/🔣️.json").read_text())
base = json.loads((subset / "🧪️tests/🧫️fixtures/🧬️mutations/🚦️change-script-limits/✅apply/🔣️.before.json").read_text())
rows = []
for case in table["undrawn"] + table["refused"]:
    document = copy.deepcopy(base); held = document["geometry"]["objects"][table["object"]]
    if "rule" in case: held["spaces"] *= 2
    else: held.update(shape=case["shape"], symbolic=case["symbolic"])
    rows.append({"place": f"geometry.objects.{table['object']}", **case, "document": document})
(work / "notes.json").write_text(json.dumps(rows, ensure_ascii=False))
print("compiled the scene")
sys.exit(subprocess.run([output / "scene-driver", work / "notes.json"]).returncode)
