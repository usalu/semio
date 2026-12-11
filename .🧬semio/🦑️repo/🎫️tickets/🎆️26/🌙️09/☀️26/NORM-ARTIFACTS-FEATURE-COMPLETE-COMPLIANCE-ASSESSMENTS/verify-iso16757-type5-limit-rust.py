import pathlib
import shutil
import subprocess
import sys

ticket = pathlib.Path(__file__).resolve().parent
root = next(p.parent for p in ticket.parents if p.name == '.🧬semio')
base = next(root.glob('✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any'))
geometry = (base / '🧬️schema/📸️snapshot/📐️part-2-geometry/🦀️.rs').read_text()
report = base / '🧬️schema/💡️inferences/⚖️checks/🔄️part5/🔢️type5-limit/🦀️.rs'
fixture = report.parent / 'cases.tsv'
extract = geometry[geometry.index('/// 🚧️ A geometry occurrence count'):geometry.index('#[cfg(test)]\nmod occurrence_tests')]
generated = ticket / '🗑️generated' / 'iso-type5-limit'
generated.mkdir(parents=True, exist_ok=True)
harness = generated / 'harness.rs'
source = r'''extern crate self as semio_s_artifact_norm_iso16757_checks_common;
extern crate self as semio_s_artifact_norm_iso16757_model;
extern crate self as semio_s_plugin_norm_compliance;
use std::collections::BTreeMap;
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum CheckStatus { Pass, Fail, UnverifiedBasis }
pub type LocalizedCopy = (String, String);
#[derive(Default)] pub struct CheckReport(pub Vec<CheckStatus>);
impl CheckReport { pub fn push(&mut self, value: CheckStatus) { self.0.push(value); } }
pub fn copy(en: impl Into<String>, de: impl Into<String>) -> LocalizedCopy { (en.into(), de.into()) }
pub fn q_dim(_: f64) {}
pub fn subject(_: impl Into<String>, _: impl Into<String>, _: impl Into<String>, _: impl Into<String>) {}
pub fn assess(_: String, _: &str, _: &str, _: (), _: LocalizedCopy, _: LocalizedCopy, status: CheckStatus, _: (), _: (), _: Vec<()>) -> CheckStatus { status }
pub mod part_1 {
    pub struct Type5Evidence { pub geometry_id: String }
    pub struct Variant { pub id: String, pub type5: Option<Type5Evidence> }
    pub struct Product { pub id: String, pub type5: Option<Type5Evidence>, pub variants: Vec<Variant> }
    pub struct Catalogue { pub products: Vec<Product> }
}
pub struct Iso16757Snapshot { pub catalogue: part_1::Catalogue, pub geometry: part_2::GeometryCatalogue }
pub mod part_2 {
    use super::BTreeMap;
    #[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum BooleanOperator { Union, Intersection, Difference }
    #[derive(Clone)] pub enum GeometryNode {
        Primitive { kind: String, parameters: BTreeMap<String, f64> },
        Transform { translation: [f64;3], rotation_deg: [f64;3], child: Box<GeometryNode> },
        Boolean { operator: BooleanOperator, children: Vec<GeometryNode> },
        Reference { geometry_id: String },
    }
    pub struct GeometryObject { pub shape: Option<GeometryNode>, pub parameter_bindings: BTreeMap<String, String> }
    pub struct GeometryCatalogue { pub objects: BTreeMap<String, GeometryObject> }
//EXTRACT
}
#[path = REPORT] mod production;
fn main() {
    use part_2::*;
    let rows = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let primitive = |kind: &str, valid: bool| GeometryNode::Primitive { kind: kind.into(), parameters: [("width".into(), if valid {1.0} else {-1.0}), ("height".into(), 1.0), ("depth".into(), 1.0)].into_iter().collect() };
    for row in rows.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let shape = match fields[1] {
            "box" | "binding" => primitive("box", true),
            "invalid" => primitive("box", false),
            "unknown" => primitive("custom", true),
            "union3" | "union4" => GeometryNode::Boolean { operator: BooleanOperator::Union, children: (0..if fields[1] == "union3" { 3 } else { 4 }).map(|_| primitive("box", true)).collect() },
            "difference" => GeometryNode::Boolean { operator: BooleanOperator::Difference, children: vec![primitive("box", true), primitive("box", true)] },
            "empty" => GeometryNode::Boolean { operator: BooleanOperator::Union, children: vec![] }, _ => panic!(),
        };
        let bindings = if fields[1] == "binding" { [("width".into(), "x".into())].into_iter().collect() } else { BTreeMap::new() };
        let geometry = GeometryCatalogue { objects: [("shape".into(), GeometryObject { shape: Some(shape), parameter_bindings: bindings })].into_iter().collect() };
        let count = count_type5_elements(&geometry, "shape", 100, |_| true);
        assert_eq!(count.ok(), fields[2].parse::<usize>().ok(), "{}", fields[0]);
        let ev = || Some(part_1::Type5Evidence { geometry_id: "shape".into() });
        let doc = Iso16757Snapshot { geometry, catalogue: part_1::Catalogue { products: vec![part_1::Product { id: "product".into(), type5: ev(), variants: vec![part_1::Variant { id: "variant".into(), type5: ev() }] }] } };
        let mut report = CheckReport::default(); production::check_type5_limit(&doc, &mut report);
        let expected = match fields[3] { "Pass" => CheckStatus::Pass, "Fail" => CheckStatus::Fail, _ => CheckStatus::UnverifiedBasis };
        assert_eq!(report.0, vec![expected, expected], "{}", fields[0]);
    }
    let mut objects = BTreeMap::new();
    let leaf = GeometryObject { shape: Some(primitive("box", true)), parameter_bindings: BTreeMap::new() };
    objects.insert("leaf".into(), leaf);
    let reference = || GeometryNode::Reference { geometry_id: "leaf".into() };
    objects.insert("root".into(), GeometryObject { shape: Some(GeometryNode::Boolean { operator: BooleanOperator::Union, children: vec![reference(), reference(), reference()] }), parameter_bindings: BTreeMap::new() });
    let mut geometry = GeometryCatalogue { objects };
    assert_eq!(count_type5_elements(&geometry, "root", 10, |_| true), Ok(3));
    assert_eq!(count_type5_elements(&geometry, "root", 2, |_| true), Err(Type5CountError::Traversal(OccurrenceCountError::WorkLimit)));
    assert_eq!(count_type5_elements(&geometry, "root", 10, |_| false), Err(Type5CountError::Traversal(OccurrenceCountError::Cancelled)));
    geometry.objects.get_mut("leaf").unwrap().shape = Some(GeometryNode::Reference { geometry_id: "root".into() });
    assert_eq!(count_type5_elements(&geometry, "root", 10, |_| true), Err(Type5CountError::Traversal(OccurrenceCountError::CyclicReference("root".into()))));
    println!("Production traversal and report matched eight fixture cases for product and variant; references, work limit, cancellation and cycle passed.");
}
'''
source = source.replace('//EXTRACT', extract).replace('REPORT', '"' + str(report) + '"')
harness.write_text(source)
try:
    subprocess.run([sys.argv[1] if len(sys.argv) > 1 else 'rustc', '--edition=2021', str(harness), '-o', str(generated / 'harness')], check=True)
    subprocess.run([str(generated / 'harness'), str(fixture)], check=True)
finally:
    shutil.rmtree(generated)
