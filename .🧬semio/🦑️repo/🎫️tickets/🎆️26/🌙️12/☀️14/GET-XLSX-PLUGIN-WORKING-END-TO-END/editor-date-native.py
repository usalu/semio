from datetime import timedelta
import json
from pathlib import Path
import subprocess
import sys
import tempfile

from openpyxl.utils.datetime import CALENDAR_MAC_1904, CALENDAR_WINDOWS_1900

base = Path(sys.argv[1]).resolve()
ticket = Path(__file__).parent
fixtures = base/"🧪️tests/🧫️fixtures/🔢️number-format"
display = base/"🧬️schema/💡️inferences/🔢️number-format/display.rs"
workbook = (base/"🧬️schema/💡️inferences/📘️workbook/🦀️.rs").read_text()
date_function = workbook.split("pub fn xlsx_date_from_serial", 1)[1].split("\n}\n", 1)[0]
formats = {14: "mm-dd-yy", 20: "h:mm", 21: "h:mm:ss", 22: "m/d/yy h:mm", 45: "mm:ss", 46: "[h]:mm:ss"}
probes = []
for name in ["🕰️time-display.json", "📅️date-display.json"]:
    for row in json.loads((fixtures/name).read_text())["cells"]:
        kind, value, system = row["format"], row["value"], row.get("system")
        seconds = int(timedelta(days=value).total_seconds() + 0.5)
        hour, minute, second = seconds//3600%24, seconds//60%60, seconds%60
        if kind == 20:
            oracle = f"{hour}:{minute:02}"
        elif kind == 21:
            oracle = f"{hour}:{minute:02}:{second:02}"
        elif kind == 45:
            oracle = f"{minute:02}:{second:02}"
        elif kind == 46:
            oracle = f"{seconds//3600}:{minute:02}:{second:02}"
        else:
            day = int(value) if kind == 14 else seconds//86400
            epoch = CALENDAR_MAC_1904 if system == 1904 else CALENDAR_WINDOWS_1900
            if system == 1900 and day == 60:
                oracle = "02-29-00"
            else:
                date = epoch + timedelta(days=day + int(system == 1900 and day < 60))
                oracle = f"{date.month:02}-{date.day:02}-{date.year%100:02}" if kind == 14 else f"{date.month}/{date.day}/{date.year%100:02} {hour}:{minute:02}"
        assert oracle == row["display"], (row, oracle)
        date_system = f"Some(XlsxDateSystem::Calendar{system})" if system else "None"
        format_code = json.dumps(formats[kind])
        probes.append(f"check({float(value)!r}, {kind}, {format_code}, {date_system}, {json.dumps(oracle)});")

source = """
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema { pub mod inferences {
pub mod workbook { pub fn xlsx_date_from_serial""" + date_function + """
}}
pub mod number_format { pub fn format_canonical_number(_: f64, _: &str, _: bool)->Option<String>{unreachable!()} }
}}}}}}
#[derive(Clone, Copy)] enum Locale { En, De }
#[derive(Clone, Copy, PartialEq)] enum XlsxDateSystem { Calendar1900, Calendar1904 }
struct XlsxCellNumberFormat { format_id:u32, format_code:Option<String>, date_system:Option<XlsxDateSystem> }
#[path = """ + json.dumps(str(display), ensure_ascii=False) + """] mod display;
fn check(value:f64, id:u32, code:&str, system:Option<XlsxDateSystem>, expected:&str){
    let format=XlsxCellNumberFormat{format_id:id,format_code:Some(code.to_owned()),date_system:system};
    for locale in [Locale::En,Locale::De]{
        assert_eq!(display::format_standard_number(value,&format,locale).as_deref(),Some(expected),"{value} built-in {id}");
    }
}
fn main(){"""+"\n".join(probes)+"}"
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated", prefix="date-") as work:
    binary = Path(work)/"probe"
    subprocess.run([rustc, "--edition=2021", "-", "-o", str(binary)], input=source, text=True, check=True)
    subprocess.run([binary], check=True)
print(f"Actual XLSX editor built-ins match {len(probes)} neutral expected clock and date cases")
