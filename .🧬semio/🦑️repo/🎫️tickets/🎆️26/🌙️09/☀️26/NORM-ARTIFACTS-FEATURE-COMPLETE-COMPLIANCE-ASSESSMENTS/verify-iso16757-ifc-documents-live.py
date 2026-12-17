"""🏛️ Independently verify the IFC4 projection of authored catalogue scalar properties."""
import json
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
output = ticket / "🗑️generated/ifc-document-witness"
output.mkdir(parents=True, exist_ok=True)
fixture = json.loads((ticket / "iso16757-ifc-scalar-properties.json").read_text())
r = next((root/"✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757").glob("🏅*/🔖*/🪆*/✳*"))
ifc_source = r/"🧬️schema/💡️inferences/⚖️checks/🧰️check-builders/🧩️parts/🏛️ifc"
exporter = ifc_source/"🦀️.rs"
part21 = root/"✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/📐️part21/✍️writer/🦀️.rs"
hashes = root/"🧰️framework/🔨️modules/🔏️hash/🦀️.rs"
header_source = (part21.parent.parent/"📄️document-model/🦀️.rs").read_text()
decimal_source = (part21.parent.parent/"🔢️values/🦀️.rs").read_text()
decimal = "#[derive(Clone, Debug, PartialEq, Eq)]\n" + decimal_source[decimal_source.index("pub struct Part21Decimal"):decimal_source.index("/// 🔤️ A single typed value")].replace('    #[value(default, skip_serializing_if = "Option::is_none")]\n', '')
begin = header_source.index("pub struct Part21Header")
header = "#[derive(Clone)]\n" + header_source[begin:header_source.index("impl Default for Part21Header",begin)].replace("pub(super)", "pub(crate)")

quoted = lambda value: json.dumps(value,ensure_ascii=False)
probe = output/"scalar-properties.rs"
binary = output/"scalar-properties"
step = output/"scalar-properties.ifc"
probe.write_text(r'''
extern crate self as semio_framework_hash;
extern crate self as semio_s_artifact_norm_iso16757_model;
extern crate self as semio_s_artifact_stdio_contract_part21;
#[allow(dead_code)]
pub enum CatalogueValue {
    Boolean { value: bool }, Integer { value: i64 }, Decimal { value: f64 },
    Text { value: String }, Identifier { value: String }, Enumeration { value: String },
    Controlled { value: String, list_id: String }, Quantity { value: f64, unit: CatalogueUnit },
}
#[derive(Clone,Copy,PartialEq,Eq)] pub struct DimensionSignature(i8);
impl DimensionSignature { pub const LENGTH: Self=Self(1); pub const LENGTH_2: Self=Self(2); pub const LENGTH_3: Self=Self(3); pub const MASS: Self=Self(4); pub const TIME: Self=Self(5); pub const PRESSURE: Self=Self(6); }
#[derive(Clone)] pub struct CatalogueUnit { pub dimension: DimensionSignature, pub si_factor:f64 }
pub struct Shared(pub Vec<(String,CatalogueValue)>);
impl Shared { pub fn get_index(&self,n:usize)->Option<(&String,&CatalogueValue)>{self.0.get(n).map(|(k,v)|(k,v))} pub fn reverse(&mut self){self.0.reverse()} }
pub mod part_1 {
    use super::{CatalogueValue, CatalogueUnit, Shared};
    pub struct Id(pub String);
    pub struct DisplayName { pub text: String }
    pub struct Names { pub preferred: DisplayName }
    pub struct Metadata { pub names: Names }
    pub struct Class { pub id: String, pub names: Names }
    pub struct ProductSeries { pub id: String, pub class_id: String, pub shared_property_values: Shared }
    pub struct PropertyDefinition { pub id: String, pub names: Names, pub unit: Option<CatalogueUnit>, pub dictionary_property_id: Option<String> }
    pub struct PropertyValue { pub definition_id: String, pub value: CatalogueValue, pub function_id: Option<String> }
    pub struct Product { pub id: String, pub series_id: String, pub names: Names, pub static_properties: Vec<PropertyValue> }
    pub struct Dictionary { pub id: String, pub version: String }
    pub struct Manufacturer { pub id:String, pub names:Names }
    pub struct DescriptiveObject { pub id:String, pub uri:String, pub media_type:String, pub language:Option<String>, pub checksum:Option<String> }
    pub struct Catalogue {
        pub descriptive_objects:Vec<DescriptiveObject>,
        pub dictionary: Dictionary, pub manufacturer: Manufacturer, pub id: Id, pub metadata: Metadata, pub product_classes: Vec<Class>,
        pub product_series: Vec<ProductSeries>, pub products: Vec<Product>, pub property_definitions: Vec<PropertyDefinition>,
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
        let id = self.next_id;
        self.next_id += 1;
        self.instances.push(Part21Instance { id, entities: vec![(name.into(), args)] });
        id
    }
    pub fn build(self, header: Part21Header) -> Part21Document { Part21Document { header, instances: self.instances } }
}
''' + f'#[path={quoted(str(part21))}] mod writer;\npub use writer::*;\n'
    + f'#[path={quoted(str(hashes))}] mod hashes;\npub use hashes::Sha256;\n'
    + f'#[path={quoted(str(exporter))}] mod library;\n'
    + r'''
use part_1::*;
fn names(text: &str) -> Names { Names { preferred: DisplayName { text: text.into() } } }
fn value(id: &str, value: CatalogueValue) -> PropertyValue {
    PropertyValue { definition_id: id.into(), value, function_id: None }
}
fn main() {
    use CatalogueValue::*;
    let mut doc = Catalogue {
        descriptive_objects: vec![DescriptiveObject { id: "manual-a".into(), uri: "https://example.invalid/manual.ifc".into(), media_type: "application/pdf".into(), language: None, checksum: None }, DescriptiveObject { id: "zeichnung-β".into(), uri: "https://example.invalid/zeichnen.svg".into(), media_type: "image/svg+xml".into(), language: None, checksum: None }],
        id: Id("heating-ventilation".into()),
        metadata: Metadata { names: names("Scalar catalogue") },
        manufacturer: Manufacturer { id: "manufacturer".into(), names: names("Manufacturer") },
        dictionary: Dictionary { id: DICTIONARY.into(), version: "2025.1".into() },
        product_classes: vec![Class { id: "sensors".into(), names: names(SOURCE) }],
        product_series: vec![ProductSeries {
            id: "sensor-series".into(), class_id: "sensors".into(),
            shared_property_values: Shared(vec![("enabled".into(), Boolean { value: true }), ("sensors".into(), Integer { value: SHARED })]),
        }],
        property_definitions: vec![
            PropertyDefinition { id: "sensors".into(), names: names("Count"), unit: None, dictionary_property_id: Some(GUID.into()) },
            PropertyDefinition { id: "status".into(), names: names("Status"), unit: None, dictionary_property_id: Some(INVALID_GUID.into()) },
            PropertyDefinition { id: "physical".into(), names: names("Length"), unit: Some(CatalogueUnit { dimension: DimensionSignature::LENGTH, si_factor: 0.001 }), dictionary_property_id: None },
            PropertyDefinition { id: "area".into(), names: names("Area"), unit: Some(CatalogueUnit { dimension: DimensionSignature::LENGTH_2, si_factor: 0.000001 }), dictionary_property_id: None },
            PropertyDefinition { id: "volume".into(), names: names("Volume"), unit: Some(CatalogueUnit { dimension: DimensionSignature::LENGTH_3, si_factor: 0.001 }), dictionary_property_id: None },
            PropertyDefinition { id: "mass".into(), names: names("Mass"), unit: Some(CatalogueUnit { dimension: DimensionSignature::MASS, si_factor: 0.001 }), dictionary_property_id: None },
            PropertyDefinition { id: "duration".into(), names: names("Duration"), unit: Some(CatalogueUnit { dimension: DimensionSignature::TIME, si_factor: 60.0 }), dictionary_property_id: None },
            PropertyDefinition { id: "pressure".into(), names: names("Pressure"), unit: Some(CatalogueUnit { dimension: DimensionSignature::PRESSURE, si_factor: 1000.0 }), dictionary_property_id: None },
        ],
        products: vec![
            Product { id: "probe-a".into(), series_id: "sensor-series".into(), names: names("Probe A"), static_properties: vec![
                value("sensors", Integer { value: OVERRIDE }),
                value("description", Text { value: TEXT.into() }),
                value("measurement", Decimal { value: DECIMAL }),
                value("physical", Decimal { value: DECIMAL }),
                value("area", Decimal { value: 2500000.0 }),
                value("volume", Quantity { value: 125.0, unit: CatalogueUnit { dimension: DimensionSignature::LENGTH_3, si_factor: 0.001 } }),
                value("mass", Decimal { value: 2500.0 }),
                value("duration", Decimal { value: 2.0 }),
                value("enabled", Boolean { value: false }),
                value("status", Enumeration { value: STATUS.into() }),
            ] },
            Product { id: "probe-b".into(), series_id: "sensor-series".into(), names: names("Probe B"), static_properties: Vec::new() },
        ],
    };
    doc.products[0].static_properties.push(value("pressure", Decimal { value: 2.5 }));
    assert!(matches!(library::export_ifc_step(&doc), Err(library::IfcLibraryError::PropertyValue(_))));
    doc.products[0].static_properties.pop();
    let rendered = library::export_ifc_step(&doc).unwrap();
    let mut records = library::IfcStepWriter::new(&doc).unwrap();
    let mut canonical = String::new();
    while let Some(record) = records.next_record() { canonical.push_str(&record); }
    assert_eq!(rendered, canonical);
    let mut job = library::IfcExportJob::new(&doc, usize::MAX);
    while !matches!(job.advance(1).unwrap().phase, library::IfcExportPhase::Serialization) {}
    job.begin_streaming().unwrap();
    let mut bytes = Vec::new();
    loop { let progress = job.stream_step().unwrap(); if let Some(byte) = progress.byte { bytes.push(byte); } if progress.complete { break; } }
    assert_eq!(bytes, rendered.as_bytes());
    doc.descriptive_objects.reverse();
    doc.products[0].static_properties.reverse();
    doc.products.reverse();
    doc.product_series[0].shared_property_values.reverse();
    assert_eq!(rendered, library::export_ifc_step(&doc).unwrap());
    doc.descriptive_objects[0].language = Some("de".into());
    assert!(matches!(library::export_ifc_step(&doc), Err(library::IfcLibraryError::Document(_))));
    doc.descriptive_objects[0].language = None;
    doc.descriptive_objects[0].checksum = Some("sha256:abc".into());
    assert!(matches!(library::export_ifc_step(&doc), Err(library::IfcLibraryError::Document(_))));
    doc.descriptive_objects[0].checksum = None;
    let original_uri = std::mem::replace(&mut doc.descriptive_objects[0].uri, "x".repeat(library::IFC_TEXT_BYTES + 1));
    assert!(matches!(library::export_ifc_step(&doc), Err(library::IfcLibraryError::InputLimit { .. })));
    doc.descriptive_objects[0].uri = original_uri;
    let row = &doc.descriptive_objects[0];
    let duplicate = DescriptiveObject { id: row.id.clone(), uri: row.uri.clone(), media_type: row.media_type.clone(), language: None, checksum: None };
    doc.descriptive_objects.push(duplicate);
    assert!(matches!(library::export_ifc_step(&doc), Err(library::IfcLibraryError::Document(_))));
    doc.descriptive_objects.pop();
    let mut cancelled = library::IfcExportJob::new(&doc, usize::MAX);
    cancelled.advance(1).unwrap(); cancelled.cancel();
    assert!(cancelled.take_output().is_none());
    doc.products[0].static_properties.push(value("invalid", Decimal { value: f64::NAN }));
    assert!(matches!(library::export_ifc_step(&doc), Err(library::IfcLibraryError::PropertyValue(_))));
    print!("{rendered}");
}
''' + "\n".join(f"const {name}: {kind} = {quoted(fixture[key])};" for name, key, kind in [
    ("DICTIONARY","dictionary","&str"),("SOURCE","source","&str"),("GUID","guid","&str"),
    ("INVALID_GUID","invalidDictionaryId","&str"),("SHARED","sharedInteger","i64"),("OVERRIDE","overrideInteger","i64"),
    ("DECIMAL","rawDecimal","f64"),("TEXT","description","&str"),("STATUS","status","&str"),
]))
derive = output/"derive.rs"
derive.write_text("extern crate proc_macro; use proc_macro::TokenStream; #[proc_macro_derive(RetireOwned)] pub fn retire(_:TokenStream)->TokenStream { TokenStream::new() }\n")
ext = "dylib" if sys.platform == "darwin" else "dll" if sys.platform == "win32" else "so"
macro = output / ("libsemio_derive." + ext)
subprocess.run([sys.argv[1], "--crate-type=proc-macro", str(derive), "-o", str(macro)], check=True, cwd=root)
subprocess.run([sys.argv[1],"-Awarnings", "--extern", "semio_framework_value="+str(macro),
    "--edition","2024",str(probe),"-o",str(binary)], check=True,cwd=root)
with step.open("w") as target:
    subprocess.run([binary],check=True,stdout=target)

import ifcopenshell
import ifcopenshell.validate
model = ifcopenshell.open(str(step))
assert model.schema == "IFC4"
assert len(model.by_type("IfcProject"))==1 and len(model.by_type("IfcProjectLibrary"))==1
assert len(model.by_type("IfcBuildingElementProxyType"))==2 and len(model.by_type("IfcGroup"))==1
assert any(organization.Identification == "manufacturer" for organization in model.by_type("IfcOrganization"))
result = ifcopenshell.validate.json_logger()
ifcopenshell.validate.validate(model,result,express_rules=True)
assert not result.statements,result.statements
actual = {product.Tag: {p.Name:p.NominalValue.wrappedValue for p in product.HasPropertySets[0].HasProperties}
          for product in model.by_type("IfcBuildingElementProxyType")}
expected = fixture["values"]
expected["probe-a"]["physical"] = fixture["rawDecimal"] * 0.001
expected["probe-a"]["area"] = 2.5
expected["probe-a"]["volume"] = 0.125
expected["probe-a"]["mass"] = 2.5
expected["probe-a"]["duration"] = 120.0
assert actual == expected,(actual,expected)
physical = next(p for p in model.by_type("IfcPropertySingleValue") if p.Name=="physical")
assert physical.NominalValue.is_a()=="IfcLengthMeasure" and physical.Unit.Name=="METRE" and physical.Unit.UnitType=="LENGTHUNIT"
for name, measure, unit_type, unit_name in [("area", "IfcAreaMeasure", "AREAUNIT", "SQUARE_METRE"), ("volume", "IfcVolumeMeasure", "VOLUMEUNIT", "CUBIC_METRE")]:
    p=next(p for p in model.by_type("IfcPropertySingleValue") if p.Name==name)
    assert p.NominalValue.is_a()==measure and p.Unit.UnitType==unit_type and p.Unit.Name==unit_name
mass=next(p for p in model.by_type("IfcPropertySingleValue") if p.Name=="mass")
assert mass.NominalValue.is_a()=="IfcMassMeasure" and mass.Unit.UnitType=="MASSUNIT" and mass.Unit.Prefix=="KILO" and mass.Unit.Name=="GRAM"
duration=next(p for p in model.by_type("IfcPropertySingleValue") if p.Name=="duration")
assert duration.NominalValue.is_a()=="IfcTimeMeasure" and duration.Unit.UnitType=="TIMEUNIT" and duration.Unit.Prefix is None and duration.Unit.Name=="SECOND"
roundtrip=output/"roundtrip.ifc"; model.write(str(roundtrip)); again=ifcopenshell.open(str(roundtrip))
for name, expected_value, unit_name in [("area",2.5,"SQUARE_METRE"),("volume",0.125,"CUBIC_METRE")]:
    p=next(p for p in again.by_type("IfcPropertySingleValue") if p.Name==name)
    assert p.NominalValue.wrappedValue==expected_value and p.Unit.Name==unit_name
duration_again=next(p for p in again.by_type("IfcPropertySingleValue") if p.Name=="duration")
assert duration_again.NominalValue.wrappedValue==120.0 and duration_again.Unit.Name=="SECOND"
mass_again=next(p for p in again.by_type("IfcPropertySingleValue") if p.Name=="mass")
assert mass_again.NominalValue.wrappedValue==2.5 and mass_again.Unit.Prefix=="KILO" and mass_again.Unit.Name=="GRAM"
reread=next(p for p in again.by_type("IfcPropertySingleValue") if p.Name=="physical")
assert reread.NominalValue.wrappedValue==physical.NominalValue.wrappedValue and reread.Unit.Name=="METRE"
references = model.by_type("IfcLibraryReference")
assert len(references)==1 and references[0].Identification==fixture["guid"],references
assert references[0].ReferencedLibrary.Name == fixture["dictionary"]
relationships = model.by_type("IfcExternalReferenceRelationship")
assert len(relationships)==2 and all(r.RelatingReference==references[0] and r.RelatedResourceObjects[0].Name=="sensors" for r in relationships)
assert not model.by_type("IfcPropertyTemplate")
print(f"[DEBUG] IfcOpenShell {ifcopenshell.__version__} validates full IFC4 projection, streamed/canonical bytes, length, area, volume, mass and duration units, product overrides and GUID links.")

references = model.by_type("IfcDocumentReference")
assert {r.Identification:(r.Location,r.ReferencedDocument.ElectronicFormat) for r in references} == {"manual-a":("https://example.invalid/manual.ifc","application/pdf"),"zeichnung-β":("https://example.invalid/zeichnen.svg","image/svg+xml")}
relations = model.by_type("IfcRelAssociatesDocument")
assert len(relations)==2 and all(len(r.RelatedObjects)==1 and r.RelatedObjects[0].is_a("IfcProjectLibrary") for r in relations)
reread_refs = again.by_type("IfcDocumentReference")
assert {r.Identification:(r.Location,r.ReferencedDocument.ElectronicFormat) for r in reread_refs} == {"manual-a":("https://example.invalid/manual.ifc","application/pdf"),"zeichnung-β":("https://example.invalid/zeichnen.svg","image/svg+xml")}
print("IfcOpenShell validated production projection document associations")
