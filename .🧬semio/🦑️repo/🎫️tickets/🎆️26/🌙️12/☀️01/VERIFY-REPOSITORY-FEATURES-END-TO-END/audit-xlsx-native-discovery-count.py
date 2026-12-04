"""🧪 Measure the actual native XLSX cursor compiled in the mounted verification lane."""
import json
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

ticket = Path(__file__).parent
xlsx = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
fixture = json.loads(next(xlsx.rglob("📊️mounted-workbook/🔣️.json")).read_text())
log = (ticket / "🗑️generated/xlsx-mounted-composed-command.log").read_text(errors="replace")
selected = next(line for line in log.splitlines() if "Running" in line and "mounted-store" in line)
build = Path(re.search(r"\((/[^)]+)\)", selected)[1]).parents[3]
externs = []
for local, package in (("model", "semio-s-artifact-stdio-xlsx-base-model"), ("inferences", "semio-s-artifact-stdio-xlsx-base-inferences")):
    candidates = [p for p in (build / package).rglob("*.rlib") if p.stem.endswith(p.parents[1].name)]
    assert len(candidates) == 1, candidates
    for library in (candidates[0].with_suffix(".rmeta"), candidates[0]):
        externs += ["--extern", f"{local}={library}"]
search = []
for owner in (build / "semio-s-artifact-stdio-xlsx-base-model").parents[:1]:
    search += [f"-Ldependency={path}" for path in sorted(owner.glob("*/*/out"))]
source = r'''use model::standards::v_ecma_376::subsets::base::schema::{
    construction::build_minimal_xlsx, snapshot::{XlsxSheet,XlsxWorkbook},
};
use inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{WorksheetAddressCursor,WorksheetAddressStatus as Status,WorksheetDiscoveryStatus};
use std::sync::Arc;
fn main(){
 let snapshot=Arc::new(build_minimal_xlsx(XlsxWorkbook {
  sheets:(0..SHEETS).map(|i|XlsxSheet{name:format!("Sheet {i}"),cells:Vec::new()}).collect(),
  ..Default::default()
 }));
 let mut cursor=WorksheetAddressCursor::for_snapshot(&snapshot);
 let mut growth=0;
 let mut work_units=0;
 let mut phase_changes=0;
 let mut last_status=None;
 for turn in 1..=100_000 {
  let (work,_,status)=cursor.discover(&snapshot,TARGET,8).expect("actual worksheet discovery");
  work_units+=work;
  if last_status!=Some(status) {phase_changes+=1; last_status=Some(status);}
  match status {
   WorksheetDiscoveryStatus::Revision=>{
    let hosted_floor=2*turn-1;
    println!("Actual model: {turn} cursor calls, {work_units} units, {growth} growth actions, {phase_changes} status changes; at least {hosted_floor} hosted turns before revision.");
    assert!(FIXTURE_LIMIT > hosted_floor, "mounted fixture stops at {FIXTURE_LIMIT} turns before its first revision");
    return;
   }
   WorksheetDiscoveryStatus::Address(Status::Progress | Status::NeedBudget(0..=1))=>{},
   WorksheetDiscoveryStatus::Address(demand)=>{
    cursor.reserve(demand).expect("bounded scratch in isolated discovery measurement");
    growth+=1;
   }
  }
 }
 panic!("independent cursor did not reach its revision");
}
'''
source += f"\nconst SHEETS: usize = {fixture['sheetCount']};\nconst TARGET: &str = {json.dumps(fixture['targetSheet'])};\nconst FIXTURE_LIMIT: usize = {fixture['maxTurns']};\n"
with tempfile.TemporaryDirectory(prefix="native-discovery-count-", dir=ticket / "🗑️generated") as directory:
    root = Path(directory)
    shaped = root / "main.rs"
    binary = root / "probe"
    shaped.write_text(source)
    result = subprocess.run([shutil.which("rustc"), "--edition=2024", str(shaped), "-o", str(binary), *externs, *search], timeout=90)
    if result.returncode:
        raise SystemExit(result.returncode)
    subprocess.run([str(binary)], check=True, timeout=20)
