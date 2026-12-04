"""🧪 Exercise live vacancy retirement with production overlap storage."""

from pathlib import Path
import re
import runpy
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
paths = runpy.run_path(str(ticket / "stage-xlsx-preview-transfer.py"))
path = paths["vacancy"]
vacancy = path.read_text()
if "mod retirement_tests" not in vacancy:
    vacancy += "\n" + (ticket / "xlsx-preview-retirement-test.rs").read_text()
schema = next(p for p in path.parents if p.name == "🧬️schema")
overlap = (schema / "🗣️vocabulary/📏️overlap/🦀️.rs").read_text()
group = (path.parent.parent / "🦀️.rs").read_text()
reserve = re.findall(r"^    pub fn reserve\(.*$", group, re.MULTILINE)
assert len(reserve) == 1 and "self.overlap.reserve(demand)" in reserve[0]

vacancy = "\n".join(line for line in vacancy.splitlines() if not line.startswith(("//!", "use super::")))
for name, next_anchor in (
    ("advance", "    /// 📍️ Returns the first matching physical row"),
    ("matching_row_index", "    /// 📏️ Quotes the capacity"),
    ("validate_array_vacancy", "#[cfg(test)]"),
):
    start = vacancy.index("pub fn " + name + "(")
    start = vacancy.rfind("\n", 0, vacancy.rfind("\n", 0, start))
    end = vacancy.index(next_anchor, start)
    vacancy = vacancy[:start] + "\n" + vacancy[end:]
headers = """
type Rectangle = (u32, u32, u32, u32);
const XLSX_MAX_COLUMN: u32 = 16_383;
const XLSX_MAX_ROW: u32 = 1_048_576;
#[derive(Default)] struct MergeOverlapCursor;
#[derive(Default)] struct ArrayVacancy { target: Rectangle }
#[derive(Default)] struct ArrayGroupCursor {
    overlap: ArrayOverlapSweep,
    failure: Option<&'static str>,
    vacancy: Option<ArrayVacancy>,
}
"""
rustc = shutil.which("rustc")
assert rustc is not None
with tempfile.TemporaryDirectory(prefix="vacancy-close-", dir=ticket / "🗑️generated") as work:
    source = Path(work) / "law.rs"
    source.write_text("\n\n".join([overlap, headers, "impl ArrayGroupCursor { " + reserve[0] + " }", vacancy]), encoding="utf-8")
    executable = Path(work) / ("law.exe" if sys.platform == "win32" else "law")
    subprocess.run([rustc, "--edition=2021", "--test", "-A", "dead_code", str(source), "-o", str(executable)], check=True, timeout=30)
    subprocess.run([str(executable), "--nocapture", "vacancy_retirement"], check=True, timeout=10)
