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
formats_dir = base/"🧬️schema/💡️inferences/🔢️number-format"
display = formats_dir/"display.rs"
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


extended = json.loads((fixtures/"extended-display.json").read_text())["cases"]
from fractions import Fraction
from openpyxl.styles.numbers import BUILTIN_FORMATS
from openpyxl.utils.datetime import from_excel

def extended_oracle(kind, value):
    if kind in (12, 13):
        width = 1 if kind == 12 else 2
        amount = Fraction(abs(value)).limit_denominator(9 if width == 1 else 99)
        whole, numerator = divmod(amount.numerator, amount.denominator)
        sign = "-" if value < 0 else ""
        if numerator == 0:
            text = f"{sign}{whole} " + "\u2007"*width + " " + "\u2007"*width
        else:
            before = str(numerator).rjust(width, "\u2007")
            after = str(amount.denominator).ljust(width, "\u2007")
            number = str(whole) if whole else ""
            text = f"{sign}{number} {before}/{after}"
        return text, text
    if kind in (15, 16, 17):
        date = from_excel(value)
        month = date.strftime("%b")
        de = ["Jan","Feb","Mär","Apr","Mai","Jun","Jul","Aug","Sep","Okt","Nov","Dez"][date.month-1]
        def display(name):
            return f"{date.day}-{name}-{date.year%100:02}" if kind == 15 else f"{date.day}-{name}" if kind == 16 else f"{name}-{date.year%100:02}"
        return display(month), display(de)
    if kind in (18, 19):
        seconds = int(timedelta(days=value).total_seconds()+0.5)
        hour = seconds//3600%24
        clock = f"{hour%12 or 12}:{seconds//60%60:02}"
        if kind == 19:
            clock += f":{seconds%60:02}"
        return (clock + (" AM" if hour < 12 else " PM"), clock + (" vorm." if hour < 12 else " nachm."))
    if kind == 47:
        from decimal import Decimal, ROUND_HALF_UP
        seconds = (Decimal(str(value))*86400).quantize(Decimal("0.000000001"), rounding=ROUND_HALF_UP)
        minute = seconds//60
        tenth = min(599, int(((seconds-minute*60)*10).to_integral_value(rounding=ROUND_HALF_UP)))
        prefix = f"{int(minute)%60:02}{tenth//10:02}"
        return f"{prefix}.{tenth%10}", f"{prefix},{tenth%10}"
    raise AssertionError(kind)

projection = (formats_dir/"🦀️.rs").read_text()
builtin_function = projection[projection.index("fn built_in("):projection.index("fn document_root")]
for row in extended:
    kind, value = row["id"], row["value"]
    assert row["formatCode"] == BUILTIN_FORMATS[kind], row
    assert extended_oracle(kind,value) == (row["en"],row["de"]), row
    probes.append(f"check_localized({float(value)!r}, {kind}, {json.dumps(row['formatCode'])}, {json.dumps(row['en'],ensure_ascii=False)}, {json.dumps(row['de'],ensure_ascii=False)});")

source = builtin_function + """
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

fn check_localized(value:f64,id:u32,code:&str,en:&str,de:&str){
    assert_eq!(built_in(id),Some(code));
    let format=XlsxCellNumberFormat{format_id:id, format_code:Some(code.to_owned()), date_system:Some(XlsxDateSystem::Calendar1900)};
    for (locale,expected) in [(Locale::En,en),(Locale::De,de)] {
        assert_eq!(display::format_standard_number(value,&format,locale).as_deref(),Some(expected),"{value} built-in {id}");
    }
}
fn main(){"""+"\n".join(probes)+"}"
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated", prefix="date-") as work:
    binary = Path(work)/"probe"
    subprocess.run([rustc, "--edition=2021", "-A", "dead_code", "-", "-o", str(binary)], input=source, text=True, check=True)
    subprocess.run([binary], check=True)
print(f"Actual XLSX editor built-ins match {len(probes)} neutral expected number, clock and date cases")
