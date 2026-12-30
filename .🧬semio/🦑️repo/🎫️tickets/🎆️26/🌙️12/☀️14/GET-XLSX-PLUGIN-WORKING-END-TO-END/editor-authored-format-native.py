from decimal import Decimal, ROUND_HALF_UP
import json
from pathlib import Path
import subprocess
import sys
import tempfile

from openpyxl.utils.datetime import CALENDAR_MAC_1904, CALENDAR_WINDOWS_1900, from_excel

ticket = Path(__file__).parent
base = Path(sys.argv[1]).resolve()
fixtures = base/"🧪️tests/🧫️fixtures/🔢️number-format"
schema = base/"🧬️schema/💡️inferences"
formats = schema/"🔢️number-format"
editor = base/"✏️editor/🦀️.rs"
book = (schema/"📘️workbook/🦀️.rs").read_text()
date_function = book.split("pub fn xlsx_date_from_serial", 1)[1].split("\n}\n", 1)[0]
fixture = json.loads((fixtures/"authored-display.json").read_text())["cases"]
def localize(value):
    return value, value.translate(str.maketrans(",.", ".,"))

def independent(case):
    value = Decimal(str(case["value"]))
    match case["id"]:
        case 164 | 165 | 166:
            if case["id"] == 164:
                amount = format(value.quantize(Decimal("0.00"), rounding=ROUND_HALF_UP), ",.2f")
                return tuple(f"USD  {text}  u.s." for text in localize(amount))
            if case["id"] == 165:
                amount = str(value.quantize(Decimal("0.0"), rounding=ROUND_HALF_UP))
                return tuple(text+" kg" for text in localize(amount))
            amount = str((value*100).quantize(Decimal("0.0"), rounding=ROUND_HALF_UP))
            return tuple(text+" est.%" for text in localize(amount))
        case 167 if "system" in case:
            epoch = CALENDAR_MAC_1904 if case["system"] == 1904 else CALENDAR_WINDOWS_1900
            date = from_excel(float(value), epoch).isoformat()
            return date, date
        case _:
            return localize(str(value))

calls = []
for case in fixture:
    independent_result = independent(case)
    assert independent_result == (case["en"],case["de"]), (case, independent_result)
    arguments = [repr(float(case["value"])), str(case["id"]), json.dumps(case["code"])]
    arguments.append(f'Some(XlsxDateSystem::Calendar{case["system"]})' if "system" in case else "None")
    calls.append("check("+",".join(arguments+[json.dumps(case["en"]),json.dumps(case["de"])])+");")

def rust_path(path):
    return json.dumps(str(path), ensure_ascii=False)

def actual_presentation(path):
    return "pub fn render_xlsx_cell_presentation"+path.read_text().split("pub fn render_xlsx_cell_presentation",1)[1].split("\n}\n",1)[0]+"\n}"

source = """
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_ui_locale;
#[derive(Clone, Copy)] pub enum Locale { En, De }
#[derive(Clone, Copy, PartialEq)] pub enum XlsxDateSystem { Calendar1900, Calendar1904 }
pub struct XlsxCellNumberFormat { format_id:u32, format_code:Option<String>, date_system:Option<XlsxDateSystem> }
enum XlsxCellValue { Number(f64), Formula { cached:Option<Box<Self>> }, SharedString(usize), InlineString(String), Boolean(bool), Error(String), Empty }
fn format_xlsx_number(number:f64, locale:Option<Locale>)->String{
    let text=number.to_string();
    if matches!(locale,Some(Locale::De)){text.replace('.',",")}else{text}
}
pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema { pub mod inferences {
pub mod workbook { pub fn xlsx_date_from_serial""" + date_function + """
}}
#[path="""+rust_path(formats/"canonical.rs")+"""] pub mod number_format;
}}}}}}
#[path="""+rust_path(formats/"display.rs")+"""] mod display;
mod number_format {
    use super::*;
    use super::display::format_presented_number;
    pub use super::XlsxCellNumberFormat;
"""+actual_presentation(formats/"cell-value.rs")+"""
}
"""+actual_presentation(editor)+"""
fn check(value:f64,id:u32,code:&str,system:Option<XlsxDateSystem>,en:&str,de:&str) {
    let format=XlsxCellNumberFormat{format_id:id,format_code:Some(code.into()),date_system:system};
    for (locale,expected) in [(Locale::En,en),(Locale::De,de)]{
        for cell in [XlsxCellValue::Number(value),XlsxCellValue::Formula{cached:Some(Box::new(XlsxCellValue::Number(value)))}]{
            assert_eq!(render_xlsx_cell_presentation(&cell,&[],Some(&format),Some(locale)).as_deref(),Some(expected),"{code} {value}");
        }
    }
}
fn main(){"""+ "\n".join(calls)+"}"
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated", prefix="fmt-") as work:
    binary = Path(work)/"authored"
    subprocess.run([rustc, "--edition=2021", "-A", "dead_code", "-A", "private_interfaces", "-", "-o", str(binary)], input=source, text=True, check=True)
    subprocess.run([binary], check=True)
print(f"Actual XLSX editor presentation matched {len(fixture)} authored formats for values and cached formulas in English and German")
