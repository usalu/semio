from io import BytesIO
from pathlib import Path
import json
import re
import subprocess
import sys
import tempfile

import fitz
from pypdf import PdfReader
from pypdf.generic import NumberObject

ticket = Path(__file__).parent
base = Path(sys.argv[1])
cases = json.loads((ticket / "page-structure-key-cases.json").read_text())

def pdf(keys):
    pages = [f"{i} 0 R" for i in range(3, len(keys) + 3)]
    objects = ["<< /Type /Catalog /Pages 2 0 R >>", f"<< /Type /Pages /Count {len(keys)} /Kids [{' '.join(pages)}] >>"]
    objects.extend(f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 20 20] /StructParents {key} >>" for key in keys)
    data = b"%PDF-1.7\n"
    offsets = []
    for i, body in enumerate(objects, 1):
        offsets.append(len(data))
        data += f"{i} 0 obj\n{body}\nendobj\n".encode()
    xref = len(data)
    data += f"xref\n0 {len(objects) + 1}\n0000000000 65535 f \n".encode()
    data += b"".join(f"{n:010} 00000 n \n".encode() for n in offsets)
    return data + f"trailer << /Size {len(objects) + 1} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n".encode()

source = pdf([token for token, _ in cases])
reader = PdfReader(BytesIO(source), strict=True)
assert len(reader.pages) == len(cases)
for page, (token, expected) in zip(reader.pages, cases, strict=True):
    key = page.raw_get("/StructParents")
    key = int(key) if isinstance(key, NumberObject) and 0 <= key <= 4294967295 else None
    assert key == expected, token
document = fitz.open(stream=source, filetype="pdf")
assert len({page.get_pixmap().samples for page in document}) == 1

normal = (base / "🔨️modules/⬇️lift/🧩️lifter-and-document/🦀️.rs").read_text()
graph = (base / "🧬️schema/🔎️graph-projection/🧩️lifter-and-document/🦀️.rs").read_text()
controlled = (base / "🔨️modules/⬇️lift/🧩️lifter-and-document/🧭️document-lift/🧭️controlled/🦀️.rs").read_text()
model = (base / "🧬️schema/📸️snapshot/📐️model/📃️page-model/🦀️.rs").read_text()
model_object = (base / "🧬️schema/📸️snapshot/📐️model/🔗️object-model/🦀️.rs").read_text()
key_method = re.search(r"^    pub fn structure_parent_key\([\s\S]+?\n    \}", model, re.M)
cast = re.search(r"^    pub fn as_i64\([\s\S]+?\n    \}", model_object, re.M)[0]
before = re.search(r"^fn bounded_integer\([\s\S]+?\n\}", controlled, re.M)[0]
assignment = r'(?m)^\s*(page\.struct_parents = [^;]*"StructParents"[^;]*;)'
ordinary = re.search(assignment, normal)[1]
projected = re.search(assignment, graph)[1]
native = re.search(r'(?m)^\s*"StructParents" => (page\.struct_parents = .*),$', controlled)[1]
assert (key_method is None) == ("as u32" in ordinary)
unit = r'''
#[derive(Clone, Copy)]
struct Decimal(f64);
impl Decimal { fn to_f64(&self) -> Option<f64> { Some(self.0) } }
enum PdfObject { Int(i64), Real(Decimal), Missing }
impl PdfObject {
    METHOD_CAST
}
struct PdfPage { struct_parents: Option<u32> }
impl PdfPage { METHOD_KEY }
fn geometry_number(value: &PdfObject) -> Option<f64> {
    match value { PdfObject::Int(number) => Some(*number as f64), PdfObject::Real(real) => real.to_f64(), _ => None }
}
METHOD_INTEGER
fn dict_get<'a>(dict: &'a PdfObject, _: &str) -> Option<&'a PdfObject> { Some(dict) }
fn dict_i64(dict: &PdfObject, key: &str) -> Option<i64> { dict_get(dict, key)?.as_i64() }
fn ordinary(dict: PdfObject) -> Option<u32> {
    let mut page = PdfPage { struct_parents: None };
    ASSIGN_ORDINARY
    page.struct_parents
}
fn projected(dict: PdfObject) -> Option<u32> {
    let mut page = PdfPage { struct_parents: None };
    ASSIGN_PROJECTED
    page.struct_parents
}
fn native(value: &PdfObject) -> Option<u32> {
    let mut page = PdfPage { struct_parents: None };
    BOUNDARY_GUARD
    ASSIGN_NATIVE;
    page.struct_parents
}
fn main() {
    CASES
}
'''
def emit(token):
    if token == "null" or token.startswith("/"):
        return "PdfObject::Missing"
    if "." in token:
        return f"PdfObject::Real(Decimal({token}))"
    return f"PdfObject::Int({token})"

test = []
for token, expected in cases:
    result = "None" if expected is None else f"Some({expected})"
    for lane in ["ordinary", "projected", "native"]:
        binding = "&" if lane == "native" else ""
        test.append(f'assert_eq!({lane}({binding}{emit(token)}), {result}, "{lane} {token}");')
for marker, body in [
    ("METHOD_CAST", cast), ("METHOD_KEY", key_method[0] if key_method else ""), ("METHOD_INTEGER", before),
    ("BOUNDARY_GUARD", "geometry_number(value)?;" if "bounded_integer" in native else ""),
    ("ASSIGN_ORDINARY", ordinary), ("ASSIGN_PROJECTED", projected), ("ASSIGN_NATIVE", native),
    ("CASES", "\n".join(test)),
]:
    unit = unit.replace(marker, body)

with tempfile.TemporaryDirectory(prefix="structure-key-", dir=ticket / "🗑️generated") as directory:
    work = Path(directory)
    unit_path = work / "structure.rs"
    unit_path.write_text(unit)
    out = work / ("test.exe" if sys.platform == "win32" else "test")
    command = ["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", "-Awarnings", str(unit_path)]
    subprocess.run(command + ["-o", str(out)], check=True)
    subprocess.run([str(out)], check=True)
    subprocess.run(command + ["--target", "wasm32-wasip2", "--crate-type=lib", "--emit=metadata", "-o", str(work / "structure.rmeta")], check=True)

print(f"{len(cases)} raw key cases in three production bindings; pypdf and MuPDF checked the authentic source")
