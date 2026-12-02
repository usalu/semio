"""🧪 Measure streaming worksheet authority validation and compare projected cells with OpenPyXL."""

import json
import os
from pathlib import Path
import subprocess
import sys
import zipfile


TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
SCHEMA = Path.cwd() / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema"
ROWS = 10_000
HEADER = r'''
#![allow(dead_code)]
extern crate self as semio_s_artifact_stdio_xml;

mod schema {
    pub mod snapshot {
        #[derive(Clone, Debug, PartialEq)]
        pub struct XmlAttr { pub name: String, pub value: String }
        #[derive(Clone, Debug, PartialEq)]
        pub enum XmlNode {
            Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> },
            Text { text: String },
            CData { text: String },
        }
        pub struct XmlDocument { pub root: Option<XmlNode> }
    }
}

mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema {
    pub use crate::vocabulary;
}}}}}

use schema::snapshot::{XmlAttr, XmlNode, XmlDocument};
use shared_formula::{SharedMaster, expand_shared_formula};
use vocabulary::*;
use std::collections::HashMap;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

#[derive(Debug, PartialEq)]
pub enum XlsxError { Xml { part: String, detail: String }, Malformed(String) }
#[derive(Debug, PartialEq)]
pub enum XlsxCellValue {
    SharedString(usize), InlineString(String), Boolean(bool), Error(String), Number(f64), Empty,
    Formula { expr: String, cached: Option<Box<XlsxCellValue>> },
}
#[derive(Debug, PartialEq)]
struct XlsxCell { row: u32, col: u32, value: XlsxCellValue }

pub type SharedFormulas = HashMap<String, SharedMaster>;
const SPREADSHEETML_NAMESPACES: [&str; 2] = [SML_NS, SML_NS_STRICT];
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
struct Meter;

unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            PEAK.fetch_max(LIVE.fetch_add(layout.size(), Relaxed) + layout.size(), Relaxed);
        }
        pointer
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Meter = Meter;
'''

BODY = r'''
fn element(name: &str, attrs: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
    XmlNode::Element { name: name.into(), attrs: attrs.iter().map(|(name, value)| XmlAttr { name: (*name).into(), value: (*value).into() }).collect(), children }
}

fn text(name: &str, value: impl Into<String>) -> XmlNode {
    element(name, &[], vec![XmlNode::Text { text: value.into() }])
}

fn sheet(namespace: &str, rows: Vec<XmlNode>) -> XmlDocument {
    XmlDocument { root: Some(element("worksheet", &[("xmlns", namespace)], vec![element("sheetData", &[], rows)])) }
}

fn authority_peak(sheet: &XmlDocument) -> usize {
    let starting = LIVE.load(Relaxed);
    PEAK.store(starting, Relaxed);
    assert_eq!(worksheet_cells_from_xml(sheet, 0, "sheet", false).unwrap(), Vec::new());
    PEAK.load(Relaxed) - starting
}

fn main() {
    let mut peaks = Vec::new();
    let mut shared_peaks = Vec::new();
    for namespace in [SML_NS, SML_NS_STRICT] {
        let rows = (1..=ROWS).map(|i| element("row", &[], vec![element("c", &[], vec![text("v", i.to_string())])])).collect();
        let data = sheet(namespace, rows);
        peaks.push(authority_peak(&data));
        let cells = worksheet_cells_from_xml(&data, 0, "sheet", true).unwrap();
        let sum: u64 = cells.into_iter().map(|cell| {
            assert_eq!(cell.col, 0);
            let XlsxCellValue::Number(n) = cell.value else { panic!("expected numeric cell") };
            assert_eq!(n, f64::from(cell.row));
            n as u64
        }).sum();
        println!("numeric {sum}");
        let shared = |formula: Option<&str>| {
            let f = element("f", &[("t", "shared"), ("si", "0")], formula.into_iter().map(|text| XmlNode::Text { text: text.into() }).collect());
            element("c", &[], vec![f, text("v", "0")])
        };
        let groups = (1..=ROWS).map(|id| {
            let formula = element("f", &[("t", "shared"), ("si", &id.to_string())], vec![XmlNode::Text { text: "$B$2+1".into() }]);
            element("row", &[], vec![element("c", &[], vec![formula, text("v", "0")])])
        }).collect();
        shared_peaks.push(authority_peak(&sheet(namespace, groups)));
        let data = sheet(namespace, vec![element("row", &[], vec![shared(None)]), element("row", &[], vec![shared(Some("$B2+1"))])]);
        let cells = worksheet_cells_from_xml(&data, 0, "sheet", true).unwrap();
        for cell in cells {
            let XlsxCellValue::Formula { expr, .. } = cell.value else { panic!("expected formula") };
            println!("formula ={expr}");
        }
        let missing = XmlDocument { root: Some(element("worksheet", &[("xmlns", namespace)], vec![])) };
        assert_eq!(worksheet_cells_from_xml(&missing, 0, "sheet", false), Err(XlsxError::Xml { part: "sheet".into(), detail: "missing SpreadsheetML <sheetData>".into() }));
        let earlier = element("c", &[], vec![element("undeclared:f", &[], vec![])]);
        let later = element("c", &[("r", "ABC0")], vec![]);
        let malformed = sheet(namespace, vec![element("row", &[], vec![earlier, later])]);
        let root = malformed.root.as_ref().unwrap();
        let structural = worksheet_cell_refs(root).err().unwrap();
        assert_eq!(worksheet_cells_from_xml(&malformed, 0, "sheet", false), Err(XlsxError::Xml { part: "sheet".into(), detail: structural }));
        let value_error = element("c", &[], vec![text("v", "invalid")]);
        let bad_index = element("f", &[("t", "shared"), ("undeclared:si", "0")], vec![]);
        let group_error = element("c", &[], vec![bad_index]);
        let malformed = sheet(namespace, vec![element("row", &[], vec![value_error, group_error])]);
        let refs = worksheet_cell_refs(malformed.root.as_ref().unwrap()).unwrap();
        let master_error = shared_formula_masters(&refs).unwrap_err();
        for collect in [false, true] {
            assert_eq!(worksheet_cells_from_xml(&malformed, 0, "sheet", collect), Err(XlsxError::Xml { part: "sheet".into(), detail: master_error.clone() }));
        }
    }
    println!("peak {} {} {} {}", peaks[0], peaks[1], shared_peaks[0], shared_peaks[1]);
}
'''


def oracle():
    """📘 Load an independent package and let OpenPyXL expand the shared follower."""
    sys.path.insert(0, str(GENERATED / "openpyxl"))
    import openpyxl

    package = GENERATED / "worksheet-streaming-oracle.xlsx"
    source = GENERATED / "worksheet-streaming-source.xlsx"
    workbook = openpyxl.Workbook(write_only=True)
    numbers = workbook.create_sheet("Numbers")
    for number in range(1, ROWS + 1):
        numbers.append([number])
    workbook.create_sheet("Formula").append([0])
    workbook.save(source)
    with zipfile.ZipFile(source) as incoming, zipfile.ZipFile(package, "w", compression=zipfile.ZIP_DEFLATED) as outgoing:
        for entry in incoming.infolist():
            data = incoming.read(entry)
            if entry.filename == "xl/worksheets/sheet2.xml":
                data = b'<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="2"><c r="A2"><f t="shared" si="0" ref="A1:A2">$B2+1</f><v>0</v></c></row><row r="1"><c r="A1"><f t="shared" si="0"/><v>0</v></c></row></sheetData></worksheet>'
            outgoing.writestr(entry, data)
    with package.open("rb") as stream:
        readback = openpyxl.load_workbook(stream)
        numeric = sum(row[0].value for row in readback["Numbers"].iter_rows())
        formulas = [readback["Formula"][coordinate].value for coordinate in ("A1", "A2")]
    return [f"numeric {numeric}", *(f"formula {formula}" for formula in formulas)] * 2


def main():
    """⚖️ Compile the current worksheet projection body with an allocation meter."""
    workbook = (SCHEMA / "💡️inferences/📘️workbook/🦀️.rs").read_text(encoding="utf-8")
    root = workbook[workbook.index("fn spreadsheet_root"):workbook.index("fn shared_strings_from_xml")]
    worksheet = workbook.split("//#region 🔖️WorksheetXml\n", 1)[1].split("//#endregion 🔖️WorksheetXml", 1)[0]
    modules = {
        "vocabulary": SCHEMA / "🗣️vocabulary/🦀️.rs",
        "shared_formula": SCHEMA / "🧮️calculation/📋️shared-formula/🦀️.rs",
    }
    declarations = "".join(f'#[path = {json.dumps(str(path), ensure_ascii=False)}] pub mod {name};\n' for name, path in modules.items())
    source = GENERATED / "worksheet-streaming.rs"
    output = GENERATED / ("worksheet-streaming.exe" if os.name == "nt" else "worksheet-streaming")
    source.write_text(f"{HEADER}\n{declarations}\nconst ROWS: u32 = {ROWS};\n{root}\n{worksheet}\n{BODY}", encoding="utf-8")
    subprocess.run(["rustc", "--edition=2021", str(source), "-o", str(output)], check=True)
    lines = subprocess.check_output([str(output)], text=True).splitlines()
    assert lines[:-1] == oracle(), lines
    peaks = [int(value) for value in lines[-1].split()[1:]]
    print(f"Strict and Transitional projection parity, structural error precedence, temporary bytes {peaks}", flush=True)
    if max(peaks) > 32768:
        raise SystemExit("worksheet validation bookkeeping grows with worksheet size or shared group count")


if __name__ == "__main__":
    main()
