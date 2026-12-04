"""🧪 Exercise actual retained original shared-index interpretation with shaped location authority."""
from pathlib import Path
from xml.dom import minidom
import subprocess, tempfile
fixture = Path(__file__).parent / "audit-xlsx-replacement-selection.py"
source = fixture.read_text().rsplit("\nwith tempfile.TemporaryDirectory", 1)[0]
env = {"__file__": str(fixture), "__name__": "shared_selection_fixture"}
exec(compile(source, str(fixture), "exec"), env)
support = env["support"].replace("enum XlsxCellValue { Number(f64), Boolean(bool), Empty }", "enum XlsxCellValue { Number(f64), Boolean(bool), SharedString(usize), Empty }")
namespace = env["namespace"]
root = minidom.parseString(f'<worksheet xmlns="{namespace}"><sheetData><row><c r="A1" t="s"><v>0</v></c></row></sheetData></worksheet>').documentElement
node = minidom.parseString(f'<row xmlns="{namespace}"><c r="A1"><v>17</v></c></row>').documentElement.firstChild
case = "".join(f"selection_with_value({env['encode'](root)},{env['encode'](node)},Some(XlsxCellValue::SharedString(0)),{str(reconstructed).lower()},&[0],0,9.0);" for reconstructed in (False, True))
with tempfile.TemporaryDirectory(dir=Path(__file__).parent / "🗑️generated") as directory:
    main = Path(directory) / "law.rs"
    binary = main.with_suffix("")
    main.write_text((support + "\n" + env["mounts"] + "\n" + env["checks"] + env["glue"] + "fn main(){" + case + "}").replace("enum XlsxCellValue { Number(f64), Boolean(bool), Empty }", "enum XlsxCellValue { Number(f64), Boolean(bool), SharedString(usize), Empty }"))
    subprocess.run(["rustc", "--edition=2021", "-Awarnings", str(main), "-o", str(binary)], check=True, timeout=30)
    subprocess.run([binary], check=True, timeout=30)
print("Actual original-cell interpreter returns exact shared-string index under shaped accepted location")
