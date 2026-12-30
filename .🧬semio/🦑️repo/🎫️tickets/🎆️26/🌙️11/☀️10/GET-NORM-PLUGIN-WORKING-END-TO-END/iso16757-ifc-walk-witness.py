"""🧭️ Compiles the production IFC exporter and its streamed walk against stubs and compares both, for the shared cases and for generated catalogues. Usage: python <script> <rustc> <folder for the build>."""
import json
from pathlib import Path
import re
import subprocess
import sys

root = next(parent for parent in Path(__file__).resolve().parents if (parent / "CLAUDE.md").exists())
output = Path(sys.argv[2])
output.mkdir(parents=True, exist_ok=True)
norm = next((root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757").glob("🏅*/🔖*/🪆*/✳*"))
ifc = norm / "🧬️schema/💡️inferences/⚖️checks/🧰️check-builders/🧩️parts/🏛️ifc"
part21 = root / "✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/📐️part21"
hashes = root / "🧰️framework/🔨️modules/🔏️hash/🦀️.rs"
quoted = lambda value: json.dumps(value, ensure_ascii=False)
header_source = (part21 / "📄️document-model/🦀️.rs").read_text()
decimal_source = (part21 / "🔢️values/🦀️.rs").read_text()
decimal = "#[derive(Clone, Debug, PartialEq, Eq)]\n" + decimal_source[decimal_source.index("pub struct Part21Decimal"):decimal_source.index("/// 🔤️ A single typed value")].replace('    #[value(default, skip_serializing_if = "Option::is_none")]\n', "")
begin = header_source.index("pub struct Part21Header")
header = "#[derive(Clone)]\n" + header_source[begin:header_source.index("impl Default for Part21Header", begin)].replace("pub(super)", "pub(crate)")

tests = (ifc / "🧪️tests/🧭️walk.rs").read_text()
tests = re.sub(r"    let cases: serde_json::Value = .*\n", "", tests)
for old, new in [
    ("for case in cases.as_array().unwrap() {", "for (id, edits, outcome) in crate::CASES {"),
    ('for name in case["edits"].as_array().unwrap() { edit(&mut catalogue, name.as_str().unwrap()); }', "for name in *edits { edit(&mut catalogue, name); }"),
    ('case["outcome"] == "export"', '*outcome == "export"'),
]:
    assert tests.count(old) == 1, old
    tests = tests.replace(old, new)
tests = tests.replace('case["id"]', "id")
laws = []


def exposed(source: str, module: str) -> str:
    """🔓️ Turns the tests of one module copy into functions the probe calls, so that no other included file switches its tests on."""
    names = re.findall(r"#\[test\]\s*fn (\w+)", source)
    laws.extend(f"{module}::tests::{name}" for name in names)
    return re.sub(r"#\[test\]\s*fn ", "pub fn ", source).replace("#[cfg(test)]\n", "").replace("\nmod tests", "\npub mod tests")


(output / "walk_tests.rs").write_text(exposed(tests, "walk"))
walk = (ifc / "🧭️walk.rs").read_text()
assert walk.count('#[path = "🧪️tests/🧭️walk.rs"]') == 1
(output / "walk.rs").write_text(exposed(walk, "walk").replace('#[path = "🧪️tests/🧭️walk.rs"]', f'#[path = {quoted(str(output / "walk_tests.rs"))}]'))
(output / "🧭️walk.rs").write_text(walk)
library = (ifc / "🦀️.rs").read_text()
library = library[:library.index("#[cfg(test)]\nmod tests {")]
for name in ["📋️properties.rs", "📜️stream.rs", "🚫️refusals.rs"]:
    source = (ifc / name).read_text()
    if name.startswith("📋"):
        source = source[:source.index("#[cfg(test)]")]
    (output / name).write_text(exposed(source, "refusals") if name.startswith("🚫") else source)
library = library.replace('#[path = "🧭️walk.rs"]', '#[path = "walk.rs"]')
assert len(laws) >= 2, laws
(output / "🦀️.rs").write_text(library + "\npub fn laws() { " + " ".join(f'{law}(); println!("ok {law}");' for law in laws) + " }\n")
cases = json.loads((ifc / "walk-cases.json").read_text())
rows = ",\n".join(f"({quoted(case['id'])}, &{json.dumps(case['edits'])}, {quoted(case['outcome'])})" for case in cases)

probe = output / "walk-probe.rs"
probe.write_text(r'''
extern crate self as semio_framework_hash;
extern crate self as semio_s_artifact_norm_iso16757_model;
extern crate self as semio_s_artifact_stdio_contract_part21;
#[derive(Clone, Debug, PartialEq)]
pub enum CatalogueValue {
    Boolean { value: bool }, Integer { value: i64 }, Decimal { value: f64 }, Text { value: String }, Identifier { value: String }, Enumeration { value: String },
    Controlled { value: String, list_id: String }, Quantity { value: f64, unit: CatalogueUnit }, List { items: Vec<CatalogueValue> },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct DimensionSignature(i8);
impl DimensionSignature { pub const LENGTH: Self=Self(1); pub const LENGTH_2: Self=Self(2); pub const LENGTH_3: Self=Self(3); pub const MASS: Self=Self(4); pub const TIME: Self=Self(5); pub const PRESSURE: Self=Self(6); pub const TEMPERATURE: Self=Self(7); }
#[derive(Clone, Debug, PartialEq)] pub struct CatalogueUnit { pub symbol: String, pub dimension: DimensionSignature, pub si_factor: f64 }
#[derive(Clone, Default)] pub struct Shared(pub Vec<(String, CatalogueValue)>);
impl Shared {
    pub fn get_index(&self, n: usize) -> Option<(&String, &CatalogueValue)> { self.0.get(n).map(|(k, v)| (k, v)) }
    pub fn len(&self) -> usize { self.0.len() }
    pub fn cold_insert(&mut self, key: String, value: CatalogueValue) { match self.0.iter_mut().find(|(known, _)| *known == key) { Some(row) => row.1 = value, None => self.0.push((key, value)) } }
}
#[derive(Clone)] pub struct PropertyValue { pub definition_id: String, pub value: CatalogueValue, pub function_id: Option<String> }
pub mod part_1 {
    use super::{CatalogueUnit, PropertyValue, Shared};
    #[derive(Clone)] pub struct Id(pub String);
    #[derive(Clone)] pub struct DisplayName { pub text: String }
    #[derive(Clone)] pub struct Names { pub preferred: DisplayName }
    #[derive(Clone)] pub struct Metadata { pub names: Names }
    #[derive(Clone)] pub struct Class { pub id: String, pub names: Names }
    #[derive(Clone)] pub struct ProductSeries { pub id: String, pub class_id: String, pub shared_property_values: Shared }
    #[derive(Clone)] pub struct PropertyDefinition { pub id: String, pub names: Names, pub unit: Option<CatalogueUnit>, pub dictionary_property_id: Option<String> }
    #[derive(Clone)] pub struct Product { pub id: String, pub series_id: String, pub names: Names, pub static_properties: Vec<PropertyValue> }
    #[derive(Clone)] pub struct Dictionary { pub id: String, pub version: String }
    #[derive(Clone)] pub struct Manufacturer { pub id: String, pub names: Names }
    #[derive(Clone)] pub struct DescriptiveObject { pub id: String, pub uri: String, pub media_type: String, pub language: Option<String>, pub checksum: Option<String> }
    #[derive(Clone)] pub struct Catalogue {
        pub descriptive_objects: Vec<DescriptiveObject>, pub dictionary: Dictionary, pub manufacturer: Manufacturer, pub id: Id, pub metadata: Metadata,
        pub product_classes: Vec<Class>, pub product_series: Vec<ProductSeries>, pub products: Vec<Product>, pub property_definitions: Vec<PropertyDefinition>,
    }
}
use part_1::*;
fn names(text: &str) -> Names { Names { preferred: DisplayName { text: text.into() } } }
pub struct Iso16757Snapshot { pub catalogue: Catalogue }
impl Iso16757Snapshot {
    pub fn reference_fixture() -> Self {
        let class = |id: &str| Class { id: id.into(), names: names(id) };
        let series = |id: &str, class: &str| ProductSeries { id: id.into(), class_id: class.into(), shared_property_values: Default::default() };
        let product = |id: &str, series: &str| Product { id: id.into(), series_id: series.into(), names: names(id), static_properties: vec![] };
        Self { catalogue: Catalogue {
            descriptive_objects: vec![], dictionary: Dictionary { id: "dictionary".into(), version: "1".into() }, manufacturer: Manufacturer { id: "maker".into(), names: names("Maker") },
            id: Id("catalogue".into()), metadata: Metadata { names: names("Catalogue") },
            product_classes: vec![class("valve"), class("pump"), class("empty")], product_series: vec![series("s-valve", "valve"), series("s-pump", "pump")],
            products: vec![product("p-valve", "s-valve"), product("p-pump", "s-pump")],
            property_definitions: vec![PropertyDefinition { id: "dn".into(), names: names("Nominal size"), unit: None, dictionary_property_id: None }],
        } }
    }
}
#[derive(Clone)]
pub enum Part21Value { Str(String), Binary(String), Enum(String), Int(i64), Real(Part21Decimal), List(Vec<Self>), Typed { name: String, items: Vec<Self> }, Unset, Derived, Ref(u64) }
pub struct Part21Instance { pub id: u64, pub entities: Vec<(String, Vec<Part21Value>)> }
pub struct Part21Document { pub header: Part21Header, pub instances: Vec<Part21Instance> }
use std::fmt::{self, Write as _};
''' + decimal + header + r'''
pub struct Part21Builder { pub instances: Vec<Part21Instance>, next_id: u64 }
impl Part21Builder {
    pub fn new() -> Self { Self { instances: Vec::new(), next_id: 1 } }
    pub fn alloc(&mut self, name: &str, args: Vec<Part21Value>) -> u64 {
        let id = self.next_id; self.next_id += 1;
        self.instances.push(Part21Instance { id, entities: vec![(name.into(), args)] }); id
    }
    pub fn build(self, header: Part21Header) -> Part21Document { Part21Document { header, instances: self.instances } }
}
''' + f'#[path={quoted(str(part21 / "✍️writer/🦀️.rs"))}] mod writer;\npub use writer::*;\n'
    + f'#[path={quoted(str(hashes))}] mod hashes;\npub use hashes::Sha256;\n'
    + f'#[path={quoted(str(output / "🦀️.rs"))}] mod library;\n'
    + "pub mod part_libraries { pub mod part_5 { pub use crate::library::export_ifc_step; } }\n"
    + f"pub const CASES: &[(&str, &[&str], &str)] = &[{rows}];\nfn main() {{ library::laws() }}\n")
derive = output / "derive.rs"
derive.write_text("extern crate proc_macro; use proc_macro::TokenStream; #[proc_macro_derive(RetireOwned)] pub fn retire(_:TokenStream)->TokenStream { TokenStream::new() }\n")
macro = output / ("libsemio_derive." + ("dylib" if sys.platform == "darwin" else "dll" if sys.platform == "win32" else "so"))
subprocess.run([sys.argv[1], "--crate-type=proc-macro", str(derive), "-o", str(macro)], check=True, cwd=output)
binary = output / "walk-probe"
subprocess.run([sys.argv[1], "-Awarnings", "--extern", "semio_framework_value=" + str(macro), "--edition", "2024", str(probe), "-o", str(binary)], check=True, cwd=output)
subprocess.run([str(binary)], check=True, cwd=output)
