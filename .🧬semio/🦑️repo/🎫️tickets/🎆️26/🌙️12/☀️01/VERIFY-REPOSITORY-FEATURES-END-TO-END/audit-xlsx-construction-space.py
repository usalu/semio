"""🧪 Round-trip actual SpreadsheetML text builders through independent workbook readers."""

import json
import os
from pathlib import Path
import re
import subprocess
import sys
import xml.etree.ElementTree as ET
import zipfile


SHIMS = r'''
#![allow(dead_code, unused_imports)]
extern crate self as semio_s_artifact_stdio_xml;

mod schema { pub mod snapshot {
    #[derive(Clone, Debug, PartialEq)] pub struct XmlAttr { pub name: String, pub value: String }
    #[derive(Clone, Debug, PartialEq)] pub enum XmlNode {
        Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> },
        Text { text: String },
        CData { text: String },
    }
    pub struct XmlDocument { pub root: Option<XmlNode>, pub doctype: Option<()>, pub declaration: Option<()>, pub prolog: Vec<XmlNode>, pub epilog: Vec<XmlNode> }
}}

use schema::snapshot::{XmlDocument, XmlNode};
use vocabulary::*;

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn xml(node: &XmlNode) -> String {
    match node {
        XmlNode::Element { name, attrs, children } => {
            let properties: String = attrs.iter().map(|attribute| format!(" {}=\"{}\"", attribute.name, escaped(&attribute.value))).collect();
            let content: String = children.iter().map(xml).collect();
            format!("<{name}{properties}>{content}</{name}>")
        }
        XmlNode::Text { text } | XmlNode::CData { text } => escaped(text),
    }
}
'''


def package_with_text(folder, shared, inline, shared_count):
    """📦 Assemble a small workbook template around the exact emitted XML fragments."""
    import openpyxl
    source = folder / "xlsx-text-space-template.xlsx"
    result = folder / "xlsx-text-space-witness.xlsx"
    book = openpyxl.Workbook()
    book.active["A1"] = "placeholder"
    book.save(source)
    namespace = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
    content_types_ns = "http://schemas.openxmlformats.org/package/2006/content-types"
    rels_ns = "http://schemas.openxmlformats.org/package/2006/relationships"
    rel_base = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
    rows = "".join(f'<row r="{index + 1}"><c r="A{index + 1}" t="s"><v>{index}</v></c>{inline if index == 0 else ""}</row>' for index in range(shared_count))
    worksheet = f'<worksheet xmlns="{namespace}"><sheetData>{rows}</sheetData></worksheet>'
    with zipfile.ZipFile(source) as incoming, zipfile.ZipFile(result, "w", compression=zipfile.ZIP_DEFLATED) as outgoing:
        for entry in incoming.infolist():
            data = incoming.read(entry)
            if entry.filename == "xl/worksheets/sheet1.xml":
                data = worksheet.encode()
            elif entry.filename == "[Content_Types].xml":
                root = ET.fromstring(data)
                ET.SubElement(root, f"{{{content_types_ns}}}Override", PartName="/xl/sharedStrings.xml", ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml")
                data = ET.tostring(root)
            elif entry.filename == "xl/_rels/workbook.xml.rels":
                root = ET.fromstring(data)
                ET.SubElement(root, f"{{{rels_ns}}}Relationship", Id="rIdSpace", Type=f"{rel_base}/sharedStrings", Target="sharedStrings.xml")
                data = ET.tostring(root)
            outgoing.writestr(entry, data)
        outgoing.writestr("xl/sharedStrings.xml", shared)
    return result


def main():
    """🔬 Compile actual builders and check significant, ordinary and nonbreaking spaces."""
    folder = Path(__file__).resolve().parent / "🗑️generated"
    source = Path(sys.argv[1]).resolve()
    schema = source.parent.parent
    fixture = json.loads((schema.parent / "🧪️tests/🧫️fixtures/🏗️logical-construction/🔣️.json").read_text(encoding="utf-8"))
    values = [fixture["sharedStrings"][0], "Name", "\u00a0Title\u00a0", "\tTag\n", "A B"]
    inline = fixture["sheets"][0]["cells"][-1]["value"]["value"]
    rust_source = source.read_text(encoding="utf-8")
    functions = [re.search(rf"^fn {name}\b.*?^\}}", rust_source, re.MULTILINE | re.DOTALL).group() for name in ("text_children", "sst_to_xml", "is_element")]
    module = json.dumps(str(schema / "🗣️vocabulary/🦀️.rs"), ensure_ascii=False)
    literals = ",".join(json.dumps(value, ensure_ascii=False) for value in values)
    inline_literal = json.dumps(inline, ensure_ascii=False)
    tail = (
        f'fn main() {{ let values = [{literals}].map(str::to_string); '
        'println!("{}", xml(sst_to_xml(&values, values.len()).root.as_ref().unwrap())); '
        f'println!("{{}}", xml(&is_element({inline_literal}))); }}'
    )
    harness = folder / "xlsx-text-space.rs"
    binary = folder / ("xlsx-text-space.exe" if os.name == "nt" else "xlsx-text-space")
    harness.write_text(f"{SHIMS}\n#[path = {module}] mod vocabulary;\n" + "\n".join(functions) + "\n" + tail, encoding="utf-8")
    subprocess.run(["rustc", "--edition=2021", str(harness), "-o", str(binary)], check=True)
    output = subprocess.check_output([str(binary)], text=True)
    shared, _, inline_xml = output.partition("\n<is>")
    inline_xml = "<is>" + inline_xml.rstrip()
    root = ET.fromstring(shared)
    flags = [node.attrib.get("{http://www.w3.org/XML/1998/namespace}space") for node in root.iter() if node.tag.rsplit("}",1)[-1] == "t"]
    assert flags == [None] * len(values), flags
    assert not ET.fromstring(inline_xml)[0].attrib

    sys.path[:0] = [str(folder / "openpyxl"), str(folder / "calamine")]
    import openpyxl
    from python_calamine import CalamineWorkbook

    package = package_with_text(folder, shared, f'<c r="B1" t="inlineStr">{inline_xml}</c>', len(values))
    with package.open("rb") as stream:
        sheet = openpyxl.load_workbook(stream).active
        assert [sheet.cell(row + 1, 1).value for row in range(len(values))] == values
        assert sheet["B1"].value == inline
    readback = CalamineWorkbook.from_path(str(package)).get_sheet_by_index(0).to_python()
    whitespace = " \t\r\n"
    assert [row[0] for row in readback] == [value.strip(whitespace) for value in values], readback
    assert readback[0][1] == inline.strip(whitespace)
    print("OpenPyXL preserves the constructed text, and Calamine matches after its XML whitespace normalization")



if __name__ == "__main__":
    main()
